use crate::dialogs;
use crate::pane::FilePane;
use crate::tabs::TabSlot;
use crate::treemap;
use crossbeam_channel::bounded;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Label, ListBox, ListBoxRow, MenuButton, Orientation,
    ProgressBar, ScrolledWindow, SearchBar, SearchEntry, SelectionMode,
};
use libadwaita as adw;
use libadwaita::prelude::*;
use rf_core::entry::{SortField, SortOrder};
use rf_core::location::Location;
use rf_core::mounts::detect_mounts;
use rf_core::session::{SavedTab, SessionState};
use rf_core::settings::Settings;
use rf_core::tags::TagStore;
use rf_core::{format_size, home_dir};
use rf_index::NameIndex;
use rf_ops::copy_engine::{
    run_transfer, ConflictPolicy, TransferControl, TransferMode, TransferOptions, TransferProgress,
};
use rf_ops::undo::{UndoAction, UndoHistory};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ClipboardData {
    pub paths: Vec<PathBuf>,
    pub mode: TransferMode,
}

pub struct AppState {
    pub window: adw::ApplicationWindow,
    pub toast_overlay: adw::ToastOverlay,
    pub split_view: adw::OverlaySplitView,
    pub tab_view: adw::TabView,
    pub settings: RefCell<Settings>,
    pub session: RefCell<SessionState>,
    pub tags: RefCell<TagStore>,
    pub undo: RefCell<UndoHistory>,
    pub clipboard: RefCell<Option<ClipboardData>>,
    pub index: Arc<Mutex<NameIndex>>,
    pub index_cancel: Arc<AtomicBool>,
    pub slots: RefCell<Vec<Rc<TabSlot>>>,
    pub transfer_box: GtkBox,
    pub transfer_label: Label,
    pub transfer_bar: ProgressBar,
    pub active_transfer: RefCell<Option<TransferControl>>,
}

impl AppState {
    pub fn show_toast(&self, msg: &str) {
        let toast = adw::Toast::new(msg);
        toast.set_timeout(2);
        self.toast_overlay.add_toast(toast);
    }

    pub fn active_slot(&self) -> Option<Rc<TabSlot>> {
        let page = self.tab_view.selected_page()?;
        let idx = self.tab_view.page_position(&page) as usize;
        self.slots.borrow().get(idx).cloned()
    }

    pub fn active_pane(&self) -> Option<Rc<FilePane>> {
        self.active_slot().map(|s| s.focused_pane())
    }

    pub fn save_session(&self) {
        let slots = self.slots.borrow();
        let mut session = self.session.borrow_mut();
        session.tabs = slots
            .iter()
            .map(|s| SavedTab {
                primary: s.primary.current_location(),
                secondary: if s.is_dual_visible() {
                    Some(s.secondary.current_location())
                } else {
                    None
                },
            })
            .collect();
        if let Some(page) = self.tab_view.selected_page() {
            session.active_tab = self.tab_view.page_position(&page) as usize;
        }
        let _ = session.save();
    }

    pub fn start_transfer(self: &Rc<Self>, sources: Vec<PathBuf>, dest_dir: PathBuf, mode: TransferMode) {
        if sources.is_empty() {
            return;
        }
        let settings = self.settings.borrow().clone();
        let opts = TransferOptions {
            mode,
            conflict: ConflictPolicy::KeepBoth,
            verify_bytes: settings.verify_copy_bytes,
            speed_limit_mbps: settings.copy_speed_limit_mbps,
        };
        let control = TransferControl::default();
        *self.active_transfer.borrow_mut() = Some(control.clone());
        self.transfer_box.set_visible(true);
        self.transfer_bar.set_fraction(0.0);
        self.transfer_label.set_text("Preparing transfer...");

        let (tx, rx) = bounded::<TransferProgress>(16);
        let (done_tx, done_rx) = bounded::<Result<Vec<(PathBuf, PathBuf)>, String>>(1);
        let control_bg = control.clone();
        thread::spawn(move || {
            let res = run_transfer(&sources, &dest_dir, &opts, &control_bg, Some(&tx))
                .map_err(|e| e.to_string());
            let _ = done_tx.send(res);
        });

        let state_weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(50), move || {
            let Some(st) = state_weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            while let Ok(p) = rx.try_recv() {
                let frac = if p.bytes_total > 0 {
                    (p.bytes_done as f64 / p.bytes_total as f64).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                st.transfer_bar.set_fraction(frac);
                st.transfer_label.set_text(&format!(
                    "{}/{} • {}",
                    p.files_done, p.files_total, p.current_file
                ));
            }
            if let Ok(result) = done_rx.try_recv() {
                st.transfer_box.set_visible(false);
                *st.active_transfer.borrow_mut() = None;
                match result {
                    Ok(pairs) => {
                        match mode {
                            TransferMode::Move => st.undo.borrow_mut().record(UndoAction::Move(pairs)),
                            TransferMode::Copy => {
                                let created = pairs.into_iter().map(|(_, d)| d).collect();
                                st.undo.borrow_mut().record(UndoAction::CopyCreated(created));
                            }
                        }
                        if let Some(slot) = st.active_slot() {
                            slot.refresh_both();
                        }
                        st.show_toast("Transfer complete");
                    }
                    Err(e) => st.show_toast(&format!("Transfer failed: {e}")),
                }
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }
}

pub fn build_main_window(app: &adw::Application) {
    let settings = Settings::load();
    let session = SessionState::load();
    let tags = TagStore::load();
    let index = Arc::new(Mutex::new(NameIndex::with_cap(settings.max_index_entries)));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("rf-phosh")
        .default_width(360)
        .default_height(720)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let split_view = adw::OverlaySplitView::builder()
        .collapsed(true)
        .show_sidebar(false)
        .max_sidebar_width(280.0)
        .build();

    let tab_view = adw::TabView::new();
    let tab_bar = adw::TabBar::builder()
        .view(&tab_view)
        .autohide(true)
        .build();

    let transfer_box = GtkBox::new(Orientation::Horizontal, 6);
    transfer_box.set_margin_start(8);
    transfer_box.set_margin_end(8);
    transfer_box.set_margin_top(4);
    transfer_box.set_margin_bottom(4);
    transfer_box.set_visible(false);

    let transfer_col = GtkBox::new(Orientation::Vertical, 2);
    transfer_col.set_hexpand(true);
    let transfer_label = Label::new(None);
    transfer_label.set_halign(Align::Start);
    transfer_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let transfer_bar = ProgressBar::new();
    transfer_col.append(&transfer_label);
    transfer_col.append(&transfer_bar);

    let pause_btn = Button::from_icon_name("media-playback-pause-symbolic");
    let cancel_btn = Button::from_icon_name("process-stop-symbolic");
    transfer_box.append(&transfer_col);
    transfer_box.append(&pause_btn);
    transfer_box.append(&cancel_btn);

    let state = Rc::new(AppState {
        window: window.clone(),
        toast_overlay: toast_overlay.clone(),
        split_view: split_view.clone(),
        tab_view: tab_view.clone(),
        settings: RefCell::new(settings),
        session: RefCell::new(session.clone()),
        tags: RefCell::new(tags),
        undo: RefCell::new(UndoHistory::default()),
        clipboard: RefCell::new(None),
        index,
        index_cancel: Arc::new(AtomicBool::new(false)),
        slots: RefCell::new(Vec::new()),
        transfer_box: transfer_box.clone(),
        transfer_label,
        transfer_bar,
        active_transfer: RefCell::new(None),
    });

    {
        let st = state.clone();
        pause_btn.connect_clicked(move |btn| {
            if let Some(ctrl) = st.active_transfer.borrow().as_ref() {
                let next = !ctrl.paused.load(std::sync::atomic::Ordering::Relaxed);
                ctrl.set_paused(next);
                btn.set_icon_name(if next {
                    "media-playback-start-symbolic"
                } else {
                    "media-playback-pause-symbolic"
                });
            }
        });
    }
    {
        let st = state.clone();
        cancel_btn.connect_clicked(move |_| {
            if let Some(ctrl) = st.active_transfer.borrow().as_ref() {
                ctrl.cancel();
            }
        });
    }

    let header = adw::HeaderBar::new();
    let drawer_btn = Button::from_icon_name("open-menu-symbolic");
    drawer_btn.set_tooltip_text(Some("Places & Storage"));
    {
        let sv = split_view.clone();
        drawer_btn.connect_clicked(move |_| sv.set_show_sidebar(!sv.shows_sidebar()));
    }
    header.pack_start(&drawer_btn);

    let new_tab_btn = Button::from_icon_name("tab-new-symbolic");
    new_tab_btn.set_tooltip_text(Some("New Tab"));
    {
        let st = state.clone();
        new_tab_btn.connect_clicked(move |_| {
            let loc = st
                .active_pane()
                .map(|p| p.current_location())
                .unwrap_or_else(|| Location::Local(home_dir()));
            open_new_tab(&st, loc, None);
        });
    }
    header.pack_start(&new_tab_btn);

    let search_toggle = gtk4::ToggleButton::builder()
        .icon_name("system-search-symbolic")
        .tooltip_text("Quick Search")
        .build();
    header.pack_end(&search_toggle);

    let menu_model = gtk4::gio::Menu::new();
    menu_model.append(Some("Toggle Hidden Files"), Some("win.toggle-hidden"));
    menu_model.append(Some("Sort by Name"), Some("win.sort-name"));
    menu_model.append(Some("Sort by Size"), Some("win.sort-size"));
    menu_model.append(Some("Sort by Modified"), Some("win.sort-modified"));
    menu_model.append(Some("Build Name Index"), Some("win.build-index"));
    menu_model.append(Some("Compare Dual Panes"), Some("win.compare-panes"));
    menu_model.append(Some("Disk Usage Treemap"), Some("win.disk-usage"));
    menu_model.append(Some("Settings"), Some("win.settings"));
    let menu_btn = MenuButton::builder()
        .icon_name("view-more-symbolic")
        .menu_model(&menu_model)
        .build();
    header.pack_end(&menu_btn);

    let search_entry = SearchEntry::new();
    search_entry.set_hexpand(true);
    let search_bar = SearchBar::builder()
        .child(&search_entry)
        .show_close_button(true)
        .build();
    search_toggle
        .bind_property("active", &search_bar, "search-mode-enabled")
        .bidirectional()
        .sync_create()
        .build();
    {
        let st = state.clone();
        search_entry.connect_activate(move |entry| {
            let q = entry.text().to_string();
            if q.trim().is_empty() {
                return;
            }
            if let Some(pane) = st.active_pane() {
                let root = match pane.current_location() {
                    Location::Local(p) => p,
                    _ => home_dir(),
                };
                pane.navigate(Location::Search { root, query: q });
            }
        });
    }

    let bottom_bar = build_bottom_bar(&state);
    let sidebar = build_sidebar(&state);
    split_view.set_sidebar(Some(&sidebar));

    let content_box = GtkBox::new(Orientation::Vertical, 0);
    content_box.append(&tab_bar);
    content_box.append(&search_bar);
    content_box.append(&transfer_box);
    tab_view.set_vexpand(true);
    content_box.append(&tab_view);
    content_box.append(&bottom_bar);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&content_box));
    split_view.set_content(Some(&toolbar_view));

    toast_overlay.set_child(Some(&split_view));
    window.set_content(Some(&toast_overlay));

    register_window_actions(&state);

    if session.tabs.is_empty() {
        open_new_tab(&state, Location::Local(home_dir()), None);
    } else {
        for saved in &session.tabs {
            open_new_tab(&state, saved.primary.clone(), saved.secondary.clone());
        }
        if let Some(page) = tab_view.nth_page(session.active_tab as i32).into() {
            let p: adw::TabPage = page;
            tab_view.set_selected_page(&p);
        }
    }

    let st_close = state.clone();
    window.connect_close_request(move |_| {
        st_close.save_session();
        let _ = st_close.settings.borrow().save();
        let _ = st_close.tags.borrow().save();
        glib::Propagation::Proceed
    });

    window.present();
}

pub fn open_new_tab(state: &Rc<AppState>, primary: Location, secondary: Option<Location>) {
    let slot = TabSlot::new(state, primary.clone(), secondary);
    let page = state.tab_view.append(&slot.root);
    page.set_title(&primary.display_title());
    state.slots.borrow_mut().push(slot);
    state.tab_view.set_selected_page(&page);
}

fn build_bottom_bar(state: &Rc<AppState>) -> GtkBox {
    let bar = GtkBox::new(Orientation::Horizontal, 4);
    bar.add_css_class("rf-bottom-bar");
    bar.set_homogeneous(true);

    let btn_mkdir = Button::from_icon_name("folder-new-symbolic");
    btn_mkdir.set_tooltip_text(Some("New Folder"));
    {
        let st = state.clone();
        btn_mkdir.connect_clicked(move |_| dialogs::show_mkdir_dialog(&st));
    }

    let btn_paste = Button::from_icon_name("edit-paste-symbolic");
    btn_paste.set_tooltip_text(Some("Paste"));
    {
        let st = state.clone();
        btn_paste.connect_clicked(move |_| {
            let clip = st.clipboard.borrow().clone();
            if let (Some(c), Some(pane)) = (clip, st.active_pane()) {
                if let Location::Local(dest) = pane.current_location() {
                    st.start_transfer(c.paths, dest, c.mode);
                } else {
                    st.show_toast("Open a local folder to paste");
                }
            } else {
                st.show_toast("Clipboard is empty");
            }
        });
    }

    let btn_dual = Button::from_icon_name("view-dual-symbolic");
    btn_dual.set_tooltip_text(Some("Toggle Portrait Dual Pane"));
    {
        let st = state.clone();
        btn_dual.connect_clicked(move |_| {
            if let Some(slot) = st.active_slot() {
                slot.toggle_dual_pane();
            }
        });
    }

    let btn_undo = Button::from_icon_name("edit-undo-symbolic");
    btn_undo.set_tooltip_text(Some("Undo"));
    {
        let st = state.clone();
        btn_undo.connect_clicked(move |_| match st.undo.borrow_mut().undo() {
            Ok(true) => {
                if let Some(slot) = st.active_slot() {
                    slot.refresh_both();
                }
                st.show_toast("Undone");
            }
            Ok(false) => st.show_toast("Nothing to undo"),
            Err(e) => st.show_toast(&format!("Undo error: {e}")),
        });
    }

    let btn_shelf = Button::from_icon_name("user-bookmarks-symbolic");
    btn_shelf.set_tooltip_text(Some("Open Shelf"));
    {
        let st = state.clone();
        btn_shelf.connect_clicked(move |_| {
            if let Some(pane) = st.active_pane() {
                pane.navigate(Location::Shelf);
            }
        });
    }

    bar.append(&btn_mkdir);
    bar.append(&btn_paste);
    bar.append(&btn_dual);
    bar.append(&btn_undo);
    bar.append(&btn_shelf);
    bar
}

fn build_sidebar(state: &Rc<AppState>) -> ScrolledWindow {
    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::None);
    list.add_css_class("navigation-sidebar");

    let add_item = |list: &ListBox, title: &str, subtitle: Option<String>, loc: Location| {
        let row = ListBoxRow::new();
        let vbox = GtkBox::new(Orientation::Vertical, 2);
        vbox.set_margin_top(6);
        vbox.set_margin_bottom(6);
        vbox.set_margin_start(10);
        vbox.set_margin_end(10);
        let lbl = Label::new(Some(title));
        lbl.set_halign(Align::Start);
        vbox.append(&lbl);
        if let Some(sub) = subtitle {
            let sub_lbl = Label::new(Some(&sub));
            sub_lbl.set_halign(Align::Start);
            sub_lbl.add_css_class("dim-label");
            sub_lbl.add_css_class("caption");
            vbox.append(&sub_lbl);
        }
        row.set_child(Some(&vbox));
        let st = state.clone();
        let gesture = gtk4::GestureClick::new();
        gesture.connect_released(move |_, _, _, _| {
            if let Some(pane) = st.active_pane() {
                pane.navigate(loc.clone());
            }
            st.split_view.set_show_sidebar(false);
        });
        row.add_controller(gesture);
        list.append(&row);
    };

    add_item(&list, "Home", None, Location::Local(home_dir()));
    add_item(&list, "Shelf (Staging Tray)", None, Location::Shelf);

    for bm in state.session.borrow().bookmarks.clone() {
        let name = bm
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "/".to_string());
        add_item(&list, &name, None, Location::Local(bm));
    }

    for m in detect_mounts() {
        let sub = if m.total_bytes > 0 {
            Some(format!(
                "{} free / {} ({})",
                format_size(m.free_bytes),
                format_size(m.total_bytes),
                m.fs_type
            ))
        } else {
            Some(m.fs_type.clone())
        };
        add_item(&list, &m.label, sub, Location::Local(m.path));
    }

    ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .child(&list)
        .build()
}

fn register_window_actions(state: &Rc<AppState>) {
    let win = &state.window;

    let add_action = |name: &str, cb: Box<dyn Fn()>| {
        let action = gtk4::gio::SimpleAction::new(name, None);
        action.connect_activate(move |_, _| cb());
        win.add_action(&action);
    };

    {
        let st = state.clone();
        add_action(
            "toggle-hidden",
            Box::new(move || {
                let mut s = st.settings.borrow_mut();
                s.show_hidden = !s.show_hidden;
                drop(s);
                if let Some(slot) = st.active_slot() {
                    slot.refresh_both();
                }
            }),
        );
    }
    for (name, field) in [
        ("sort-name", SortField::Name),
        ("sort-size", SortField::Size),
        ("sort-modified", SortField::Modified),
    ] {
        let st = state.clone();
        add_action(
            name,
            Box::new(move || {
                let mut s = st.settings.borrow_mut();
                if s.sort_field == field {
                    s.sort_order = match s.sort_order {
                        SortOrder::Ascending => SortOrder::Descending,
                        SortOrder::Descending => SortOrder::Ascending,
                    };
                } else {
                    s.sort_field = field;
                    s.sort_order = SortOrder::Ascending;
                }
                drop(s);
                if let Some(slot) = st.active_slot() {
                    slot.refresh_both();
                }
            }),
        );
    }
    {
        let st = state.clone();
        add_action(
            "build-index",
            Box::new(move || {
                let root = home_dir();
                let idx = st.index.clone();
                let cancel = st.index_cancel.clone();
                cancel.store(false, std::sync::atomic::Ordering::Relaxed);
                let (tx, rx) = bounded::<usize>(1);
                st.show_toast("Indexing Home in background...");
                thread::spawn(move || {
                    let count = if let Ok(mut guard) = idx.lock() {
                        guard.build(&root, &cancel)
                    } else {
                        0
                    };
                    let _ = tx.send(count);
                });
                let st_w = Rc::downgrade(&st);
                glib::timeout_add_local(Duration::from_millis(120), move || {
                    let Some(st) = st_w.upgrade() else {
                        return glib::ControlFlow::Break;
                    };
                    if let Ok(n) = rx.try_recv() {
                        st.show_toast(&format!("Indexed {n} items"));
                        return glib::ControlFlow::Break;
                    }
                    glib::ControlFlow::Continue
                });
            }),
        );
    }
    {
        let st = state.clone();
        add_action(
            "compare-panes",
            Box::new(move || dialogs::show_compare_dialog(&st)),
        );
    }
    {
        let st = state.clone();
        add_action(
            "disk-usage",
            Box::new(move || treemap::show_disk_usage_dialog(&st)),
        );
    }
    {
        let st = state.clone();
        add_action(
            "settings",
            Box::new(move || dialogs::show_settings_dialog(&st)),
        );
    }
}
