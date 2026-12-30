//! Develop's tabs as the user arranges them, on Settings' Tabs: a
//! built-in tab's sections hidden, a built-in tab hidden from the tool
//! strip, and custom tabs, each a named list of the picture's sections
//! from Edit, Effects, and Film.
//!
//! What is hidden is the panel's alone, as the order is (`order`): a
//! hidden section's values still develop, and a custom tab edits the
//! same fields its sections edit on their own tabs. One section stack
//! in app.slint draws Edit, Masks, Effects, Film, and the custom tab
//! shown (`picture-tab`), so a custom tab needs no layout of its own:
//! its list is `custom-order`, and every section it may hold is one of
//! that stack's slots.
//!
//! Crop, Masks, and Retouch are tools on the picture, their tabs keyed
//! to them, so a custom tab holds none of their sections; a mask's
//! sections stay on Masks.
//!
//! Favorites is a custom tab made for every user (`FAVORITES`): the
//! star in a section's heading puts the section in it or takes it out.
//! It starts empty and hidden, the first section added shows it, and only the user hides
//! it again; it is never renamed or removed.

use std::cell::RefCell;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{App, SidebarEntry, TabRow, TabSectionRow, tr};

/// A custom tab as the settings keep it: an id the tool strip knows it
/// by (`custom-` and a number), its name as typed, its icon's name
/// (`sidebars::CUSTOM_ICONS`), and its sections in its own order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomTab {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub sections: Vec<String>,
    /// The chord that opens it, as `keys::parse` names it; empty for
    /// none. Set in Settings, Keys.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
}

impl CustomTab {
    /// Its name as the strip and Settings say it: Favorites' in the
    /// language on show, any other's as typed.
    pub(crate) fn title(&self) -> String {
        if self.id == FAVORITES {
            // The custom tab the menus of section headings fill
            tr!("Favorites")
        } else {
            self.name.clone()
        }
    }
}

/// Favorites' id: a custom tab every user has (`Layout::tidy`).
pub(crate) const FAVORITES: &str = "favorites";

/// A picture section a tab may list: its name in the order and the
/// slots, the built-in view it belongs to, and its title's words.
pub(crate) struct Section {
    pub(crate) id: &'static str,
    pub(crate) view: &'static str,
    pub(crate) name: fn() -> String,
}

/// Every section a custom tab may hold, in the built-in tabs' first
/// orders: Edit's, then Effects', then Film's.
pub(crate) const SECTIONS: &[Section] = &[
    Section {
        id: "look",
        view: "develop",
        name: || tr!("Look"),
    },
    Section {
        id: "white-balance",
        view: "develop",
        name: || tr!("White balance"),
    },
    Section {
        id: "camera",
        view: "develop",
        name: || tr!("Camera profile"),
    },
    Section {
        id: "light",
        view: "develop",
        name: || tr!("Light"),
    },
    Section {
        id: "color",
        view: "develop",
        name: || tr!("Color"),
    },
    Section {
        id: "curves",
        view: "develop",
        name: || tr!("Curves"),
    },
    Section {
        id: "mixer",
        view: "develop",
        name: || tr!("Color mixer"),
    },
    Section {
        id: "black-and-white",
        view: "develop",
        name: || tr!("Black and white"),
    },
    Section {
        id: "grading",
        view: "develop",
        name: || tr!("Color grading"),
    },
    Section {
        id: "tint",
        view: "develop",
        name: || tr!("Color tint"),
    },
    Section {
        id: "noise",
        view: "develop",
        name: || tr!("Noise"),
    },
    Section {
        id: "lens",
        view: "develop",
        name: || tr!("Lens"),
    },
    Section {
        id: "detail",
        view: "develop",
        name: || tr!("Detail"),
    },
    Section {
        id: "sharpen",
        view: "develop",
        name: || tr!("Sharpen"),
    },
    Section {
        id: "output-sharpen",
        view: "develop",
        name: || tr!("Output sharpen"),
    },
    Section {
        id: "proof",
        view: "develop",
        name: || tr!("Soft proof"),
    },
    Section {
        id: "monitor",
        view: "develop",
        name: || tr!("Monitor"),
    },
    Section {
        id: "demosaic",
        view: "develop",
        name: || tr!("Demosaic"),
    },
    Section {
        id: "vignette",
        view: "effects",
        name: || tr!("Vignette"),
    },
    Section {
        id: "grain",
        view: "effects",
        name: || tr!("Grain"),
    },
    Section {
        id: "bloom",
        view: "effects",
        name: || tr!("Bloom"),
    },
    Section {
        id: "halation",
        view: "effects",
        name: || tr!("Halation"),
    },
    Section {
        id: "diffusion",
        view: "effects",
        name: || tr!("Diffusion"),
    },
    Section {
        id: "lens-blur",
        view: "effects",
        name: || tr!("Lens blur"),
    },
    Section {
        id: "negative",
        view: "film",
        name: || tr!("Negative"),
    },
    Section {
        id: "film",
        view: "film",
        name: || tr!("Film"),
    },
];

/// The built-in tabs whose sections can be hidden, by tool id, and the
/// view their sections are in.
const HIDEABLE: &[(&str, &str)] = &[("edit", "develop"), ("effects", "effects")];

/// The tabs that can be hidden from the tool strip: every built-in and
/// Favorites, so long as one tab, built-in or custom, stays on show. A
/// custom tab the user made is removed instead.
const TABS_HIDEABLE: &[&str] = &[
    "edit", "crop", "masks", "remove", "effects", "film", FAVORITES,
];

/// The view whose sections a built-in tab draws, for those a custom
/// tab can hold too.
fn view_of_tab(id: &str) -> Option<&'static str> {
    match id {
        "edit" => Some("develop"),
        "effects" => Some("effects"),
        "film" => Some("film"),
        _ => None,
    }
}

/// The panel tab a strip id shows, "Custom" for a custom tab.
pub(crate) fn panel_tab_of(id: &str) -> &'static str {
    match id {
        "edit" => "Develop",
        "crop" => "Crop",
        "masks" => "Masks",
        "remove" => "Retouch",
        "effects" => "Effects",
        "film" => "Film",
        "info" => "Info",
        _ => "Custom",
    }
}

/// The strip id of a built-in panel tab, "" for one not on the strip.
fn tab_id_of(panel_tab: &str) -> &'static str {
    match panel_tab {
        "Develop" => "edit",
        "Crop" => "crop",
        "Masks" => "masks",
        "Retouch" => "remove",
        "Effects" => "effects",
        "Film" => "film",
        _ => "",
    }
}

/// What the user has arranged, as the settings keep it.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Layout {
    /// A built-in view's hidden sections, by view.
    pub(crate) hidden_sections: BTreeMap<String, Vec<String>>,
    /// The built-in tabs off the tool strip, by tool id.
    pub(crate) hidden_tabs: Vec<String>,
    pub(crate) custom: Vec<CustomTab>,
    /// The tabs' order on the tool strip, by id, as last dragged: a tab
    /// not named here goes after those that are, in its first place.
    pub(crate) tab_order: Vec<String>,
    /// Hidden built-in tabs on the strip all the same, for an edit the
    /// photo on screen holds that no tab on show draws. Not kept.
    pub(crate) ghost_tabs: Vec<String>,
    /// A hidden built-in tab open now, by its key or for a pick: on the
    /// strip, marked as hidden, until the panel leaves it. Not kept.
    pub(crate) visiting: Option<String>,
    /// Whether the strip's group of hidden tabs, at its foot, is open:
    /// shut, it holds only the marked ones. Shut at each start.
    pub(crate) hidden_open: bool,
}

impl Layout {
    pub(crate) fn from_settings(s: &crate::settings::Settings) -> Self {
        // Favorites first met: what was starred while it was a list of
        // its own goes in it, and with nothing starred it starts hidden.
        let mut hidden_tabs = s.hidden_tabs.clone();
        let mut custom = s.custom_tabs.clone();
        if !custom.iter().any(|t| t.id == FAVORITES) {
            if s.favorite_sections.is_empty() {
                hidden_tabs.push(FAVORITES.to_string());
            }
            custom.insert(0, favorites(s.favorite_sections.clone()));
        }
        let mut layout = Self {
            hidden_sections: s.hidden_sections.clone(),
            hidden_tabs,
            custom,
            tab_order: s.tab_order.clone(),
            ghost_tabs: Vec::new(),
            visiting: None,
            hidden_open: false,
        };
        layout.tidy();
        layout
    }

    /// Names no section or tab has any more, and repeats, left out; a
    /// custom tab with no id or one taken given a fresh one.
    pub(crate) fn tidy(&mut self) {
        for (view, names) in self.hidden_sections.iter_mut() {
            let mut kept: Vec<String> = Vec::new();
            for n in names.drain(..) {
                if SECTIONS.iter().any(|s| s.id == n && s.view == view) && !kept.contains(&n) {
                    kept.push(n);
                }
            }
            *names = kept;
        }
        self.hidden_sections
            .retain(|view, names| !names.is_empty() && HIDEABLE.iter().any(|(_, v)| v == view));
        let mut tabs: Vec<String> = Vec::new();
        for t in self.hidden_tabs.drain(..) {
            if TABS_HIDEABLE.contains(&t.as_str()) && !tabs.contains(&t) {
                tabs.push(t);
            }
        }
        self.hidden_tabs = tabs;
        if !self.custom.iter().any(|t| t.id == FAVORITES) {
            self.custom.insert(0, favorites(Vec::new()));
            self.hidden_tabs.push(FAVORITES.to_string());
        }
        let mut seen: Vec<String> = Vec::new();
        for tab in self.custom.iter_mut() {
            if tab.id == FAVORITES && !seen.contains(&tab.id) {
                tab.name.clear();
                tab.icon = FAVORITES_ICON.to_string();
            } else if !tab.id.starts_with("custom-") || seen.contains(&tab.id) {
                tab.id = fresh_id(&seen);
            }
            seen.push(tab.id.clone());
            let mut sections: Vec<String> = Vec::new();
            for n in tab.sections.drain(..) {
                if SECTIONS.iter().any(|s| s.id == n) && !sections.contains(&n) {
                    sections.push(n);
                }
            }
            tab.sections = sections;
        }
        let mut order: Vec<String> = Vec::new();
        for id in self.tab_order.drain(..) {
            let known = crate::sidebars::DEVELOP_TOOLS.iter().any(|t| t.id == id)
                || self.custom.iter().any(|t| t.id == id);
            if known && !order.contains(&id) {
                order.push(id);
            }
        }
        self.tab_order = order;
        self.keep_one();
    }

    /// The custom tabs on show: all but Favorites while it is hidden.
    fn custom_shown(&self) -> impl Iterator<Item = &CustomTab> {
        self.custom.iter().filter(|t| self.tab_shown(&t.id))
    }

    /// One tab on show at the least: with every built-in hidden and no
    /// custom tab on show, Edit comes back.
    fn keep_one(&mut self) -> bool {
        let none = self.custom_shown().next().is_none()
            && crate::sidebars::DEVELOP_TOOLS
                .iter()
                .all(|t| !self.tab_shown(t.id));
        if none {
            self.hidden_tabs.retain(|t| t != "edit");
        }
        none
    }

    /// The tabs on show, not counting a hidden one drawn for an edit.
    fn shown_count(&self) -> usize {
        crate::sidebars::DEVELOP_TOOLS
            .iter()
            .filter(|t| self.tab_shown(t.id))
            .count()
            + self.custom_shown().count()
    }

    /// Whether `section` is in a custom tab on show, and so on show
    /// there.
    pub(crate) fn in_custom(&self, section: &str) -> bool {
        self.custom_shown()
            .any(|t| t.sections.iter().any(|s| s == section))
    }

    /// Whether custom tab `id` lists `section`.
    pub(crate) fn holds(&self, id: &str, section: &str) -> bool {
        self.custom(id)
            .is_some_and(|t| t.sections.iter().any(|s| s == section))
    }

    /// `section` put into Favorites or taken out of it: in at the end,
    /// and Favorites shown if hidden, so a section is never lost; out, and
    /// Favorites stays as the user left it, empty or not. Whether it is
    /// in now; None for a section no tab can hold.
    pub(crate) fn star(&mut self, section: &str) -> Option<bool> {
        if !SECTIONS.iter().any(|s| s.id == section) {
            return None;
        }
        let tab = self.custom_mut(FAVORITES)?;
        if tab.sections.iter().any(|s| s == section) {
            tab.sections.retain(|s| s != section);
            return Some(false);
        }
        tab.sections.push(section.to_string());
        self.hidden_tabs.retain(|t| t != FAVORITES);
        Some(true)
    }

    /// Whether `view`'s `section`, which holds an edit when `changed`,
    /// is drawn though hidden: no tab on show would draw it otherwise.
    pub(crate) fn section_ghost(&self, view: &str, section: &str, changed: bool) -> bool {
        changed && !self.section_shown(view, section) && !self.in_custom(section)
    }

    /// Whether hidden built-in tab `id` belongs on the strip all the
    /// same: it holds a change (`dot`), and, for one whose sections a
    /// custom tab can hold, not every changed one (`changed`) is in a
    /// custom tab. A dot with no section changed is an edit no section
    /// names, which only the tab itself shows.
    pub(crate) fn tab_ghost(&self, id: &str, dot: bool, changed: &dyn Fn(&str) -> bool) -> bool {
        if self.tab_shown(id) || !dot {
            return false;
        }
        let Some(view) = view_of_tab(id) else {
            return true;
        };
        let mut any = false;
        for s in SECTIONS.iter().filter(|s| s.view == view) {
            if changed(s.id) {
                any = true;
                if !self.in_custom(s.id) {
                    return true;
                }
            }
        }
        !any
    }

    /// Where E (Edit) goes, and where W (the white balance's pipette):
    /// Edit while it is on the strip; else the first tab on show, and
    /// the first custom tab on the strip holding the white balance, or
    /// Edit all the same, drawn for the pick.
    pub(crate) fn routes(&self) -> (String, String) {
        let strip = self.strip();
        if strip.iter().any(|t| t == "edit") {
            return ("edit".into(), "edit".into());
        }
        let white = strip
            .iter()
            .find(|id| {
                self.custom(id)
                    .is_some_and(|t| t.sections.iter().any(|s| s == "white-balance"))
            })
            .cloned()
            .unwrap_or_else(|| "edit".into());
        (self.fallback(), white)
    }

    /// Where the panel goes when the tab it shows is gone: the first
    /// tab on show on the strip.
    pub(crate) fn fallback(&self) -> String {
        self.ordered()
            .into_iter()
            .find(|id| self.tab_shown(id))
            .unwrap_or_else(|| "edit".to_string())
    }

    pub(crate) fn section_shown(&self, view: &str, section: &str) -> bool {
        !self
            .hidden_sections
            .get(view)
            .is_some_and(|names| names.iter().any(|n| n == section))
    }

    pub(crate) fn tab_shown(&self, id: &str) -> bool {
        !self.hidden_tabs.iter().any(|t| t == id)
    }

    pub(crate) fn custom(&self, id: &str) -> Option<&CustomTab> {
        self.custom.iter().find(|t| t.id == id)
    }

    fn custom_mut(&mut self, id: &str) -> Option<&mut CustomTab> {
        self.custom.iter_mut().find(|t| t.id == id)
    }

    /// Custom tab `id` opened by `chord`, empty for none. Whether it
    /// changed.
    pub(crate) fn set_key(&mut self, id: &str, chord: &str) -> bool {
        match self.custom_mut(id) {
            Some(t) if t.key != chord => {
                t.key = chord.to_string();
                true
            }
            _ => false,
        }
    }

    /// The custom tab `chord` opens, if one does.
    pub(crate) fn tab_on(&self, chord: &str) -> Option<&CustomTab> {
        if chord.is_empty() {
            return None;
        }
        self.custom.iter().find(|t| t.key == chord)
    }

    /// A custom tab named `name`, trimmed; a blank name keeps the one
    /// it had. Whether the name changed.
    pub(crate) fn rename(&mut self, id: &str, name: &str) -> bool {
        let name = name.trim();
        match self.custom_mut(id) {
            Some(t) if t.id != FAVORITES && !name.is_empty() && t.name != name => {
                t.name = name.to_string();
                true
            }
            _ => false,
        }
    }

    /// Every tab's id, built-in and custom, shown or not, in the
    /// strip's order: `tab_order`'s first, then the rest as they come
    /// (the built-ins in their first order, then the custom tabs).
    pub(crate) fn ordered(&self) -> Vec<String> {
        let all = crate::sidebars::DEVELOP_TOOLS
            .iter()
            .map(|t| t.id.to_string())
            .chain(self.custom.iter().map(|t| t.id.clone()));
        let mut out: Vec<String> = self
            .tab_order
            .iter()
            .filter(|id| {
                crate::sidebars::DEVELOP_TOOLS
                    .iter()
                    .any(|t| t.id == id.as_str())
                    || self.custom(id).is_some()
            })
            .cloned()
            .collect();
        for id in all {
            if !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }

    /// The ids on Develop's tool strip while its group of hidden tabs
    /// is shut, top first: every tab on show, in the strip's order, then
    /// the marked hidden ones (`marked`).
    pub(crate) fn strip(&self) -> Vec<String> {
        self.rows()
            .into_iter()
            .filter(|id| self.tab_shown(id) || self.marked(id))
            .collect()
    }

    /// Every row the strip has, drawn or folded away: the tabs on show
    /// in the strip's order, then every hidden one, the group at its
    /// foot. A drag opens the group, so the rows stay put through one.
    pub(crate) fn rows(&self) -> Vec<String> {
        let ordered = self.ordered();
        let shown = ordered.iter().filter(|id| self.tab_shown(id));
        let hidden = ordered.iter().filter(|id| !self.tab_shown(id));
        shown.chain(hidden).cloned().collect()
    }

    /// Whether row `id` is folded away while the hidden group is shut:
    /// hidden, and neither holding an edit nor open.
    pub(crate) fn folded(&self, id: &str) -> bool {
        !self.tab_shown(id) && !self.marked(id)
    }

    /// Whether row `id` stays out of the hidden group when dropped on
    /// it: a custom tab (removed, not hidden), or the last on show.
    pub(crate) fn fixed(&self, id: &str) -> bool {
        !TABS_HIDEABLE.contains(&id) || (self.tab_shown(id) && self.shown_count() <= 1)
    }

    /// Where the hidden group starts on the strip: the count of tabs on
    /// show.
    pub(crate) fn split(&self) -> usize {
        self.shown_count()
    }

    /// The tabs hidden, built-in and Favorites, whether on the strip
    /// now or not.
    pub(crate) fn hidden_count(&self) -> usize {
        crate::sidebars::DEVELOP_TOOLS
            .iter()
            .filter(|t| !self.tab_shown(t.id))
            .count()
            + usize::from(!self.tab_shown(FAVORITES))
    }

    /// Whether tab `id` is on the strip though hidden: for an edit, or
    /// open now.
    pub(crate) fn marked(&self, id: &str) -> bool {
        !self.tab_shown(id)
            && (self.ghost_tabs.iter().any(|t| t == id) || self.visiting.as_deref() == Some(id))
    }

    /// The tab at `from` on the strip moved to before the one at `slot`
    /// (the strip's length for the end), as a section is in a stack. A
    /// hidden tab keeps its place among the others.
    /// Its `from` and `slot` index `rows`: a hidden tab dragged out of
    /// the group is shown, put at `slot` among the tabs on show.
    pub(crate) fn move_tab(&mut self, from: usize, slot: usize) -> bool {
        let split = self.split();
        if slot > split {
            return false;
        }
        if from >= split {
            let Some(id) = self.rows().get(from).cloned() else {
                return false;
            };
            self.hidden_tabs.retain(|t| *t != id);
            let Some(at) = self.rows().iter().position(|t| *t == id) else {
                return true;
            };
            // `slot` named a place among the old tabs on show.
            let slot = if slot == split {
                split + 1
            } else {
                slot + usize::from(at <= slot)
            };
            self.move_tab(at, slot);
            return true;
        }
        let strip: Vec<String> = self.rows().into_iter().take(split).collect();
        let Some(to) = crate::panel::order::destination(strip.len(), from, slot) else {
            return false;
        };
        let id = strip[from].clone();
        let mut moved = strip.clone();
        moved.remove(from);
        moved.insert(to, id.clone());
        // Into the full order: before the tab it now precedes on the
        // strip, or after the one it now follows at the foot.
        let mut order = self.ordered();
        order.retain(|t| *t != id);
        let at = match moved.get(to + 1) {
            Some(next) => order.iter().position(|t| t == next).unwrap_or(order.len()),
            None => moved
                .get(to.wrapping_sub(1))
                .and_then(|prev| order.iter().position(|t| t == prev))
                .map_or(order.len(), |p| p + 1),
        };
        order.insert(at, id);
        if order == self.ordered() {
            return false;
        }
        self.tab_order = order;
        true
    }

    /// The tab one place up from `id` (`by` < 0) or down among those
    /// drawn, `absent` not drawn (the Film tab without its data); and
    /// the strip slot that puts `id` past it.
    fn neighbour(&self, id: &str, by: i32, absent: &str) -> Option<usize> {
        let strip = self.strip();
        let drawn: Vec<&String> = strip
            .iter()
            .filter(|t| t.as_str() != absent && self.tab_shown(t))
            .collect();
        let at = drawn.iter().position(|t| t.as_str() == id)?;
        let other = if by < 0 {
            drawn.get(at.checked_sub(1)?)?
        } else {
            drawn.get(at + 1)?
        };
        let other_at = strip.iter().position(|t| t == *other)?;
        Some(if by < 0 { other_at } else { other_at + 1 })
    }

    /// Tab `id` one place up the strip (`by` < 0) or down, past the
    /// next tab drawn (`absent` is not).
    pub(crate) fn nudge(&mut self, id: &str, by: i32, absent: &str) -> bool {
        let Some(from) = self.strip().iter().position(|t| t == id) else {
            return false;
        };
        let Some(slot) = self.neighbour(id, by, absent) else {
            return false;
        };
        self.move_tab(from, slot)
    }

    /// Custom tab `id` gone, from the order too, so a new tab given its
    /// id starts at the foot.
    pub(crate) fn remove(&mut self, id: &str) -> bool {
        if id == FAVORITES {
            return false;
        }
        let before = self.custom.len();
        self.custom.retain(|t| t.id != id);
        self.tab_order.retain(|t| t != id);
        self.keep_one();
        self.custom.len() != before
    }

    /// A new custom tab, holding Edit's sections on show so it starts
    /// as the tab most made over; its id.
    pub(crate) fn add(&mut self, name: String) -> String {
        let ids: Vec<String> = self.custom.iter().map(|t| t.id.clone()).collect();
        let id = fresh_id(&ids);
        let sections = SECTIONS
            .iter()
            .filter(|s| s.view == "develop" && self.section_shown("develop", s.id))
            .map(|s| s.id.to_string())
            .collect();
        self.custom.push(CustomTab {
            id: id.clone(),
            name,
            icon: crate::sidebars::CUSTOM_ICONS[0].0.to_string(),
            sections,
            key: String::new(),
        });
        id
    }

    /// `section` put on or off tab `tab`: for a custom tab whether it
    /// lists it (added at the end), for a built-in one whether it is
    /// hidden. False when nothing changed.
    pub(crate) fn set_section(&mut self, tab: &str, section: &str, on: bool) -> bool {
        if let Some(custom) = self.custom_mut(tab) {
            let has = custom.sections.iter().any(|s| s == section);
            if on == has || !SECTIONS.iter().any(|s| s.id == section) {
                return false;
            }
            if on {
                custom.sections.push(section.to_string());
            } else {
                custom.sections.retain(|s| s != section);
            }
            return true;
        }
        let Some((_, view)) = HIDEABLE.iter().find(|(t, _)| *t == tab) else {
            return false;
        };
        if !SECTIONS.iter().any(|s| s.id == section && s.view == *view)
            || self.section_shown(view, section) == on
        {
            return false;
        }
        let names = self.hidden_sections.entry(view.to_string()).or_default();
        if on {
            names.retain(|n| n != section);
        } else {
            names.push(section.to_string());
        }
        self.hidden_sections.retain(|_, names| !names.is_empty());
        true
    }

    pub(crate) fn set_tab_shown(&mut self, id: &str, shown: bool) -> bool {
        if !TABS_HIDEABLE.contains(&id) || self.tab_shown(id) == shown {
            return false;
        }
        // The last tab on show stays.
        if !shown && self.shown_count() <= 1 {
            return false;
        }
        if shown {
            self.hidden_tabs.retain(|t| t != id);
        } else {
            self.hidden_tabs.push(id.to_string());
        }
        true
    }

    /// The section at `from` in custom tab `id`'s order moved to before
    /// the one at `slot` (its length for the end), as `order::moved`
    /// does a built-in view's.
    pub(crate) fn moved(&mut self, id: &str, from: usize, slot: usize) -> bool {
        let Some(tab) = self.custom_mut(id) else {
            return false;
        };
        let Some(to) = crate::panel::order::destination(tab.sections.len(), from, slot) else {
            return false;
        };
        let section = tab.sections.remove(from);
        tab.sections.insert(to, section);
        true
    }
}

/// Favorites' icon (`sidebars::CUSTOM_ICONS`).
const FAVORITES_ICON: &str = "star";

/// Favorites as first made, holding `sections`.
fn favorites(sections: Vec<String>) -> CustomTab {
    CustomTab {
        id: FAVORITES.to_string(),
        name: String::new(),
        icon: FAVORITES_ICON.to_string(),
        sections,
        key: String::new(),
    }
}

fn fresh_id(taken: &[String]) -> String {
    (1..)
        .map(|n| format!("custom-{n}"))
        .find(|id| !taken.contains(id))
        .unwrap_or_default()
}

thread_local! {
    static LAYOUT: RefCell<Layout> = RefCell::new(Layout::default());
    /// The tab whose sections Settings' Tabs lists, "" for none.
    static EDITING: RefCell<String> = const { RefCell::new(String::new()) };
    /// The tab the strip's menu was last opened on, "" for the strip.
    static MENU: RefCell<String> = const { RefCell::new(String::new()) };
}

pub(crate) fn with<R>(f: impl FnOnce(&Layout) -> R) -> R {
    LAYOUT.with(|l| f(&l.borrow()))
}

/// The tool strip's rows: the built-ins' as `sidebars` makes them and
/// each custom tab's name and icon.
pub(crate) fn develop_tool_rows(
    built_in: impl Fn(&crate::sidebars::Entry) -> SidebarEntry,
) -> Vec<SidebarEntry> {
    with(|layout| {
        layout
            .rows()
            .iter()
            .filter_map(|id| {
                if let Some(t) = crate::sidebars::DEVELOP_TOOLS.iter().find(|t| t.id == id) {
                    return Some(built_in(t));
                }
                layout.custom(id).map(|t| SidebarEntry {
                    id: t.id.as_str().into(),
                    name: t.title().into(),
                    key: if t.key.is_empty() {
                        Default::default()
                    } else {
                        crate::keys::platform(&t.key, cfg!(target_os = "macos")).into()
                    },
                    icon: crate::sidebars::custom_icon(&t.icon),
                })
            })
            .collect()
    })
}

/// Whether one of `sections` holds a change from the frame's default,
/// by the panel's reset flags.
pub(crate) fn any_changed(resets: &crate::SectionResets, sections: &[String]) -> bool {
    sections.iter().any(|s| match s.as_str() {
        "look" => resets.look,
        "white-balance" => resets.white_balance,
        "camera" => resets.camera,
        "light" => resets.light,
        "film" => resets.film,
        "color" => resets.color,
        "curves" => resets.curves,
        "mixer" => resets.mixer,
        "black-and-white" => resets.black_and_white,
        "negative" => resets.negative,
        "grading" => resets.grading,
        "tint" => resets.tint,
        "detail" => resets.detail,
        "noise" => resets.noise,
        "lens" => resets.lens,
        "sharpen" => resets.sharpen,
        "output-sharpen" => resets.output_sharpen,
        "vignette" => resets.vignette,
        "grain" => resets.grain,
        "bloom" => resets.bloom,
        "halation" => resets.halation,
        "diffusion" => resets.diffusion,
        "lens-blur" => resets.lens_blur,
        "demosaic" => resets.demosaic,
        _ => false,
    })
}

fn strings(list: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        list.iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

/// The custom tab `id`'s sections in `custom-order`.
fn show_custom_order(app: &App, id: &str) {
    let sections = with(|l| l.custom(id).map(|t| t.sections.clone()).unwrap_or_default());
    app.set_custom_order(strings(&sections));
}

/// Tab `id`'s row on Settings' Tabs and in the strip's menu.
fn tab_row(layout: &Layout, id: &str) -> Option<TabRow> {
    if let Some(t) = crate::sidebars::DEVELOP_TOOLS.iter().find(|t| t.id == id) {
        return Some(TabRow {
            id: t.id.into(),
            name: (t.name)().into(),
            icon: slint::Image::load_from_svg_data(t.icon).unwrap_or_default(),
            custom: false,
            shown: layout.tab_shown(t.id),
            can_hide: TABS_HIDEABLE.contains(&t.id)
                && (!layout.tab_shown(t.id) || layout.shown_count() > 1),
            can_edit: HIDEABLE.iter().any(|(tab, _)| *tab == t.id),
            icon_name: Default::default(),
        });
    }
    // Favorites is drawn as a built-in is, shown or hidden, never
    // renamed or removed; its sections are chosen as a custom tab's.
    layout.custom(id).map(|t| {
        let made = t.id != FAVORITES;
        TabRow {
            id: t.id.as_str().into(),
            name: t.title().into(),
            icon: crate::sidebars::custom_icon(&t.icon),
            custom: made,
            shown: layout.tab_shown(&t.id),
            can_hide: !made && (!layout.tab_shown(&t.id) || layout.shown_count() > 1),
            can_edit: true,
            icon_name: t.icon.as_str().into(),
        }
    })
}

/// How many columns Settings lists a tab's sections in.
const COLUMNS: usize = 3;

/// The sections tab `id` can hold and whether each is on: a custom
/// tab's own first, in its order, then the rest; a built-in's own.
/// None for a tab with no sections to choose. Each row's `col` puts
/// them in columns that read down, the last the shortest.
fn section_rows(layout: &Layout, id: &str) -> Vec<TabSectionRow> {
    let mut rows = listed_sections(layout, id);
    let per = rows.len().div_ceil(COLUMNS).max(1);
    for (i, row) in rows.iter_mut().enumerate() {
        row.col = i32::try_from(i / per).unwrap_or(0);
    }
    rows
}

/// `section_rows` in one list, before the columns are given.
fn listed_sections(layout: &Layout, id: &str) -> Vec<TabSectionRow> {
    if let Some(custom) = layout.custom(id) {
        let listed = custom
            .sections
            .iter()
            .filter_map(|id| SECTIONS.iter().find(|s| s.id == id));
        let rest = SECTIONS
            .iter()
            .filter(|s| !custom.sections.iter().any(|c| c == s.id));
        listed
            .map(|s| (s, true))
            .chain(rest.map(|s| (s, false)))
            .map(|(s, on)| TabSectionRow {
                id: s.id.into(),
                name: (s.name)().into(),
                on,
                col: 0,
            })
            .collect()
    } else if let Some((_, view)) = HIDEABLE.iter().find(|(t, _)| *t == id) {
        SECTIONS
            .iter()
            .filter(|s| s.view == *view)
            .map(|s| TabSectionRow {
                id: s.id.into(),
                name: (s.name)().into(),
                on: layout.section_shown(view, s.id),
                col: 0,
            })
            .collect()
    } else {
        Vec::new()
    }
}

/// The tab rows, in the strip's order, and, for the tab being edited,
/// its section rows on Settings' Tabs.
fn show_rows(app: &App) {
    let editing = EDITING.with(|e| e.borrow().clone());
    let rows: Vec<TabRow> = with(|layout| {
        layout
            .ordered()
            .iter()
            .filter_map(|id| tab_row(layout, id))
            .collect()
    });
    app.set_tab_rows(ModelRc::new(VecModel::from(rows)));
    let sections = with(|layout| section_rows(layout, &editing));
    app.set_tab_sections(ModelRc::new(VecModel::from(sections)));
    app.set_tab_editing(editing.into());
    show_menu(app);
}

/// The tab on the strip that is not drawn: none, since the Film tab
/// holds the negative's conversion, which every frame has.
fn absent(_app: &App) -> &'static str {
    ""
}

/// The strip's menu, for the tab it was opened on (`MENU`): its name,
/// its sections, the built-in tabs to show or hide, and whether it can
/// move up or down. Kept current while the menu is up.
fn show_menu(app: &App) {
    let id = MENU.with(|m| m.borrow().clone());
    let absent = absent(app);
    let (row, sections, tabs, up, down) = with(|layout| {
        (
            tab_row(layout, &id),
            section_rows(layout, &id),
            layout
                .ordered()
                .iter()
                .filter(|t| TABS_HIDEABLE.contains(&t.as_str()))
                .filter_map(|t| tab_row(layout, t))
                .collect::<Vec<_>>(),
            layout.neighbour(&id, -1, absent).is_some(),
            layout.neighbour(&id, 1, absent).is_some(),
        )
    });
    app.set_tool_menu_id(id.as_str().into());
    app.set_tool_menu_name(row.as_ref().map(|r| r.name.clone()).unwrap_or_default());
    app.set_tool_menu_custom(row.as_ref().is_some_and(|r| r.custom));
    app.set_tool_menu_up(up);
    app.set_tool_menu_down(down);
    app.set_tool_menu_sections(ModelRc::new(VecModel::from(sections)));
    app.set_tool_menu_tabs(ModelRc::new(VecModel::from(tabs)));
}

/// Everything the layout shows: the strip, its dots, the rows, and the
/// stack's slots asked again.
fn show_all(app: &App) {
    crate::sidebars::show_develop_tools(app);
    app.set_panels_epoch(app.get_panels_epoch().wrapping_add(1));
    show_rows(app);
    check_tab(app);
    app.window().request_redraw();
}

/// Custom tab `id` opened by `chord`, empty for none: kept, saved and
/// shown. False for a tab not known or a chord it already has.
pub(crate) fn set_tab_key(app: &App, id: &str, chord: &str) -> bool {
    change(app, |l| l.set_key(id, chord))
}

/// Every custom tab's key taken off, for Reset to defaults.
pub(crate) fn clear_tab_keys(app: &App) {
    change(app, |l| {
        let mut any = false;
        for t in &mut l.custom {
            any |= !t.key.is_empty();
            t.key.clear();
        }
        any
    });
}

/// The panel on the tab of strip id `id`, as the strip's button does.
pub(crate) fn go_to(app: &App, id: &str) {
    let tab = panel_tab_of(id);
    if tab == "Custom" {
        app.set_custom_panel(id.into());
        show_custom_order(app, id);
    }
    app.set_panel_tab(tab.into());
    app.invoke_tab_changed(tab.into());
}

/// The panel off a tab no longer on the strip (hidden, and drawn for
/// no edit, or a custom tab removed): to the first tab on show.
pub(crate) fn check_tab(app: &App) {
    let (edit, white) = with(Layout::routes);
    app.set_edit_tool(edit.as_str().into());
    app.set_white_tool(white.as_str().into());
    let tab = app.get_panel_tab();
    let gone = if tab == "Custom" {
        let id = app.get_custom_panel().to_string();
        let gone = with(|l| l.custom(&id).is_none() || !l.strip().contains(&id));
        if !gone {
            show_custom_order(app, &id);
        }
        gone
    } else {
        let id = tab_id_of(&tab);
        !id.is_empty() && with(|l| !l.strip().iter().any(|t| t == id))
    };
    if gone {
        let to = with(Layout::fallback);
        go_to(app, &to);
    }
}

/// The panel on `tab` now: a hidden built-in one is on the strip while
/// it is open, and one left is off it again.
pub(crate) fn tab_changed(app: &App, tab: &str) {
    let custom = app.get_custom_panel();
    let id = if tab == "Custom" {
        custom.as_str()
    } else {
        tab_id_of(tab)
    };
    let changed = LAYOUT.with(|l| {
        let mut l = l.borrow_mut();
        let visit = (!id.is_empty() && !l.tab_shown(id)).then(|| id.to_string());
        if l.visiting == visit {
            return false;
        }
        l.visiting = visit;
        true
    });
    if changed {
        crate::sidebars::show_develop_tools(app);
    }
}

/// The hidden tabs to draw for the edit on screen, from the built-in
/// tabs' dots (`DEVELOP_TOOLS`' order) and the sections' resets; true
/// when they changed, and the strip wants making again.
pub(crate) fn set_ghost_tabs(dots: &[bool], resets: &crate::SectionResets) -> bool {
    LAYOUT.with(|l| {
        let mut l = l.borrow_mut();
        let ghosts: Vec<String> = crate::sidebars::DEVELOP_TOOLS
            .iter()
            .enumerate()
            .filter(|(at, t)| {
                let dot = dots.get(*at).copied().unwrap_or(false);
                l.tab_ghost(t.id, dot, &|s| any_changed(resets, &[s.to_string()]))
            })
            .map(|(_, t)| t.id.to_string())
            .collect();
        if l.ghost_tabs == ghosts {
            return false;
        }
        l.ghost_tabs = ghosts;
        true
    })
}

/// A change to the layout, shown and kept.
fn change(app: &App, f: impl FnOnce(&mut Layout) -> bool) -> bool {
    let changed = LAYOUT.with(|l| f(&mut l.borrow_mut()));
    if !changed {
        return false;
    }
    save();
    show_all(app);
    crate::keys::show_bindings(app);
    true
}

/// The layout written to the settings.
fn save() {
    let layout = with(Layout::clone);
    tracing::info!(
        "tabs: {} custom, hidden tabs {:?}, hidden sections {:?}",
        layout.custom.len(),
        layout.hidden_tabs,
        layout.hidden_sections
    );
    crate::settings::Settings::change(|s| {
        s.hidden_sections = layout.hidden_sections.clone();
        s.hidden_tabs = layout.hidden_tabs.clone();
        s.custom_tabs = layout.custom.clone();
        s.tab_order = layout.tab_order.clone();
        // Read into Favorites when it was first made.
        s.favorite_sections.clear();
    });
}

/// Whether custom tab `tab` lists `section`.
pub(crate) fn holds(tab: &str, section: &str) -> bool {
    with(|l| l.holds(tab, section))
}

/// `section` gone from custom tab `tab`: what it held on the panel goes
/// as it would off the tab.
fn left(app: &App, tab: &str, section: &str) {
    crate::panel::viewport::section_left(app, tab, section);
}

/// Whether a section of a built-in view is on show, and whether it is
/// on show only for the edit it holds, by the resets the window gives;
/// and whether a custom tab lists a section, for the headings' menus.
fn answer_sections(app: &App) {
    app.on_tab_holds(|tab, section, _epoch| holds(&tab, &section));
    app.on_section_shown(|view, section, _epoch, resets| {
        let changed = any_changed(&resets, &[section.to_string()]);
        with(|l| l.section_shown(&view, &section) || l.section_ghost(&view, &section, changed))
    });
    app.on_section_ghost(|view, section, _epoch, resets| {
        let changed = any_changed(&resets, &[section.to_string()]);
        with(|l| l.section_ghost(&view, &section, changed))
    });
}

/// The layout the settings keep, put on the window.
pub(crate) fn show(app: &App, settings: &crate::settings::Settings) {
    // Answered from the first frame drawn, before `install`: unset,
    // the callback says false and every section would be hidden.
    answer_sections(app);
    let layout = Layout::from_settings(settings);
    LAYOUT.with(|l| *l.borrow_mut() = layout);
    show_all(app);
    // The custom tabs' keys on Settings, Keys.
    crate::keys::show_bindings(app);
}

/// A drag in a custom tab's stack (`section-moved` with view "custom").
pub(crate) fn moved(app: &App, from: usize, slot: usize) {
    let id = app.get_custom_panel().to_string();
    change(app, |l| l.moved(&id, from, slot));
}

pub(crate) fn install(app: &App) {
    answer_sections(app);
    let weak = app.as_weak();
    app.on_custom_chosen(move |id| {
        if let Some(app) = weak.upgrade() {
            show_custom_order(&app, &id);
        }
    });
    let weak = app.as_weak();
    app.on_tab_shown_changed(move |id, shown| {
        if let Some(app) = weak.upgrade() {
            change(&app, |l| l.set_tab_shown(&id, shown));
        }
    });
    let weak = app.as_weak();
    app.on_tab_section_changed(move |tab, section, on| {
        if let Some(app) = weak.upgrade()
            && change(&app, |l| l.set_section(&tab, &section, on))
            && !on
        {
            left(&app, &tab, &section);
        }
    });
    let weak = app.as_weak();
    app.on_toggle_favorite(move |section| {
        let Some(app) = weak.upgrade() else { return };
        let mut now = None;
        change(&app, |l| {
            now = l.star(&section);
            now.is_some()
        });
        if now == Some(false) {
            left(&app, FAVORITES, &section);
        }
    });
    let weak = app.as_weak();
    app.on_tab_edit(move |id| {
        if let Some(app) = weak.upgrade() {
            EDITING.with(|e| {
                let mut e = e.borrow_mut();
                *e = if *e == id.as_str() {
                    String::new()
                } else {
                    id.to_string()
                };
            });
            show_rows(&app);
        }
    });
    let weak = app.as_weak();
    app.on_tab_new(move || {
        if let Some(app) = weak.upgrade() {
            // Settings, Tabs: the name a new custom tab starts with
            let mut id = String::new();
            change(&app, |l| {
                id = l.add(tr!("My edit"));
                true
            });
            app.set_tab_made(id.as_str().into());
            EDITING.with(|e| *e.borrow_mut() = id);
            show_rows(&app);
        }
    });
    let weak = app.as_weak();
    app.on_tool_menu_asked(move |id| {
        if let Some(app) = weak.upgrade() {
            MENU.with(|m| *m.borrow_mut() = id.to_string());
            show_menu(&app);
        }
    });
    let weak = app.as_weak();
    app.on_tool_reordered(move |from, slot| {
        let (Ok(from), Ok(slot)) = (usize::try_from(from), usize::try_from(slot)) else {
            return;
        };
        if let Some(app) = weak.upgrade() {
            change(&app, |l| l.move_tab(from, slot));
        }
    });
    let weak = app.as_weak();
    app.on_tool_hid(move |id| {
        if let Some(app) = weak.upgrade() {
            change(&app, |l| l.set_tab_shown(&id, false));
        }
    });
    let weak = app.as_weak();
    app.on_tool_hidden_toggled(move || {
        if let Some(app) = weak.upgrade() {
            LAYOUT.with(|l| {
                let mut l = l.borrow_mut();
                l.hidden_open = !l.hidden_open;
            });
            crate::sidebars::show_develop_tools(&app);
        }
    });
    let weak = app.as_weak();
    app.on_tool_nudged(move |id, by| {
        if let Some(app) = weak.upgrade() {
            let absent = absent(&app);
            change(&app, |l| l.nudge(&id, by, absent));
        }
    });
    let weak = app.as_weak();
    app.on_tab_delete(move |id| {
        if let Some(app) = weak.upgrade() {
            change(&app, |l| l.remove(&id));
        }
    });
    let weak = app.as_weak();
    app.on_tab_renamed(move |id, name| {
        let Some(app) = weak.upgrade() else { return };
        if !change(&app, |l| l.rename(&id, &name)) {
            show_rows(&app);
        }
    });
    // Kept as typed, so a redraw of the rows before Enter or the focus
    // leaving does not put the old name back. Saved and on the strip,
    // but the rows not redrawn: the field being typed in stays.
    let weak = app.as_weak();
    app.on_tab_typed(move |id, name| {
        let Some(app) = weak.upgrade() else { return };
        if LAYOUT.with(|l| l.borrow_mut().rename(&id, &name)) {
            save();
            crate::sidebars::show_develop_tools(&app);
            crate::keys::show_bindings(&app);
        }
    });
    let weak = app.as_weak();
    app.on_tab_icon_picked(move |id, icon| {
        let Some(app) = weak.upgrade() else { return };
        if !crate::sidebars::CUSTOM_ICONS
            .iter()
            .any(|(n, _)| *n == icon.as_str())
        {
            return;
        }
        // Favorites keeps its star.
        change(&app, |l| match l.custom_mut(&id) {
            Some(t) if t.id != FAVORITES && t.icon != icon.as_str() => {
                t.icon = icon.to_string();
                true
            }
            _ => false,
        });
    });
    let icons: Vec<SharedString> = crate::sidebars::CUSTOM_ICONS
        .iter()
        .map(|(n, _)| SharedString::from(*n))
        .collect();
    let images: Vec<slint::Image> = crate::sidebars::CUSTOM_ICONS
        .iter()
        .map(|(_, svg)| slint::Image::load_from_svg_data(svg).unwrap_or_default())
        .collect();
    app.set_tab_icon_names(ModelRc::new(VecModel::from(icons)));
    app.set_tab_icons(ModelRc::new(VecModel::from(images)));
}

#[cfg(test)]
mod tests;
