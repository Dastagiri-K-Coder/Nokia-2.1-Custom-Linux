use crate::app::AppState;
use crate::pane::FilePane;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, CheckButton, Entry, Label, ListBox, Orientation, ScrolledWindow,
    SelectionMode, SpinButton, Switch,
};
use libadwaita as adw;
use libadwaita::prelude::*;
use rf_archive::reader::extract_archive;
use rf_archive::writer::create_archive;
use rf_archive::ArchiveFormat;
use rf_core::entry::{EntryKind, FileEntry};
use rf_core::format_size;
use rf_core::location::Location;
use rf_core::tags::TagColor;
use rf_ops::bulk_rename::{apply_bulk_rename, preview_bulk_rename, BulkRenameSpec, CaseTransform};
use rf_ops::compare::{compare_folders, DiffStatus};
use rf_ops::copy_engine::TransferMode;
use rf_ops::disk_usage::folder_size;
use rf_ops::undo::UndoAction;
use rf_ops::{delete_permanently, flatten_folder};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

pub fn show_entry_menu_dialog(state: &Rc<AppState>, pane: &Rc<FilePane>, entry: &FileEntry) {
    let dialog = adw::Dialog::builder()
        .title(&entry.name)
        .content_width(320)
        .build();

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 6);
    vbox.set_margin_top(8);
    vbox.set_margin_bottom(12);
    vbox.set_margin_start(12);
    vbox.set_margin_end(12);

    let add_btn = |label: &str, destructive: bool, cb: Box<dyn Fn()>| {
        let b = Button::with_label(label);
        if destructive {
            b.add_css_class("destructive-action");
        }
        let dlg = dialog.clone();
        b.connect_clicked(move |_| {
            dlg.close();
            cb();
        });
        vbox.append(&b);
    };

    {
        let p = pane.clone();
        let path = entry.path.clone();
        add_btn("Copy", false, Box::new(move || p.stage_clipboard(vec![path.clone()], TransferMode::Copy)));
    }
    {
        let p = pane.clone();
        let path = entry.path.clone();
        add_btn("Cut (Move)", false, Box::new(move || p.stage_clipboard(vec![path.clone()], TransferMode::Move)));
    }
    {
        let st = state.clone();
        let p = pane.clone();
        let path = entry.path.clone();
        add_btn("Rename", false, Box::new(move || show_rename_dialog(&st, &p, path.clone())));
    }
    {
        let st = state.clone();
        let path = entry.path.clone();
        add_btn(
            "Add to Shelf",
            false,
            Box::new(move || {
                st.session.borrow_mut().add_to_shelf(path.clone());
                st.show_toast("Added to Shelf");
            }),
        );
    }

    let tag_row = GtkBox::new(Orientation::Horizontal, 4);
    tag_row.set_homogeneous(true);
    for color in TagColor::ALL {
        let b = Button::with_label(color.label());
        let st = state.clone();
        let p = pane.clone();
        let path = entry.path.clone();
        let dlg = dialog.clone();
        b.connect_clicked(move |_| {
            st.tags.borrow_mut().set(path.clone(), Some(color));
            let _ = st.tags.borrow().save();
            p.refresh();
            dlg.close();
        });
        tag_row.append(&b);
    }
    vbox.append(&tag_row);

    if entry.kind == EntryKind::Directory {
        let st = state.clone();
        let path = entry.path.clone();
        add_btn(
            "Calculate Folder Size",
            false,
            Box::new(move || {
                let sz = folder_size(&path);
                st.show_toast(&format!("Size: {}", format_size(sz)));
            }),
        );

        let st2 = state.clone();
        let p2 = pane.clone();
        let path2 = entry.path.clone();
        add_btn(
            "Flatten Folder",
            false,
            Box::new(move || match flatten_folder(&path2) {
                Ok(moved) => {
                    st2.undo.borrow_mut().record(UndoAction::Move(moved));
                    p2.refresh();
                    st2.show_toast("Folder flattened");
                }
                Err(e) => st2.show_toast(&format!("Flatten failed: {e}")),
            }),
        );
    }

    if entry.kind == EntryKind::Archive {
        let st = state.clone();
        let p = pane.clone();
        let arc_path = entry.path.clone();
        add_btn(
            "Extract Archive Here",
            false,
            Box::new(move || {
                let stem = arc_path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "extracted".to_string());
                let dest = arc_path
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("/"))
                    .join(stem);
                match extract_archive(&arc_path, &dest, None, None) {
                    Ok(()) => {
                        p.refresh();
                        st.show_toast("Archive extracted");
                    }
                    Err(e) => st.show_toast(&format!("Extract failed: {e}")),
                }
            }),
        );
    }

    {
        let st = state.clone();
        let p = pane.clone();
        let path = entry.path.clone();
        add_btn(
            "Compress to .tar.zst",
            false,
            Box::new(move || {
                let dest = path.with_extension("tar.zst");
                match create_archive(&[path.clone()], &dest, ArchiveFormat::TarZst) {
                    Ok(()) => {
                        p.refresh();
                        st.show_toast("Archive created");
                    }
                    Err(e) => st.show_toast(&format!("Compress failed: {e}")),
                }
            }),
        );
    }

    {
        let st = state.clone();
        let p = pane.clone();
        let path = entry.path.clone();
        add_btn(
            "Delete Permanently",
            true,
            Box::new(move || confirm_permanent_delete(&st, &p, vec![path.clone()])),
        );
    }

    let scroll = ScrolledWindow::builder()
        .propagate_natural_height(true)
        .max_content_height(520)
        .child(&vbox)
        .build();
    toolbar.set_content(Some(&scroll));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

pub fn show_selection_sheet(state: &Rc<AppState>, pane: &Rc<FilePane>) {
    let paths = pane.selected_paths();
    if paths.is_empty() {
        state.show_toast("Select one or more items first");
        return;
    }

    let dialog = adw::Dialog::builder()
        .title(&format!("{} Selected", paths.len()))
        .content_width(320)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 6);
    vbox.set_margin_top(8);
    vbox.set_margin_bottom(12);
    vbox.set_margin_start(12);
    vbox.set_margin_end(12);

    let add_btn = |label: &str, destructive: bool, cb: Box<dyn Fn()>| {
        let b = Button::with_label(label);
        if destructive {
            b.add_css_class("destructive-action");
        }
        let dlg = dialog.clone();
        b.connect_clicked(move |_| {
            dlg.close();
            cb();
        });
        vbox.append(&b);
    };

    {
        let p = pane.clone();
        let sel = paths.clone();
        add_btn("Copy Selected", false, Box::new(move || p.stage_clipboard(sel.clone(), TransferMode::Copy)));
    }
    {
        let p = pane.clone();
        let sel = paths.clone();
        add_btn("Cut Selected", false, Box::new(move || p.stage_clipboard(sel.clone(), TransferMode::Move)));
    }
    {
        let st = state.clone();
        let p = pane.clone();
        let sel = paths.clone();
        add_btn("Bulk Rename", false, Box::new(move || show_bulk_rename_dialog(&st, &p, sel.clone())));
    }
    {
        let st = state.clone();
        let p = pane.clone();
        let sel = paths.clone();
        add_btn(
            "Compress to ZIP",
            false,
            Box::new(move || {
                if let Location::Local(dir) = p.current_location() {
                    let dest = dir.join("archive.zip");
                    match create_archive(&sel, &dest, ArchiveFormat::Zip) {
                        Ok(()) => {
                            p.refresh();
                            st.show_toast("Created archive.zip");
                        }
                        Err(e) => st.show_toast(&format!("ZIP error: {e}")),
                    }
                }
            }),
        );
    }
    {
        let st = state.clone();
        let p = pane.clone();
        let sel = paths.clone();
        add_btn(
            "Delete Permanently",
            true,
            Box::new(move || confirm_permanent_delete(&st, &p, sel.clone())),
        );
    }

    toolbar.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

pub fn show_mkdir_dialog(state: &Rc<AppState>) {
    let Some(pane) = state.active_pane() else {
        return;
    };
    let Location::Local(dir) = pane.current_location() else {
        state.show_toast("Open a local folder first");
        return;
    };

    let dialog = adw::Dialog::builder()
        .title("New Folder")
        .content_width(300)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 10);
    vbox.set_margin_top(12);
    vbox.set_margin_bottom(12);
    vbox.set_margin_start(12);
    vbox.set_margin_end(12);

    let entry = Entry::builder().placeholder_text("Folder name").build();
    let create_btn = Button::with_label("Create");
    create_btn.add_css_class("suggested-action");

    {
        let st = state.clone();
        let p = pane.clone();
        let e = entry.clone();
        let dlg = dialog.clone();
        create_btn.connect_clicked(move |_| {
            let name = e.text().trim().to_string();
            if name.is_empty() {
                return;
            }
            let target = dir.join(&name);
            match fs::create_dir(&target) {
                Ok(()) => {
                    st.undo.borrow_mut().record(UndoAction::Mkdir(target));
                    p.refresh();
                    dlg.close();
                }
                Err(err) => st.show_toast(&format!("Mkdir error: {err}")),
            }
        });
    }

    vbox.append(&entry);
    vbox.append(&create_btn);
    toolbar.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

fn show_rename_dialog(state: &Rc<AppState>, pane: &Rc<FilePane>, path: PathBuf) {
    let old_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    let dialog = adw::Dialog::builder()
        .title("Rename")
        .content_width(300)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 10);
    vbox.set_margin_top(12);
    vbox.set_margin_bottom(12);
    vbox.set_margin_start(12);
    vbox.set_margin_end(12);

    let entry = Entry::builder().text(&old_name).build();
    let btn = Button::with_label("Rename");
    btn.add_css_class("suggested-action");

    {
        let st = state.clone();
        let p = pane.clone();
        let e = entry.clone();
        let dlg = dialog.clone();
        btn.connect_clicked(move |_| {
            let new_name = e.text().trim().to_string();
            if new_name.is_empty() || new_name == old_name {
                return;
            }
            let target = path
                .parent()
                .unwrap_or_else(|| std::path::Path::new("/"))
                .join(&new_name);
            match fs::rename(&path, &target) {
                Ok(()) => {
                    st.undo.borrow_mut().record(UndoAction::Rename {
                        from: path.clone(),
                        to: target,
                    });
                    p.refresh();
                    dlg.close();
                }
                Err(err) => st.show_toast(&format!("Rename failed: {err}")),
            }
        });
    }

    vbox.append(&entry);
    vbox.append(&btn);
    toolbar.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

fn show_bulk_rename_dialog(state: &Rc<AppState>, pane: &Rc<FilePane>, paths: Vec<PathBuf>) {
    let dialog = adw::Dialog::builder()
        .title("Bulk Rename")
        .content_width(330)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 8);
    vbox.set_margin_top(10);
    vbox.set_margin_bottom(12);
    vbox.set_margin_start(12);
    vbox.set_margin_end(12);

    let find_entry = Entry::builder().placeholder_text("Find text or regex").build();
    let replace_entry = Entry::builder().placeholder_text("Replace with").build();
    let prefix_entry = Entry::builder().placeholder_text("Prefix").build();
    let suffix_entry = Entry::builder().placeholder_text("Suffix").build();
    let regex_chk = CheckButton::with_label("Use Regex");
    let num_chk = CheckButton::with_label("Append 001, 002... numbering");
    let apply_btn = Button::with_label("Apply Bulk Rename");
    apply_btn.add_css_class("suggested-action");

    {
        let st = state.clone();
        let p = pane.clone();
        let dlg = dialog.clone();
        let fe = find_entry.clone();
        let re = replace_entry.clone();
        let pe = prefix_entry.clone();
        let se = suffix_entry.clone();
        let rc = regex_chk.clone();
        let nc = num_chk.clone();
        apply_btn.connect_clicked(move |_| {
            let spec = BulkRenameSpec {
                find: fe.text().to_string(),
                replace: re.text().to_string(),
                use_regex: rc.is_active(),
                prefix: pe.text().to_string(),
                suffix: se.text().to_string(),
                start_index: if nc.is_active() { Some(1) } else { None },
                case: CaseTransform::None,
            };
            match preview_bulk_rename(&paths, &spec).and_then(|prev| apply_bulk_rename(&prev)) {
                Ok(applied) => {
                    let count = applied.len();
                    st.undo.borrow_mut().record(UndoAction::BulkRename(applied));
                    p.clear_selection();
                    p.refresh();
                    st.show_toast(&format!("Renamed {count} item(s)"));
                    dlg.close();
                }
                Err(e) => st.show_toast(&format!("Bulk rename error: {e}")),
            }
        });
    }

    vbox.append(&find_entry);
    vbox.append(&replace_entry);
    vbox.append(&prefix_entry);
    vbox.append(&suffix_entry);
    vbox.append(&regex_chk);
    vbox.append(&num_chk);
    vbox.append(&apply_btn);

    toolbar.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

fn confirm_permanent_delete(state: &Rc<AppState>, pane: &Rc<FilePane>, paths: Vec<PathBuf>) {
    if !state.settings.borrow().confirm_permanent_delete {
        execute_delete(state, pane, &paths);
        return;
    }

    let alert = adw::AlertDialog::builder()
        .heading("Delete Permanently?")
        .body(&format!(
            "Permanently erase {} item(s)? Trash is disabled and this cannot be undone.",
            paths.len()
        ))
        .build();
    alert.add_response("cancel", "Cancel");
    alert.add_response("delete", "Delete");
    alert.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
    alert.set_default_response(Some("cancel"));

    let st = state.clone();
    let p = pane.clone();
    alert.connect_response(None, move |_, resp| {
        if resp == "delete" {
            execute_delete(&st, &p, &paths);
        }
    });
    alert.present(Some(&state.window));
}

fn execute_delete(state: &Rc<AppState>, pane: &Rc<FilePane>, paths: &[PathBuf]) {
    match delete_permanently(paths) {
        Ok(n) => {
            pane.clear_selection();
            pane.refresh();
            state.show_toast(&format!("Deleted {n} item(s)"));
        }
        Err(e) => state.show_toast(&format!("Delete error: {e}")),
    }
}

pub fn show_compare_dialog(state: &Rc<AppState>) {
    let Some(slot) = state.active_slot() else {
        return;
    };
    if !slot.is_dual_visible() {
        state.show_toast("Enable Dual Pane first to compare folders");
        return;
    }
    let (Location::Local(left), Location::Local(right)) = (
        slot.primary.current_location(),
        slot.secondary.current_location(),
    ) else {
        state.show_toast("Both panes must show local folders");
        return;
    };

    let Ok(diffs) = compare_folders(&left, &right, false) else {
        state.show_toast("Folder compare failed");
        return;
    };

    let dialog = adw::Dialog::builder()
        .title("Folder Compare")
        .content_width(340)
        .content_height(520)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::None);
    for item in diffs.iter().filter(|d| d.status != DiffStatus::Identical) {
        let row_box = GtkBox::new(Orientation::Horizontal, 8);
        row_box.set_margin_top(6);
        row_box.set_margin_bottom(6);
        row_box.set_margin_start(10);
        row_box.set_margin_end(10);
        let name = Label::new(Some(&item.name));
        name.set_hexpand(true);
        name.set_halign(Align::Start);
        let badge = Label::new(Some(&format!("{:?}", item.status)));
        badge.add_css_class("caption");
        badge.add_css_class("dim-label");
        row_box.append(&name);
        row_box.append(&badge);
        list.append(&row_box);
    }

    let scroll = ScrolledWindow::builder()
        .vexpand(true)
        .child(&list)
        .build();
    toolbar.set_content(Some(&scroll));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}

pub fn show_settings_dialog(state: &Rc<AppState>) {
    let dialog = adw::Dialog::builder()
        .title("Settings")
        .content_width(340)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 10);
    vbox.set_margin_top(12);
    vbox.set_margin_bottom(12);
    vbox.set_margin_start(14);
    vbox.set_margin_end(14);

    let s = state.settings.borrow().clone();

    let add_switch = |title: &str, active: bool, on_change: Box<dyn Fn(bool)>| {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let lbl = Label::new(Some(title));
        lbl.set_hexpand(true);
        lbl.set_halign(Align::Start);
        let sw = Switch::builder().active(active).valign(Align::Center).build();
        sw.connect_state_set(move |_, val| {
            on_change(val);
            gtk4::glib::Propagation::Proceed
        });
        row.append(&lbl);
        row.append(&sw);
        vbox.append(&row);
    };

    {
        let st = state.clone();
        add_switch(
            "Confirm Permanent Delete",
            s.confirm_permanent_delete,
            Box::new(move |v| {
                st.settings.borrow_mut().confirm_permanent_delete = v;
                let _ = st.settings.borrow().save();
            }),
        );
    }
    {
        let st = state.clone();
        add_switch(
            "Byte-Verify Copies",
            s.verify_copy_bytes,
            Box::new(move |v| {
                st.settings.borrow_mut().verify_copy_bytes = v;
                let _ = st.settings.borrow().save();
            }),
        );
    }

    let speed_row = GtkBox::new(Orientation::Horizontal, 8);
    let speed_lbl = Label::new(Some("Copy Speed Cap (MB/s, 0=max)"));
    speed_lbl.set_hexpand(true);
    speed_lbl.set_halign(Align::Start);
    let speed_spin = SpinButton::with_range(0.0, 200.0, 5.0);
    speed_spin.set_value(s.copy_speed_limit_mbps as f64);
    {
        let st = state.clone();
        speed_spin.connect_value_changed(move |sp| {
            st.settings.borrow_mut().copy_speed_limit_mbps = sp.value() as u32;
            let _ = st.settings.borrow().save();
        });
    }
    speed_row.append(&speed_lbl);
    speed_row.append(&speed_spin);
    vbox.append(&speed_row);

    toolbar.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));
}
