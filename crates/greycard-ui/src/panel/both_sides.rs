//! The prototype of tabs on both sides (docs/notes/custom-workspaces.md,
//! "Drawing it in Slint"): the one section stack of app.slint drawn in
//! up to four areas, pinned and scrolling at the left and at the right,
//! from fixed lists. It is here to answer that note's five questions
//! and is no feature: off unless `GREYCARD_BOTH_SIDES` is set, kept in
//! no setting, and with it off the window is given nothing and stays as
//! it was.
//!
//! The right side's scrolling area is the panel as it has always been
//! (`main`): it follows the tab shown, less the picture's sections
//! another area holds, so each is drawn once. A mask's sections are
//! left to it, which is what the note's fifth question is about.

use std::cell::RefCell;
use std::rc::Rc;

use slint::{Model, ModelRc, SharedString, VecModel};

use crate::{App, StackArea, StackSide};

/// The areas other than the main one, by the names the window moves
/// their sections under.
pub(crate) const LEFT_PINNED: &str = "left-pinned";
pub(crate) const LEFT: &str = "left";
pub(crate) const RIGHT_PINNED: &str = "right-pinned";

type Rows = Rc<VecModel<SharedString>>;

/// The three lists, each a model the window keeps for as long as the
/// prototype is on: a section moved is a row taken out of one and put
/// in another, so only that section is made anew.
struct Lists {
    left_pinned: Rows,
    left: Rows,
    right_pinned: Rows,
}

impl Lists {
    fn of(&self, name: &str) -> Option<&Rows> {
        match name {
            LEFT_PINNED => Some(&self.left_pinned),
            LEFT => Some(&self.left),
            RIGHT_PINNED => Some(&self.right_pinned),
            _ => None,
        }
    }

    fn all(&self) -> [&Rows; 3] {
        [&self.left_pinned, &self.left, &self.right_pinned]
    }
}

thread_local! {
    static LISTS: RefCell<Option<Lists>> = const { RefCell::new(None) };
}

/// Whether the developer asked for the prototype.
pub(crate) fn asked() -> bool {
    std::env::var("GREYCARD_BOTH_SIDES").is_ok_and(|v| !v.is_empty() && v != "0")
}

fn rows(names: &[&str]) -> Rows {
    Rc::new(VecModel::from(
        names
            .iter()
            .map(|n| SharedString::from(*n))
            .collect::<Vec<_>>(),
    ))
}

fn area(name: &str, pinned: bool, sections: &Rows) -> StackArea {
    StackArea {
        name: name.into(),
        pinned,
        main: false,
        sections: ModelRc::from(sections.clone()),
    }
}

fn place(list: &Rows, section: &str) -> Option<usize> {
    list.iter().position(|s| s == section)
}

/// The main area asked again what it leaves out.
fn asked_again(app: &App) {
    app.set_areas_epoch(app.get_areas_epoch().wrapping_add(1));
}

/// The prototype turned on, with its first lists.
pub(crate) fn turn_on(app: &App) {
    let lists = Lists {
        left_pinned: rows(&["white-balance"]),
        // Not Color Grading, which a mask shares and which tells the
        // window how big its wheels are drawn: two of them, the mask's
        // and this side's, are two sizes for the one value.
        left: rows(&["light", "color", "mixer", "vignette"]),
        right_pinned: rows(&["curves"]),
    };
    let main = StackArea {
        name: "main".into(),
        pinned: false,
        main: true,
        sections: ModelRc::default(),
    };
    let right = StackSide {
        left: false,
        areas: ModelRc::new(VecModel::from(vec![
            area(RIGHT_PINNED, true, &lists.right_pinned),
            main,
        ])),
    };
    let left = StackSide {
        left: true,
        areas: ModelRc::new(VecModel::from(vec![
            area(LEFT_PINNED, true, &lists.left_pinned),
            area(LEFT, false, &lists.left),
        ])),
    };
    LISTS.with(|l| *l.borrow_mut() = Some(lists));
    app.on_area_skips(|section, _epoch| {
        LISTS.with(|l| {
            l.borrow()
                .as_ref()
                .is_some_and(|l| l.all().iter().any(|list| place(list, &section).is_some()))
        })
    });
    app.set_stack_sides(ModelRc::new(VecModel::from(vec![right, left])));
    app.set_both_sides(true);
    asked_again(app);
}

pub(crate) fn install(app: &App) {
    if asked() {
        turn_on(app);
    }
}

/// A section taken from whichever area lists it and put last in the
/// area `to`; to "main", given back to the tab it is of. The tests'
/// alone: the window has no way to ask for it yet.
#[cfg(test)]
pub(crate) fn move_to(app: &App, section: &str, to: &str) {
    LISTS.with(|l| {
        let l = l.borrow();
        let Some(l) = l.as_ref() else { return };
        for list in l.all() {
            if let Some(at) = place(list, section) {
                list.remove(at);
            }
        }
        if let Some(list) = l.of(to) {
            list.push(section.into());
        }
    });
    asked_again(app);
}

/// A heading dragged within one of the prototype's areas: whether the
/// move was one of theirs, and so not a built-in view's.
pub(crate) fn moved(name: &str, from: usize, slot: usize) -> bool {
    LISTS.with(|l| {
        let l = l.borrow();
        let Some(list) = l.as_ref().and_then(|l| l.of(name)) else {
            return false;
        };
        if let Some(to) = crate::panel::order::destination(list.row_count(), from, slot) {
            let section = list.remove(from);
            list.insert(to, section);
        }
        true
    })
}

/// The sections of the area `name`, as they stand.
#[cfg(test)]
pub(crate) fn sections(name: &str) -> Vec<String> {
    LISTS.with(|l| {
        l.borrow()
            .as_ref()
            .and_then(|l| l.of(name))
            .map(|list| list.iter().map(|s| s.to_string()).collect())
            .unwrap_or_default()
    })
}

#[cfg(test)]
mod tests;
