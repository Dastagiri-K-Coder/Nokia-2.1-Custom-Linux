use crate::app::AppState;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Label, Orientation, Picture, ScrolledWindow, TextView, WrapMode,
};
use libadwaita as adw;
use libadwaita::prelude::*;
use rf_archive::reader::read_member_preview;
use rf_core::format_size;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::rc::Rc;

const MAX_TEXT_PREVIEW_BYTES: usize = 64 * 1024;
const MAX_IMAGE_DIM: i32 = 680;

pub fn show_file_preview(state: &Rc<AppState>, path: &Path) {
    let title = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Preview".to_string());

    let dialog = adw::Dialog::builder()
        .title(&title)
        .content_width(340)
        .content_height(560)
        .build();

    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();

    let open_btn = Button::with_label("Open");
    {
        let p = path.to_path_buf();
        let st = state.clone();
        open_btn.connect_clicked(move |_| {
            let uri = format!("file://{}", p.display());
            if let Err(e) = gtk4::gio::AppInfo::launch_default_for_uri(
                &uri,
                None::<&gtk4::gio::AppLaunchContext>,
            ) {
                st.show_toast(&format!("Cannot open: {e}"));
            }
        });
    }
    header.pack_end(&open_btn);
    toolbar.add_top_bar(&header);

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let body: gtk4::Widget = if matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg"
    ) {
        match Pixbuf::from_file_at_scale(path, MAX_IMAGE_DIM, MAX_IMAGE_DIM, true) {
            Ok(pb) => {
                let pic = Picture::for_pixbuf(&pb);
                pic.set_can_shrink(true);
                pic.set_vexpand(true);
                pic.set_hexpand(true);
                pic.upcast()
            }
            Err(e) => make_info_box(path, &format!("Image load failed: {e}")).upcast(),
        }
    } else if let Ok(text) = read_utf8_prefix(path, MAX_TEXT_PREVIEW_BYTES) {
        make_text_scroller(&text).upcast()
    } else {
        let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        make_info_box(path, &format!("Binary file • {}", format_size(size))).upcast()
    };

    toolbar.set_content(Some(&body));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

pub fn show_archive_member_preview(state: &Rc<AppState>, archive_path: &Path, member: &str) {
    let dialog = adw::Dialog::builder()
        .title(member)
        .content_width(340)
        .content_height(520)
        .build();

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let content: gtk4::Widget =
        match read_member_preview(archive_path, member, MAX_TEXT_PREVIEW_BYTES, None) {
            Ok(bytes) => match String::from_utf8(bytes.clone()) {
                Ok(text) => make_text_scroller(&text).upcast(),
                Err(_) => make_info_box(
                    archive_path,
                    &format!("Binary archive member ({} bytes read)", bytes.len()),
                )
                .upcast(),
            },
            Err(e) => make_info_box(archive_path, &format!("Preview error: {e}")).upcast(),
        };

    toolbar.set_content(Some(&content));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

fn read_utf8_prefix(path: &Path, limit: usize) -> Result<String, std::io::Error> {
    let f = File::open(path)?;
    let mut buf = Vec::with_capacity(limit.min(16 * 1024));
    f.take(limit as u64).read_to_end(&mut buf)?;
    if buf.contains(&0) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "binary data",
        ));
    }
    String::from_utf8(buf)
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "not utf-8"))
}

fn make_text_scroller(text: &str) -> ScrolledWindow {
    let tv = TextView::new();
    tv.set_editable(false);
    tv.set_monospace(true);
    tv.set_wrap_mode(WrapMode::WordChar);
    tv.set_margin_top(8);
    tv.set_margin_bottom(8);
    tv.set_margin_start(8);
    tv.set_margin_end(8);
    tv.buffer().set_text(text);
    ScrolledWindow::builder()
        .vexpand(true)
        .hexpand(true)
        .child(&tv)
        .build()
}

fn make_info_box(path: &Path, detail: &str) -> GtkBox {
    let bx = GtkBox::new(Orientation::Vertical, 8);
    bx.set_valign(Align::Center);
    bx.set_margin_start(16);
    bx.set_margin_end(16);
    let p_lbl = Label::new(Some(&path.display().to_string()));
    p_lbl.set_wrap(true);
    p_lbl.add_css_class("dim-label");
    let d_lbl = Label::new(Some(detail));
    d_lbl.set_wrap(true);
    bx.append(&d_lbl);
    bx.append(&p_lbl);
    bx
}
