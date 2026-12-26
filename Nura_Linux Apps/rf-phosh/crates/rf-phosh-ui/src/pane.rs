use crate::app::{AppState, ClipboardData};
use crate::dialogs;
use crate::preview;
use crossbeam_channel::bounded;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, CheckButton, Image, Label, ListBox, ListBoxRow, Orientation,
    ScrolledWindow, SelectionMode,
};
use rf_archive::reader::list_archive_folder;
use rf_core::entry::{list_directory, EntryKind, FileEntry};
use rf_core::format_size;
use rf_core::location::{Location, NavigationHistory};
use rf_index::search::quick_search;
use rf_ops::copy_engine::TransferMode;
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub struct FilePane {
    pub root: GtkBox,
    path_label: Label,
    list_box: ListBox,
    status_label: Label,
    history: RefCell<NavigationHistory>,
    entries: RefCell<Vec<FileEntry>>,
    selected: RefCell<HashSet<PathBuf>>,
    state: Weak<AppState>,
    on_focus: RefCell<Option<Box<dyn Fn()>>>,
}

impl FilePane {
    pub fn new(state: &Rc<AppState>, initial: Location) -> Rc<Self> {
        let root = GtkBox::new(Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);

        let nav = GtkBox::new(Orientation::Horizontal, 4);
        nav.add_css_class("rf-pane-header");

        let back_btn = Button::from_icon_name("go-previous-symbolic");
        let up_btn = Button::from_icon_name("go-up-symbolic");
        let path_label = Label::new(Some(&initial.display_title()));
        path_label.set_hexpand(true);
        path_label.set_halign(Align::Start);
        path_label.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
        let actions_btn = Button::from_icon_name("view-list-symbolic");
        actions_btn.set_tooltip_text(Some("Selection Actions"));

        nav.append(&back_btn);
        nav.append(&up_btn);
        nav.append(&path_label);
        nav.append(&actions_btn);

        let list_box = ListBox::new();
        list_box.set_selection_mode(SelectionMode::None);

        let scroll = ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .child(&list_box)
            .build();

        let status_label = Label::new(Some("Loading..."));
        status_label.set_halign(Align::Start);
        status_label.set_margin_start(8);
        status_label.set_margin_bottom(2);
        status_label.add_css_class("caption");
        status_label.add_css_class("dim-label");

        root.append(&nav);
        root.append(&scroll);
        root.append(&status_label);

        let pane = Rc::new(Self {
            root,
            path_label,
            list_box,
            status_label,
            history: RefCell::new(NavigationHistory::new(initial.clone())),
            entries: RefCell::new(Vec::new()),
            selected: RefCell::new(HashSet::new()),
            state: Rc::downgrade(state),
            on_focus: RefCell::new(None),
        });

        {
            let p = pane.clone();
            back_btn.connect_clicked(move |_| {
                p.notify_focus();
                let target = p.history.borrow_mut().back().cloned();
                if let Some(loc) = target {
                    p.load_location(loc);
                }
            });
        }
        {
            let p = pane.clone();
            up_btn.connect_clicked(move |_| {
                p.notify_focus();
                if let Some(parent) = p.current_location().parent() {
                    p.navigate(parent);
                }
            });
        }
        {
            let p = pane.clone();
            actions_btn.connect_clicked(move |_| {
                p.notify_focus();
                if let Some(st) = p.state.upgrade() {
                    dialogs::show_selection_sheet(&st, &p);
                }
            });
        }

        pane.load_location(initial);
        pane
    }

    pub fn set_on_focus<F: Fn() + 'static>(&self, f: F) {
        *self.on_focus.borrow_mut() = Some(Box::new(f));
    }

    fn notify_focus(&self) {
        if let Some(ref f) = *self.on_focus.borrow() {
            f();
        }
    }

    pub fn current_location(&self) -> Location {
        self.history.borrow().current().clone()
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        self.selected.borrow().iter().cloned().collect()
    }

    pub fn clear_selection(&self) {
        self.selected.borrow_mut().clear();
    }

    pub fn navigate(self: &Rc<Self>, loc: Location) {
        self.history.borrow_mut().push(loc.clone());
        self.load_location(loc);
    }

    pub fn refresh(self: &Rc<Self>) {
        let loc = self.current_location();
        self.load_location(loc);
    }

    fn load_location(self: &Rc<Self>, loc: Location) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        self.selected.borrow_mut().clear();
        self.path_label.set_text(&loc.display_title());
        self.status_label.set_text("Loading...");

        let settings = state.settings.borrow().clone();
        let tags = state.tags.borrow().clone();
        let shelf_paths = state.session.borrow().shelf.clone();
        let index = state.index.clone();

        let (tx, rx) = bounded::<Result<Vec<FileEntry>, String>>(1);
        let loc_bg = loc.clone();
        thread::spawn(move || {
            let res = match loc_bg {
                Location::Home => list_directory(
                    &rf_core::home_dir(),
                    settings.show_hidden,
                    settings.sort_field,
                    settings.sort_order,
                    &tags,
                )
                .map_err(|e| e.to_string()),
                Location::Local(ref p) => list_directory(
                    p,
                    settings.show_hidden,
                    settings.sort_field,
                    settings.sort_order,
                    &tags,
                )
                .map_err(|e| e.to_string()),
                Location::Archive {
                    ref archive_path,
                    ref inner_path,
                } => list_archive_folder(archive_path, inner_path, None).map_err(|e| e.to_string()),
                Location::Shelf => Ok(shelf_paths
                    .into_iter()
                    .filter(|p| p.exists())
                    .map(|path| {
                        let meta = std::fs::symlink_metadata(&path).ok();
                        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        FileEntry {
                            is_hidden: name.starts_with('.'),
                            name,
                            tag: tags.get(&path),
                            path,
                            kind: if is_dir {
                                EntryKind::Directory
                            } else {
                                EntryKind::File
                            },
                            size: meta.map(|m| if is_dir { 0 } else { m.len() }).unwrap_or(0),
                            modified_secs: 0,
                            mode: 0o644,
                        }
                    })
                    .collect()),
                Location::Search {
                    ref root,
                    ref query,
                } => {
                    let cancel = Arc::new(AtomicBool::new(false));
                    let guard = index.lock().unwrap();
                    Ok(quick_search(&guard, root, query, 250, &cancel))
                }
            };
            let _ = tx.send(res);
        });

        let pane_weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(20), move || {
            let Some(pane) = pane_weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if let Ok(result) = rx.try_recv() {
                match result {
                    Ok(items) => pane.render_entries(items),
                    Err(err) => pane.status_label.set_text(&format!("Error: {err}")),
                }
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }

    fn render_entries(self: &Rc<Self>, items: Vec<FileEntry>) {
        while let Some(child) = self.list_box.first_child() {
            self.list_box.remove(&child);
        }
        let total = items.len();
        self.status_label.set_text(&format!("{total} items"));

        for entry in &items {
            let row = self.build_row(entry);
            self.list_box.append(&row);
        }
        *self.entries.borrow_mut() = items;
    }

    fn build_row(self: &Rc<Self>, entry: &FileEntry) -> ListBoxRow {
        let row = ListBoxRow::new();
        let hbox = GtkBox::new(Orientation::Horizontal, 8);
        hbox.add_css_class("rf-row");

        let check = CheckButton::new();
        {
            let p = self.clone();
            let path = entry.path.clone();
            check.connect_toggled(move |cb| {
                p.notify_focus();
                let mut sel = p.selected.borrow_mut();
                if cb.is_active() {
                    sel.insert(path.clone());
                } else {
                    sel.remove(&path);
                }
            });
        }
        hbox.append(&check);

        if let Some(tag) = entry.tag {
            let dot = GtkBox::new(Orientation::Horizontal, 0);
            dot.add_css_class("rf-tag-dot");
            dot.add_css_class(tag.css_class());
            dot.set_valign(Align::Center);
            hbox.append(&dot);
        }

        let icon = Image::from_icon_name(entry.icon_name());
        hbox.append(&icon);

        let text_col = GtkBox::new(Orientation::Vertical, 1);
        text_col.set_hexpand(true);
        let name_lbl = Label::new(Some(&entry.name));
        name_lbl.set_halign(Align::Start);
        name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        let meta_str = match entry.kind {
            EntryKind::Directory => entry.permissions_string(),
            _ => format!("{} • {}", format_size(entry.size), entry.permissions_string()),
        };
        let meta_lbl = Label::new(Some(&meta_str));
        meta_lbl.set_halign(Align::Start);
        meta_lbl.add_css_class("caption");
        meta_lbl.add_css_class("dim-label");

        text_col.append(&name_lbl);
        text_col.append(&meta_lbl);

        let click = gtk4::GestureClick::new();
        {
            let pane = self.clone();
            let entry_cloned = entry.clone();
            click.connect_released(move |_, _, _, _| {
                pane.notify_focus();
                pane.activate_entry(&entry_cloned);
            });
        }
        text_col.add_controller(click);
        hbox.append(&text_col);

        let more_btn = Button::from_icon_name("view-more-symbolic");
        more_btn.add_css_class("flat");
        {
            let pane = self.clone();
            let entry_cloned = entry.clone();
            more_btn.connect_clicked(move |_| {
                pane.notify_focus();
                if let Some(st) = pane.state.upgrade() {
                    dialogs::show_entry_menu_dialog(&st, &pane, &entry_cloned);
                }
            });
        }
        hbox.append(&more_btn);

        row.set_child(Some(&hbox));
        row
    }

    fn activate_entry(self: &Rc<Self>, entry: &FileEntry) {
        let current = self.current_location();
        match (&current, entry.kind) {
            (Location::Archive { archive_path, .. }, EntryKind::Directory) => {
                self.navigate(Location::Archive {
                    archive_path: archive_path.clone(),
                    inner_path: entry.path.to_string_lossy().into_owned(),
                });
            }
            (Location::Archive { archive_path, .. }, _) => {
                if let Some(st) = self.state.upgrade() {
                    preview::show_archive_member_preview(
                        &st,
                        archive_path,
                        &entry.path.to_string_lossy(),
                    );
                }
            }
            (_, EntryKind::Directory) => {
                self.navigate(Location::Local(entry.path.clone()));
            }
            (_, EntryKind::Archive) => {
                self.navigate(Location::Archive {
                    archive_path: entry.path.clone(),
                    inner_path: String::new(),
                });
            }
            (_, _) => {
                if let Some(st) = self.state.upgrade() {
                    preview::show_file_preview(&st, &entry.path);
                }
            }
        }
    }

    pub fn stage_clipboard(&self, paths: Vec<PathBuf>, mode: TransferMode) {
        if let Some(st) = self.state.upgrade() {
            let count = paths.len();
            *st.clipboard.borrow_mut() = Some(ClipboardData { paths, mode });
            let verb = if mode == TransferMode::Copy {
                "Copied"
            } else {
                "Cut"
            };
            st.show_toast(&format!("{verb} {count} item(s)"));
        }
    }
}
