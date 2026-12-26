use crate::app::AppState;
use crossbeam_channel::bounded;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, DrawingArea, Label, ListBox, Orientation, ScrolledWindow, SelectionMode,
};
use libadwaita as adw;
use libadwaita::prelude::*;
use rf_core::location::Location;
use rf_core::{format_size, home_dir};
use rf_ops::disk_usage::{analyze_disk_usage, UsageEntry};
use std::cell::RefCell;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

const PALETTE: [(f64, f64, f64); 6] = [
    (0.21, 0.52, 0.89),
    (0.20, 0.82, 0.48),
    (0.96, 0.47, 0.00),
    (0.57, 0.25, 0.67),
    (0.88, 0.11, 0.14),
    (0.95, 0.80, 0.18),
];

pub fn show_disk_usage_dialog(state: &Rc<AppState>) {
    let root = state
        .active_pane()
        .and_then(|p| match p.current_location() {
            Location::Local(path) => Some(path),
            _ => None,
        })
        .unwrap_or_else(home_dir);

    let dialog = adw::Dialog::builder()
        .title(&format!("Disk Usage • {}", root.display()))
        .content_width(340)
        .content_height(560)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());

    let vbox = GtkBox::new(Orientation::Vertical, 6);
    let area = DrawingArea::builder()
        .content_width(320)
        .content_height(180)
        .hexpand(true)
        .build();
    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::None);

    let scroll = ScrolledWindow::builder()
        .vexpand(true)
        .child(&list)
        .build();

    vbox.append(&area);
    vbox.append(&scroll);
    toolbar.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&state.window));

    let items_rc: Rc<RefCell<Vec<UsageEntry>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let data = items_rc.clone();
        area.set_draw_func(move |_, cr, width, height| {
            let entries = data.borrow();
            let total: u64 = entries.iter().map(|e| e.bytes).sum();
            if total == 0 {
                return;
            }
            let mut x = 0.0;
            let mut y = 0.0;
            let mut w = width as f64;
            let mut h = height as f64;
            let mut remaining = total as f64;

            for (idx, item) in entries.iter().take(12).enumerate() {
                if item.bytes == 0 || remaining <= 0.0 {
                    continue;
                }
                let frac = (item.bytes as f64 / remaining).clamp(0.0, 1.0);
                let (r, g, b) = PALETTE[idx % PALETTE.len()];
                cr.set_source_rgb(r, g, b);

                if w >= h {
                    let rw = (w * frac).max(2.0);
                    let _ = cr.rectangle(x, y, rw - 1.0, h - 1.0);
                    let _ = cr.fill();
                    x += rw;
                    w = (w - rw).max(0.0);
                } else {
                    let rh = (h * frac).max(2.0);
                    let _ = cr.rectangle(x, y, w - 1.0, rh - 1.0);
                    let _ = cr.fill();
                    y += rh;
                    h = (h - rh).max(0.0);
                }
                remaining -= item.bytes as f64;
            }
        });
    }

    let (tx, rx) = bounded::<Vec<UsageEntry>>(1);
    thread::spawn(move || {
        let _ = tx.send(analyze_disk_usage(&root));
    });

    glib::timeout_add_local(Duration::from_millis(40), move || {
        if let Ok(entries) = rx.try_recv() {
            for e in &entries {
                let row = GtkBox::new(Orientation::Horizontal, 8);
                row.set_margin_top(5);
                row.set_margin_bottom(5);
                row.set_margin_start(10);
                row.set_margin_end(10);
                let name = Label::new(Some(&e.name));
                name.set_hexpand(true);
                name.set_halign(Align::Start);
                name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                let sz = Label::new(Some(&format_size(e.bytes)));
                sz.add_css_class("dim-label");
                row.append(&name);
                row.append(&sz);
                list.append(&row);
            }
            *items_rc.borrow_mut() = entries;
            area.queue_draw();
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}
