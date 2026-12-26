use crate::app::AppState;
use crate::pane::FilePane;
use gtk4::prelude::*;
use gtk4::{Orientation, Paned};
use rf_core::location::Location;
use std::cell::Cell;
use std::rc::Rc;

pub struct TabSlot {
    pub root: Paned,
    pub primary: Rc<FilePane>,
    pub secondary: Rc<FilePane>,
    dual_visible: Cell<bool>,
    focus_secondary: Rc<Cell<bool>>,
}

impl TabSlot {
    pub fn new(
        state: &Rc<AppState>,
        primary_loc: Location,
        secondary_loc: Option<Location>,
    ) -> Rc<Self> {
        let root = Paned::new(Orientation::Vertical);
        root.set_vexpand(true);
        root.set_hexpand(true);
        root.set_wide_handle(true);

        let primary = FilePane::new(state, primary_loc.clone());
        let sec_initial = secondary_loc.clone().unwrap_or(primary_loc);
        let secondary = FilePane::new(state, sec_initial);

        let focus_secondary = Rc::new(Cell::new(false));
        {
            let flag = focus_secondary.clone();
            primary.set_on_focus(move || flag.set(false));
        }
        {
            let flag = focus_secondary.clone();
            secondary.set_on_focus(move || flag.set(true));
        }

        let show_dual = secondary_loc.is_some();
        secondary.root.set_visible(show_dual);

        root.set_start_child(Some(&primary.root));
        root.set_end_child(Some(&secondary.root));
        root.set_resize_start_child(true);
        root.set_resize_end_child(true);
        root.set_shrink_start_child(true);
        root.set_shrink_end_child(true);

        Rc::new(Self {
            root,
            primary,
            secondary,
            dual_visible: Cell::new(show_dual),
            focus_secondary,
        })
    }

    pub fn is_dual_visible(&self) -> bool {
        self.dual_visible.get()
    }

    pub fn toggle_dual_pane(&self) {
        let next = !self.dual_visible.get();
        self.dual_visible.set(next);
        self.secondary.root.set_visible(next);
        if next {
            self.secondary.navigate(self.primary.current_location());
        } else {
            self.focus_secondary.set(false);
        }
    }

    pub fn focused_pane(&self) -> Rc<FilePane> {
        if self.dual_visible.get() && self.focus_secondary.get() {
            self.secondary.clone()
        } else {
            self.primary.clone()
        }
    }

    pub fn refresh_both(&self) {
        self.primary.refresh();
        if self.dual_visible.get() {
            self.secondary.refresh();
        }
    }
}
