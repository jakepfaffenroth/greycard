//! The KEYWORD LIBRARY section: every keyword the library's frames
//! have as a tree, or a list the user keeps by name
//! (`greycard_library::keywords`), each row with whether the frames
//! chosen have it and how many frames do. And the KEYWORDS section's
//! grid of the keywords used last, remembered with it.
//!
//! A keyword goes on and comes off by the KEYWORDS field's own path
//! (`panel::words`). The tree is drawn from the paths the frames hold,
//! so nothing is kept of it but which parents are open.
//!
//! The counts are the index's for the files not in hand, and the
//! sidecars' for those that are, so a keyword just put on is counted
//! before the index hears of it.
//!
//! A rename reaches every frame of the library: those in hand as any
//! change to their tags is written, and the rest from disk on a thread
//! of its own. It is no step of culling's undo, which could put back
//! only the frames in hand; it asks first instead.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use greycard_edit::meta;
use greycard_library::KeywordFiles;
use greycard_library::keywords::{self, At, BadName, OnDisk, Remembered, Tree};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::chooser;
use crate::filter::{self, Facet};
use crate::panel::browser::chosen_frames;
use crate::panel::words;
use crate::worker::Worker;
use crate::{App, KeywordRow, KeywordTree, RecentKeyword, SectionAdd, Shared, State, tr};

/// The section's part of the window's state.
#[derive(Default)]
pub(crate) struct Keywords {
    /// Where the lists and what is remembered are kept; none for a
    /// session that keeps nothing.
    dir: Option<PathBuf>,
    kept: Remembered,
    /// [`Remembered::open`] as places in the tree.
    open: HashSet<At>,
    /// The keyword libraries there are, by name.
    names: Vec<String>,
    /// The one shown; none for every keyword.
    library: Option<(String, Tree)>,
    /// What is typed in the Find a keyword field.
    find: String,
    /// The index's keywords, for the files not in hand, and the rows
    /// in hand when it was read: a file since let go of has the keywords
    /// it was given here, which this read has not.
    index: Option<(u64, KeywordFiles)>,
    counted: Counted,
    /// A read of the index is due ([`index_moved`]).
    due: bool,
    asked: Option<Asked>,
    renaming: Option<Renaming>,
}

/// Every keyword there is, and how many files have each or anything
/// under it.
#[derive(Default)]
struct Counted {
    /// What it was counted from.
    of: u64,
    tree: Tree,
    counts: HashMap<At, usize>,
}

/// What the section's sheet asks.
enum Asked {
    New,
    /// The list read, waiting on its name.
    Import(Tree),
    Delete(String),
    /// A keyword for the library shown, under this one or, empty, at
    /// the top.
    Keyword(String),
    /// A new name for this one.
    Name(String),
    /// Whether to change it on the frames that have it.
    Rename {
        from: String,
        to: String,
    },
}

/// A rename whose frames on disk are out with a thread.
struct Renaming {
    from: String,
    to: String,
    done: Done,
    sent: usize,
    reached: Reached,
    stop: Arc<AtomicBool>,
}

type Reached = Arc<Mutex<Vec<(i64, PathBuf, OnDisk)>>>;

/// How many frames a rename changed, and how many it did not.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Done {
    changed: usize,
    offline: usize,
    failed: usize,
}

/// Which of the section's ways to count the frames in hand.
fn stamp(of: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    hasher.finish()
}

/// What the library at `library` keeps, read at the start.
pub(crate) fn load(st: &mut State, library: &Path) {
    let dir = keywords::dir_beside(library);
    let k = st.views.keywords.get_mut();
    k.kept = Remembered::load(&dir);
    k.open = k.kept.open.iter().map(|p| keywords::at(p)).collect();
    k.dir = Some(dir);
    k.list();
    if let Some(name) = k.kept.library.clone() {
        k.choose(Some(&name));
    }
}

impl Keywords {
    /// The libraries there are, read again.
    fn list(&mut self) {
        let Some(dir) = &self.dir else {
            return;
        };
        match keywords::list(dir) {
            Ok(names) => self.names = names,
            Err(e) => tracing::warn!("keyword libraries: {}: {e}", dir.display()),
        }
    }

    /// The library shown, or every keyword; false when it will not read.
    fn choose(&mut self, name: Option<&str>) -> bool {
        let read = match (name, &self.dir) {
            (Some(name), Some(dir)) => match keywords::load(dir, name) {
                Ok(tree) => Some((name.to_string(), tree)),
                Err(e) => {
                    tracing::warn!("keyword library {name}: {e}");
                    return false;
                }
            },
            _ => None,
        };
        self.library = read;
        true
    }

    /// What is remembered, written.
    fn keep(&self) {
        if let Some(dir) = &self.dir
            && let Err(e) = self.kept.save(dir)
        {
            tracing::warn!("keywords: {}: {e}", dir.display());
        }
    }

    /// Library `name` changed by `change` as its file is now, which
    /// another window or an editor may have written since; false when
    /// it could not be read or written.
    fn edit(&mut self, name: &str, change: impl FnOnce(&mut Tree)) -> bool {
        let Some(dir) = &self.dir else {
            return false;
        };
        let changed = keywords::load(dir, name).and_then(|mut tree| {
            change(&mut tree);
            keywords::save(dir, name, &tree)?;
            Ok(tree)
        });
        match changed {
            Ok(tree) => {
                if let Some((open, shown)) = &mut self.library
                    && open == name
                {
                    *shown = tree;
                }
                true
            }
            Err(e) => {
                tracing::warn!("keyword library {name}: {e}");
                false
            }
        }
    }

    /// The tree the section shows.
    fn tree(&self) -> &Tree {
        self.library
            .as_ref()
            .map_or(&self.counted.tree, |(_, tree)| tree)
    }

    /// How many frames have the keyword or anything under it.
    fn count(&self, path: &str) -> usize {
        let counts = &self.counted.counts;
        counts.get(&keywords::at(path)).copied().unwrap_or(0)
    }

    /// Everything counted again, if what it is counted from has moved.
    fn recount(&mut self, st: &State) {
        let ids = &st.views.index_ids;
        let in_hand = stamp(ids);
        if self.index.as_ref().is_none_or(|(of, _)| *of != in_hand) {
            let read = st.views.index_reader.as_ref().map(|lib| {
                lib.keyword_files().unwrap_or_else(|e| {
                    tracing::warn!("library index: no keywords to show: {e}");
                    KeywordFiles::default()
                })
            });
            self.index = Some((in_hand, read.unwrap_or_default()));
            self.counted.of = 0;
        }
        let mut hasher = DefaultHasher::new();
        in_hand.hash(&mut hasher);
        for sidecar in &st.sidecars {
            sidecar.meta.keywords.hash(&mut hasher);
        }
        // 0 is nothing counted yet.
        let of = hasher.finish().max(1);
        if self.counted.of == of {
            return;
        }
        let index = self.index.as_ref().map(|(_, files)| files);
        let held: HashSet<i64> = ids.iter().flatten().copied().collect();
        let mut tally = Tally::default();
        if let Some(index) = index {
            let words: Vec<Vec<usize>> = index.words.iter().map(|w| tally.places(w)).collect();
            for (id, file) in &index.files {
                if !held.contains(id) {
                    tally.file(file.iter().filter_map(|&w| words.get(w as usize)));
                }
            }
        }
        let mut known: HashMap<&str, Vec<usize>> = HashMap::new();
        for word in st.sidecars.iter().flat_map(|s| &s.meta.keywords) {
            if !known.contains_key(word.as_str()) {
                known.insert(word, tally.places(word));
            }
        }
        for sidecar in &st.sidecars {
            let words = &sidecar.meta.keywords;
            tally.file(words.iter().filter_map(|w| known.get(w.as_str())));
        }
        self.counted = tally.counted(of);
    }
}

/// Files counted by keyword and parent.
#[derive(Default)]
struct Tally {
    tree: Tree,
    places: HashMap<At, usize>,
    counts: Vec<usize>,
    /// The last file each was counted for, from 1.
    last: Vec<usize>,
    files: usize,
}

impl Tally {
    /// Where `word` and each parent of it is counted, now in the tree.
    fn places(&mut self, word: &str) -> Vec<usize> {
        self.tree.add(word);
        let at = keywords::at(word);
        (1..=at.len())
            .map(|n| {
                let next = self.counts.len();
                let place = *self.places.entry(at[..n].to_vec()).or_insert(next);
                if place == next {
                    self.counts.push(0);
                    self.last.push(0);
                }
                place
            })
            .collect()
    }

    /// One file, with the places of each of its keywords.
    fn file<'a>(&mut self, words: impl Iterator<Item = &'a Vec<usize>>) {
        self.files += 1;
        for &place in words.flatten() {
            if self.last[place] != self.files {
                self.last[place] = self.files;
                self.counts[place] += 1;
            }
        }
    }

    fn counted(self, of: u64) -> Counted {
        let counts = &self.counts;
        Counted {
            of,
            tree: self.tree,
            counts: self
                .places
                .into_iter()
                .map(|(at, place)| (at, counts[place]))
                .filter(|(_, n)| *n > 0)
                .collect(),
        }
    }
}

/// A keyword or a parent of one, and how many frames have it or
/// anything under it.
pub(crate) struct Place {
    pub(crate) at: At,
    pub(crate) name: String,
    pub(crate) count: usize,
}

/// The keywords of the frames the rest of the filter leaves, in the
/// tree's order, for the filter's Keyword column; one picked there that
/// none of those frames has is among them at 0, since a click on it is
/// how it is undone.
pub(crate) fn left(st: &State) -> Vec<Place> {
    let typed = st.views.filter.typed();
    let behind = crate::stacks::behind(st);
    let mut tally = Tally::default();
    let mut known: HashMap<&str, Vec<usize>> = HashMap::new();
    let frames = || crate::library::left_in_hand(st, &typed, Facet::Keyword, behind.as_deref());
    for word in frames().flat_map(|(_, meta)| &meta.keywords) {
        if !known.contains_key(word.as_str()) {
            known.insert(word, tally.places(word));
        }
    }
    for (_, meta) in frames() {
        tally.file(meta.keywords.iter().filter_map(|w| known.get(w.as_str())));
    }
    let filter = &st.views.filter;
    let picks = (filter.chosen(Facet::Keyword).iter()).chain(filter.held_out(Facet::Keyword));
    for pick in picks {
        if !tally.tree.contains(pick) {
            tally.tree.add(&spelled(st, pick));
        }
    }
    let Counted { tree, counts, .. } = tally.counted(0);
    tree.nodes()
        .map(|(at, name)| Place {
            at: at.clone(),
            name: name.to_string(),
            count: counts.get(at).copied().unwrap_or(0),
        })
        .collect()
}

/// The keyword a pick's folded `value` stands for, as some frame in
/// hand spells it.
fn spelled(st: &State, value: &str) -> String {
    let at = keywords::at(value);
    (st.sidecars.iter().flat_map(|s| &s.meta.keywords))
        .find(|k| keywords::at(k).starts_with(&at))
        .map_or_else(
            || value.to_string(),
            |k| meta::join_parts(&meta::parts(k)[..at.len()]),
        )
}

/// A row of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    at: At,
    name: String,
    children: bool,
    expanded: bool,
}

/// The tree's rows: with nothing typed, what the open parents show;
/// with something, every keyword whose name has it, and the parents
/// that lead to it.
fn rows(tree: &Tree, open: &HashSet<At>, find: &str) -> Vec<Row> {
    let find = find.trim().to_lowercase();
    let mut found: HashSet<&[String]> = HashSet::new();
    if !find.is_empty() {
        for (at, _) in tree.nodes() {
            if at.last().is_some_and(|name| name.contains(&find)) {
                found.extend((1..=at.len()).map(|n| &at[..n]));
            }
        }
    }
    let mut out: Vec<Row> = Vec::new();
    let mut shut: Option<&At> = None;
    let mut nodes = tree
        .nodes()
        .filter(|(at, _)| find.is_empty() || found.contains(at.as_slice()))
        .peekable();
    while let Some((at, name)) = nodes.next() {
        if shut.is_some_and(|above| at.starts_with(above)) {
            continue;
        }
        shut = None;
        let children = nodes.peek().is_some_and(|(next, _)| next.starts_with(at));
        let expanded = children && (!find.is_empty() || open.contains(at));
        if children && !expanded {
            shut = Some(at);
        }
        out.push(Row {
            at: at.clone(),
            name: name.to_string(),
            children,
            expanded,
        });
    }
    out
}

/// Put `rows` on `model` in place, so a row that did not move is not
/// made again; a new model when there are more or fewer.
fn put<T: Clone + PartialEq + 'static>(model: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    if model.row_count() != rows.len() || model.as_any().downcast_ref::<VecModel<T>>().is_none() {
        return Some(ModelRc::new(VecModel::from(rows)));
    }
    for (i, row) in rows.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
    None
}

/// Both sections' lists put on the window as the frames chosen and the
/// library stand. The tree only while its section is open: folded, the
/// index is not read for it.
pub(crate) fn show(st: &State, app: &App) {
    let mut k = st.views.keywords.borrow_mut();
    let view = app.global::<KeywordTree>();
    let files = st.files_of(&chosen_frames(st));
    let mut held: HashMap<String, usize> = HashMap::new();
    for word in files
        .iter()
        .filter_map(|&f| st.sidecars.get(f))
        .flat_map(|s| &s.meta.keywords)
    {
        *held.entry(meta::fold(word)).or_default() += 1;
    }
    // Off, on some of the frames, or on them all.
    let state = |path: &str| match held.get(&meta::fold(path)) {
        None => 0,
        Some(&n) if n < files.len() => 1,
        Some(_) => 2,
    };
    let recent = k
        .kept
        .recent
        .iter()
        .map(|word| RecentKeyword {
            name: meta::parts(word).pop().unwrap_or_default().into(),
            path: meta::shown(word).into(),
            word: word.into(),
            state: state(word),
        })
        .collect();
    if let Some(model) = put(view.get_recent(), recent) {
        view.set_recent(model);
    }
    let names = k.names.iter().map(SharedString::from).collect();
    if let Some(model) = put(view.get_libraries(), names) {
        view.set_libraries(model);
    }
    let library = k
        .library
        .as_ref()
        .map_or("", |(name, _)| name.as_str())
        .to_string();
    if view.get_library() != library {
        view.set_library(library.into());
    }
    if let Some(model) = put(view.get_commands(), commands(&k)) {
        view.set_commands(model);
    }
    if app.get_collapsed_keyword_library() {
        return;
    }
    k.recount(st);
    let k = &*k;
    let tree = k.tree();
    let list = rows(tree, &k.open, &k.find)
        .into_iter()
        .map(|row| {
            let path = tree.path(&row.at);
            KeywordRow {
                state: state(&path),
                shown: meta::shown(&path).into(),
                path: path.into(),
                name: row.name.into(),
                depth: row.at.len() as i32 - 1,
                count: k.counted.counts.get(&row.at).map_or(0, |&n| n as i32),
                children: row.children,
                expanded: row.expanded,
            }
        })
        .collect();
    if let Some(model) = put(view.get_rows(), list) {
        view.set_rows(model);
    }
    let none = if !tree.is_empty() {
        // KEYWORD LIBRARY section: the Find a keyword field found none
        tr!("No keyword has this in its name.")
    } else if k.library.is_some() {
        tr!("This library has no keywords.")
    } else {
        tr!("No frame has a keyword.")
    };
    if view.get_none_text() != none {
        view.set_none_text(none.into());
    }
}

/// The commands under the libraries in the section's menu.
fn commands(k: &Keywords) -> Vec<SectionAdd> {
    let (kept, named) = (k.dir.is_some(), k.library.is_some());
    let command = |text: String, key: &str, enabled| SectionAdd {
        text: text.into(),
        key: key.into(),
        enabled,
    };
    let mut out = vec![
        // The keyword libraries' menu
        command(tr!("New library..."), "new", kept),
        command(tr!("Import library..."), "import", kept),
        command(tr!("Export library..."), "export", true),
    ];
    if named {
        out.push(command(tr!("New keyword..."), "keyword", true));
        out.push(command(tr!("Delete library..."), "delete", true));
    }
    out
}

/// The index's rows may have moved: they are read again in a moment,
/// once for however many words of the indexer's come together.
pub(crate) fn index_moved(state: &Rc<Shared>, app: &App) {
    if std::mem::replace(&mut state.borrow().views.keywords.borrow_mut().due, true) {
        return;
    }
    let (state, weak) = (state.clone(), app.as_weak());
    let read = move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        let st = state.borrow();
        {
            let mut k = st.views.keywords.borrow_mut();
            k.due = false;
            k.index = None;
        }
        show(&st, &app);
    };
    if cfg!(test) {
        read();
    } else {
        slint::Timer::single_shot(std::time::Duration::from_millis(500), read);
    }
}

/// `words` just put on the frames chosen, first among the recent ones.
/// The list is taken from disk as it is now, so what another window
/// used is kept.
pub(crate) fn used(st: &State, words: &[String]) {
    let mut k = st.views.keywords.borrow_mut();
    if let Some(dir) = &k.dir {
        k.kept.recent = Remembered::load(dir).recent;
    }
    if k.kept.used(words) {
        k.keep();
    }
}

/// The library shown's keywords, for the KEYWORDS field to offer too.
pub(crate) fn offered(st: &State) -> Vec<String> {
    let k = st.views.keywords.borrow();
    let library = k.library.as_ref();
    library.map_or_else(Vec::new, |(_, tree)| tree.paths().collect())
}

/// A keyword's own name: its last part.
fn name_of(path: &str) -> String {
    meta::parts(path).pop().unwrap_or_default()
}

/// The keyword `path` is under, or nothing.
fn above(path: &str) -> String {
    let mut parts = meta::parts(path);
    parts.pop();
    meta::join_parts(parts)
}

/// `path` under `above`, or at the top when that is empty.
fn under(above: &str, path: &str) -> String {
    let mut parts = meta::parts(above);
    parts.extend(meta::parts(path));
    meta::join_parts(parts)
}

/// The sheet put up with its question.
fn ask(st: &State, app: &App, asked: Asked) {
    let mut k = st.views.keywords.borrow_mut();
    let library = k.library.as_ref().map_or("", |(name, _)| name.as_str());
    let mut asks_name = true;
    let mut name = String::new();
    let mut note = String::new();
    let (title, verb) = match &asked {
        // A sheet's title: a new, empty keyword library
        Asked::New => (tr!("New keyword library"), tr!("Create")),
        Asked::Import(tree) => {
            name = app.global::<KeywordTree>().get_sheet_name().into();
            note = tr!("{n} keyword goes into it" | "{n} keywords go into it" % tree.len());
            (tr!("Import a keyword library"), tr!("Import"))
        }
        Asked::Delete(library) => {
            asks_name = false;
            note = tr!("Its file is deleted. The frames keep their keywords.");
            (tr!("Delete {}?", library), tr!("Delete"))
        }
        Asked::Keyword(above) => {
            note = if above.is_empty() {
                tr!("A slash puts it under another, as in Places/Scotland/Skye")
            } else {
                // A sheet's note: {above} is a keyword
                tr!("It goes under {above}", above = meta::shown(above))
            };
            // A sheet's title: a keyword added to the library {library}
            let title = tr!("New keyword in {library}", library = library);
            (title, tr!("Add"))
        }
        Asked::Name(from) => {
            name = meta::literal(&name_of(from));
            note = tr!("Everything under it comes along.");
            (
                tr!("Rename the keyword {}", name_of(from)),
                // On the button; a question with the number of frames follows
                tr!("Rename"),
            )
        }
        Asked::Rename { from, to } => {
            asks_name = false;
            let n = k.count(from);
            note = tr!(
                "The keyword changes in each frame's sidecar, and in its XMP where greycard \
                 writes one."
            );
            let known = k.counted.tree.contains(to) || k.tree().contains(to);
            if keywords::at(from) != keywords::at(to) && known {
                note.push(' ');
                note.push_str(&tr!(
                    "{to} is a keyword already, and the two become one.",
                    to = meta::shown(to)
                ));
            }
            let offline = reach(st, &k, from).offline;
            if offline > 0 {
                note.push(' ');
                note.push_str(&tr!(
                    "{n} of the frames is offline and keeps the old keyword."
                        | "{n} of the frames are offline and keep the old keyword." % offline
                ));
            }
            if keywords::at(&above(from)) == keywords::at(&above(to)) {
                let title = tr!(
                    "Rename {from} to {to} on {n} frame?"
                        | "Rename {from} to {to} on {n} frames?" % n,
                    from = name_of(from),
                    to = name_of(to)
                );
                (title, tr!("Rename"))
            } else {
                let title = tr!(
                    "Move {from} to {to} on {n} frame?" | "Move {from} to {to} on {n} frames?" % n,
                    from = meta::shown(from),
                    to = meta::shown(to)
                );
                // On the button: a keyword goes under another
                (title, tr!("Move"))
            }
        }
    };
    let view = app.global::<KeywordTree>();
    view.set_sheet_title(title.into());
    view.set_sheet_note(note.into());
    view.set_sheet_verb(verb.into());
    view.set_sheet_asks_name(asks_name);
    let error = wrong_name(&k, &asked, &name);
    view.set_sheet_error(error.into());
    view.set_sheet_name(name.into());
    k.asked = Some(asked);
    view.set_sheet_open(true);
}

/// Why `typed` will not do for what is asked; empty when it will, and
/// for nothing typed, which grays the button by itself.
fn wrong_name(k: &Keywords, asked: &Asked, typed: &str) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        return String::new();
    }
    match asked {
        Asked::New | Asked::Import(_) => {
            let same = |n: &String| n.to_lowercase() == typed.to_lowercase();
            match keywords::check_name(typed) {
                Err(BadName::Characters) => tr!(
                    "The library is a file of this name, and a file's name cannot have these: \
                     / \\ : * ? \" < > |"
                ),
                Err(BadName::TooLong) => tr!("The name is too long for a file."),
                Err(BadName::Empty) => String::new(),
                Ok(()) if k.names.iter().any(same) => {
                    tr!("Name is already in use by a keyword library.")
                }
                Ok(()) => String::new(),
            }
        }
        Asked::Keyword(above) if k.tree().contains(&under(above, typed)) => {
            // The library has the keyword typed
            tr!("The library has this keyword already.")
        }
        _ => String::new(),
    }
}

/// The sheet answered.
fn sheet_done(state: &Rc<Shared>, app: &App, worker: &Rc<Worker>) {
    let view = app.global::<KeywordTree>();
    if !view.get_sheet_open() {
        return;
    }
    let typed = view.get_sheet_name().trim().to_string();
    let Some(asked) = state.borrow().views.keywords.borrow_mut().asked.take() else {
        view.set_sheet_open(false);
        return;
    };
    let names = !matches!(asked, Asked::Delete(_) | Asked::Rename { .. });
    {
        let st = state.borrow();
        let mut k = st.views.keywords.borrow_mut();
        let blank = names && meta::keyword(&typed).is_empty();
        if blank || !wrong_name(&k, &asked, &typed).is_empty() {
            k.asked = Some(asked);
            return;
        }
    }
    view.set_sheet_open(false);
    match asked {
        Asked::New => made(&state.borrow(), app, &typed, &Tree::default()),
        Asked::Import(tree) => made(&state.borrow(), app, &typed, &tree),
        Asked::Delete(name) => {
            let st = state.borrow();
            {
                let mut k = st.views.keywords.borrow_mut();
                let gone = k.dir.as_ref().map(|dir| keywords::delete(dir, &name));
                if let Some(Err(e)) = gone {
                    tracing::warn!("keyword library {name}: {e}");
                    app.set_status(tr!("{name} was not deleted; see the log", name).into());
                    return;
                }
                k.list();
                k.library = None;
                k.kept.library = None;
                k.keep();
            }
            app.set_status(tr!("deleted the keyword library {name}", name).into());
            show(&st, app);
        }
        Asked::Keyword(above) => {
            let st = state.borrow();
            let path = under(&above, &typed);
            open_to(&st, &path);
            change(&st, app, None, |tree| {
                tree.add(&path);
            });
        }
        Asked::Name(from) => {
            let to = under(&above(&from), &typed);
            want_rename(state, app, worker, from, to);
        }
        Asked::Rename { from, to } => rename(state, app, worker, &from, &to),
    }
}

/// A library of this name written and shown.
fn made(st: &State, app: &App, name: &str, tree: &Tree) {
    {
        let mut k = st.views.keywords.borrow_mut();
        let Some(dir) = k.dir.clone() else {
            return;
        };
        if let Err(e) = keywords::save(&dir, name, tree) {
            tracing::warn!("keyword library {name}: {e}");
            app.set_status(unsaved(name).into());
            return;
        }
        k.list();
    }
    pick(st, app, Some(name));
}

fn unsaved(name: &str) -> String {
    tr!("{name} was not saved; see the log", name = name)
}

/// The library shown, or library `name`, changed and written.
fn change(st: &State, app: &App, name: Option<&str>, change: impl FnOnce(&mut Tree)) {
    let failed = {
        let mut k = st.views.keywords.borrow_mut();
        let open = k.library.as_ref().map(|(name, _)| name.clone());
        let Some(name) = name.map(str::to_string).or(open) else {
            return;
        };
        (!k.edit(&name, change)).then_some(name)
    };
    if let Some(name) = failed {
        app.set_status(unsaved(&name).into());
    }
    show(st, app);
}

/// Every parent of `path` opened.
fn open_to(st: &State, path: &str) {
    let mut k = st.views.keywords.borrow_mut();
    let mut above = above(path);
    while !above.is_empty() {
        if k.open.insert(keywords::at(&above)) {
            k.kept.open.push(above.clone());
        }
        above = self::above(&above);
    }
    k.keep();
}

/// A library picked from the menu, or every keyword.
fn pick(st: &State, app: &App, name: Option<&str>) {
    {
        let mut k = st.views.keywords.borrow_mut();
        if !k.choose(name) {
            let name = name.unwrap_or_default();
            // A keyword library whose file is gone or is no text
            app.set_status(tr!("{name} could not be read; see the log", name).into());
            k.list();
        }
        k.kept.library = k.library.as_ref().map(|(name, _)| name.clone());
        k.keep();
    }
    show(st, app);
}

/// The tree as it is shown, for a file: a library, or every keyword.
fn export(st: &State, app: &App) {
    let (name, tree) = {
        let mut k = st.views.keywords.borrow_mut();
        k.recount(st);
        let name = k.library.as_ref().map(|(name, _)| name.clone());
        // The name a file of every keyword is offered
        (name.unwrap_or_else(|| tr!("Keywords")), k.tree().clone())
    };
    let weak = app.as_weak();
    chooser::choose_save(
        // The file chooser's title
        tr!("Export the keyword library"),
        start_folder(),
        format!("{name}.{}", keywords::EXTENSION),
        text_files(),
        move |picked| {
            let said = match picked {
                Ok(None) => return,
                Ok(Some(path)) => match keywords::export(&path, &tree) {
                    Ok(()) => tr!("exported {n} keyword" | "exported {n} keywords" % tree.len()),
                    Err(e) => {
                        tracing::warn!("keyword library: {}: {e}", path.display());
                        unsaved(&path.file_name().unwrap_or_default().to_string_lossy())
                    }
                },
                Err(e) => {
                    tracing::warn!("file chooser: {e:#}");
                    chooser::chooser_failed(&e)
                }
            };
            let _ = weak.upgrade_in_event_loop(move |app| app.set_status(said.into()));
        },
    );
}

fn start_folder() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// The file chooser's filter for a keyword list.
fn text_files() -> (String, Vec<String>) {
    // The file chooser's filter name for keyword lists
    (tr!("Text files"), vec!["*.txt".into(), "*.TXT".into()])
}

/// Import library...: a list read, then its name asked.
fn import(app: &App) {
    let weak = app.as_weak();
    chooser::choose_open(
        // The file chooser's title
        tr!("Import a keyword library"),
        start_folder(),
        text_files(),
        move |picked| {
            let read = match picked {
                Ok(None) => return,
                Ok(Some(path)) => Ok((keywords::import(&path), path)),
                Err(e) => Err(e),
            };
            let _ = weak.upgrade_in_event_loop(move |app| {
                let Some(state) = crate::STATE.with(|s| s.borrow().clone()) else {
                    return;
                };
                imported(&state.borrow(), &app, read);
            });
        },
    );
}

fn imported(st: &State, app: &App, read: anyhow::Result<(std::io::Result<Tree>, PathBuf)>) {
    let (tree, path) = match read {
        Ok(read) => read,
        Err(e) => {
            tracing::warn!("file chooser: {e:#}");
            app.set_status(chooser::chooser_failed(&e).into());
            return;
        }
    };
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    match tree {
        Ok(tree) if tree.is_empty() => {
            app.set_status(tr!("{file} was not imported: it has no keywords", file).into());
        }
        Ok(tree) => {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            app.global::<KeywordTree>()
                .set_sheet_name(name.as_ref().into());
            ask(st, app, Asked::Import(tree));
        }
        Err(e) => {
            tracing::warn!("keyword library: {}: {e}", path.display());
            let said = tr!(
                "{file} was not imported: it could not be read as a text file; save it as UTF-8 \
                 text and try again",
                file
            );
            app.set_status(said.into());
        }
    }
}

/// A command of the section's menu.
fn command(st: &State, app: &App, key: &str) {
    match key {
        "new" => ask(st, app, Asked::New),
        "import" => import(app),
        "export" => export(st, app),
        "keyword" => ask(st, app, Asked::Keyword(String::new())),
        "delete" => {
            let k = st.views.keywords.borrow();
            let open = k.library.as_ref().map(|(name, _)| name.clone());
            drop(k);
            if let Some(name) = open {
                ask(st, app, Asked::Delete(name));
            }
        }
        _ => {}
    }
}

/// The grid filtered to `path` and everything under it: the one pick of
/// the filter's Keyword column, in place of the text, with the rest of
/// the filter as it was.
fn show_frames(state: &Rc<Shared>, app: &App, path: &str) {
    {
        let mut st = state.borrow_mut();
        let filter = &mut st.views.filter;
        filter::clear_part(filter, "facet", filter::facet_slot(Facet::Keyword));
        filter.toggle_facet(Facet::Keyword, &meta::fold(path));
    }
    crate::panel::cull::set_filter_text(state, app, String::new(), true);
}

/// A rename carried into every filter that asks for the keyword: the
/// one on the bar, the saved ones, and the smart collections'. Whether
/// the bar's was one.
fn filters_renamed(st: &mut State, app: &App, from: &str, to: &str) -> bool {
    let on_bar = st.views.filter.rename_keyword(from, to);
    if on_bar {
        app.global::<crate::FilterState>()
            .set_text(st.views.filter.text.as_str().into());
    }
    let saved = st.views.filter_saved.rename_keyword(from, to);
    let smart = st.views.collections.rename_keyword(from, to);
    if saved + smart > 0 {
        tracing::info!("keywords: {saved} saved filters and {smart} smart collections follow");
    }
    if on_bar || saved + smart > 0 {
        crate::panel::filter_presets::show(st, app);
        crate::panel::collections::show(st, app);
    }
    on_bar
}

/// The frames of the library a rename reaches.
#[derive(Default)]
struct Reach {
    /// Those in hand, by their place in the list.
    in_hand: Vec<usize>,
    /// The rest, by their row.
    on_disk: Vec<(i64, PathBuf)>,
    /// Those whose disk is away.
    offline: usize,
}

fn reach(st: &State, k: &Keywords, from: &str) -> Reach {
    let has = |word: &String| keywords::moved(word, from, from).is_some();
    let mut out = Reach::default();
    for (f, sidecar) in st.sidecars.iter().enumerate() {
        if !sidecar.meta.keywords.iter().any(has) {
            continue;
        }
        if crate::rows::file_is_offline(st, f) && !crate::rows::file_is_loaded(st, f) {
            out.offline += 1;
        } else {
            out.in_hand.push(f);
        }
    }
    let (Some(lib), Some((_, index))) = (&st.views.index_reader, &k.index) else {
        return out;
    };
    let words: Vec<String> = index.words.iter().filter(|w| has(w)).cloned().collect();
    let held: HashSet<i64> = st.views.index_ids.iter().flatten().copied().collect();
    match lib.files_with_keywords(&words) {
        Ok(files) => {
            for (id, path) in files {
                if held.contains(&id) || st.file_by_path(&path).is_some() {
                    continue;
                }
                if crate::rows::offline_root_of(st, &path).is_some() {
                    out.offline += 1;
                } else {
                    out.on_disk.push((id, path));
                }
            }
        }
        Err(e) => tracing::warn!("library index: a keyword's frames: {e}"),
    }
    out
}

/// A rename asked for, by its new name or by a drag: asked about when
/// frames have the keyword, done when it is on a list alone.
fn want_rename(state: &Rc<Shared>, app: &App, worker: &Rc<Worker>, from: String, to: String) {
    if from == to || to.is_empty() {
        return;
    }
    let frames = {
        let st = state.borrow();
        let mut k = st.views.keywords.borrow_mut();
        k.recount(&st);
        k.count(&from)
    };
    if frames == 0 {
        rename(state, app, worker, &from, &to);
    } else {
        ask(&state.borrow(), app, Asked::Rename { from, to });
    }
}

/// A keyword dropped on another, or at the top.
fn moved_onto(state: &Rc<Shared>, app: &App, worker: &Rc<Worker>, from: &str, onto: &str) {
    // Onto itself, or something under it: nowhere to go.
    if keywords::at(onto).starts_with(&keywords::at(from))
        || keywords::at(onto) == keywords::at(&above(from))
    {
        return;
    }
    let to = under(onto, &meta::literal(&name_of(from)));
    want_rename(state, app, worker, from.to_string(), to);
}

/// The rename, once it is wanted: the frames in hand first, their
/// sidecars read where they stand in from their rows, and then the
/// rest.
fn rename(state: &Rc<Shared>, app: &App, worker: &Rc<Worker>, from: &str, to: &str) {
    let keys = {
        let mut st = state.borrow_mut();
        let refused = if st.views.keywords.get_mut().renaming.is_some() {
            Some(tr!("another keyword is still being renamed"))
        } else if !st.window.write_sidecars {
            Some(tr!("sidecars are off"))
        } else {
            None
        };
        if let Some(why) = refused {
            let from = meta::shown(from);
            app.set_status(tr!("{from} was not renamed: {why}", from, why).into());
            return;
        }
        // The thread reads sidecars from disk: saves still out land
        // first.
        crate::panel::saves::finish(&mut st, None);
        let k = st.views.keywords.borrow();
        let frames = reach(&st, &k, from).in_hand;
        frames
            .into_iter()
            .filter_map(|f| st.key_of(st.file_cell(f)?))
            .collect::<Vec<_>>()
    };
    let (from, to) = (from.to_string(), to.to_string());
    if keys.is_empty() {
        carry_out(state, app, &[], &from, &to);
        return;
    }
    crate::rows::request(
        state,
        app,
        worker,
        keys,
        crate::rows::Scope::File,
        crate::rows::Request::Keyword,
        Box::new(move |state, app, _, at| {
            let frames: Vec<usize> = at.into_iter().flatten().collect();
            carry_out(state, app, &frames, &from, &to);
        }),
    );
}

fn carry_out(state: &Rc<Shared>, app: &App, frames: &[usize], from: &str, to: &str) {
    let (next, refilter) = {
        let mut st = state.borrow_mut();
        // Before the frames, so none of them leaves the grid between.
        let refilter = filters_renamed(&mut st, app, from, to);
        let reach = reach(&st, &st.views.keywords.borrow(), from);
        let wanted = reach.in_hand.len();
        let (changed, next) = crate::panel::browser::rename_keyword(&mut st, app, frames, from, to);
        let done = Done {
            changed,
            offline: reach.offline,
            failed: wanted.saturating_sub(changed),
        };
        words::renamed(&st, from, to);
        {
            let mut k = st.views.keywords.borrow_mut();
            k.kept.renamed(from, to);
            k.open = k.kept.open.iter().map(|p| keywords::at(p)).collect();
            k.keep();
            for name in k.names.clone() {
                let holds = k
                    .dir
                    .as_ref()
                    .and_then(|dir| keywords::load(dir, &name).ok())
                    .is_some_and(|tree| tree.contains(from));
                if holds {
                    k.edit(&name, |tree| {
                        tree.rename(from, to);
                    });
                }
            }
        }
        open_to(&st, to);
        if reach.on_disk.is_empty() {
            app.set_status(said(from, to, done).into());
        } else {
            let (from_shown, to_shown) = (meta::shown(from), meta::shown(to));
            app.set_status(
                tr!(
                    "renaming {from} to {to}...",
                    from = from_shown,
                    to = to_shown
                )
                .into(),
            );
            send(&mut st, app, reach.on_disk, from, to, done);
        }
        show(&st, app);
        (next, refilter)
    };
    if let Some(row) = next {
        app.invoke_select(row as i32);
    }
    // A keyword joined with another brings that one's frames in.
    if refilter {
        crate::panel::cull::refilter(state, app, true);
    }
}

/// The frames on disk handed to a thread, watched as a look's rename
/// is: one that goes quiet on a share is landed with what it had.
fn send(st: &mut State, app: &App, files: Vec<(i64, PathBuf)>, from: &str, to: &str, done: Done) {
    let reached: Reached = Arc::default();
    let stop = Arc::new(AtomicBool::new(false));
    st.views.keywords.get_mut().renaming = Some(Renaming {
        from: from.to_string(),
        to: to.to_string(),
        done,
        sent: files.len(),
        reached: reached.clone(),
        stop: stop.clone(),
    });
    let (from, to) = (from.to_string(), to.to_string());
    let (placement, xmp) = (st.window.placement, st.window.xmp_sidecars);
    let job = move |beat: &dyn Fn()| {
        for (id, path) in files {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let shape = greycard_edit_io::on_disk::frame_shape;
            let did = keywords::rename_on_disk(&path, &from, &to, placement, xmp, shape);
            if let Ok(mut reached) = reached.lock() {
                reached.push((id, path, did));
            }
            beat();
        }
    };
    if cfg!(test) {
        job(&|| {});
        land(st, app);
        return;
    }
    let weak = app.as_weak();
    let spawned = crate::archive::supervise(
        "rename keyword",
        crate::sync::WRITE_WAIT,
        move |beat| job(&|| beat()),
        move |_| {
            let _ = weak.upgrade_in_event_loop(|app| {
                if let Some(state) = crate::STATE.with(|s| s.borrow().clone()) {
                    land(&mut state.borrow_mut(), &app);
                }
            });
        },
    );
    if let Err(e) = spawned {
        tracing::warn!("rename keyword: the thread did not start: {e}");
        land(st, app);
    }
}

/// The thread's frames landed: their rows written again, the counts
/// put right before the index is, and what was done said. A frame
/// brought in hand meanwhile, with the old keyword still, is changed
/// there too.
fn land(st: &mut State, app: &App) {
    let Some(r) = st.views.keywords.get_mut().renaming.take() else {
        return;
    };
    r.stop.store(true, Ordering::Relaxed);
    let reached = r
        .reached
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default();
    let mut done = r.done;
    done.failed += r.sent - reached.len();
    let mut ids = HashSet::new();
    let mut in_hand = Vec::new();
    for (id, path, did) in reached {
        match did {
            OnDisk::Renamed => {
                done.changed += 1;
                ids.insert(id);
                in_hand.extend(st.file_by_path(&path).and_then(|f| st.file_cell(f)));
                if let Some(indexer) = &st.views.index {
                    indexer.file(path);
                }
            }
            OnDisk::Untouched => {}
            OnDisk::Missing => done.offline += 1,
            OnDisk::Failed => done.failed += 1,
        }
    }
    if let Some((_, index)) = &mut st.views.keywords.get_mut().index {
        renamed_in(index, &ids, &r.from, &r.to);
    }
    st.views.keywords.get_mut().counted.of = 0;
    if !in_hand.is_empty() {
        crate::panel::browser::rename_keyword(st, app, &in_hand, &r.from, &r.to);
    }
    let said = said(&r.from, &r.to, done);
    // The counts alone: a keyword can be someone's name.
    tracing::info!(
        "keywords: a rename changed {} frames, {} offline, {} failed",
        done.changed,
        done.offline,
        done.failed
    );
    app.set_status(said.into());
    show(st, app);
}

/// The index's keywords in hand as its rows will be for `files`.
fn renamed_in(index: &mut KeywordFiles, files: &HashSet<i64>, from: &str, to: &str) {
    let mut to_place: HashMap<u32, u32> = HashMap::new();
    for place in 0..index.words.len() {
        if let Some(word) = keywords::moved(&index.words[place], from, to) {
            to_place.insert(place as u32, index.words.len() as u32);
            index.words.push(word);
        }
    }
    for (id, held) in &mut index.files {
        if files.contains(id) {
            for place in held {
                *place = to_place.get(place).copied().unwrap_or(*place);
            }
        }
    }
}

/// What a rename did, for the status line.
fn said(from: &str, to: &str, done: Done) -> String {
    let (from, to) = (meta::shown(from), meta::shown(to));
    let mut out = if done == Done::default() {
        tr!("renamed {from} to {to}", from, to)
    } else {
        tr!(
            "renamed {from} to {to} on {n} frame"
                | "renamed {from} to {to} on {n} frames" % done.changed,
            from = from,
            to = to
        )
    };
    if done.offline > 0 {
        // After what a keyword's rename did
        out.push_str(&tr!("; {n} is offline and keeps the old keyword"
            | "; {n} are offline and keep the old keyword" % done.offline));
    }
    if done.failed > 0 {
        out.push_str(&tr!(
            "; {n} could not be written and keeps the old keyword; see the log"
                | "; {n} could not be written and keep the old keyword; see the log" % done.failed
        ));
    }
    out
}

pub(crate) fn install(app: &App, state: &Rc<Shared>, worker: &Rc<Worker>) {
    let view = app.global::<KeywordTree>();
    /// A callback with the window and its state, as every one here
    /// starts.
    macro_rules! on {
        ($on:ident, |$state:ident, $app:ident, $worker:ident $(, $arg:ident)*| $body:expr) => {{
            let ($state, $worker, weak) = (state.clone(), worker.clone(), app.as_weak());
            view.$on(move |$($arg),*| {
                let Some($app) = weak.upgrade() else {
                    return;
                };
                let _ = &$worker;
                $body
            });
        }};
    }
    on!(on_wanted, |state, app, worker| show(&state.borrow(), &app));
    on!(on_recent_pressed, |state, app, worker, word, held| {
        if held == 2 {
            words::take_off(&state, &app, &worker, &word);
        } else {
            // Its place in the grid is kept, under the pointer.
            words::put_on(&state, &app, &worker, vec![word.into()]);
        }
    });
    on!(on_toggled, |state, app, worker, path, held| {
        if held == 2 {
            words::take_off(&state, &app, &worker, &path);
        } else {
            words::add_words(&state, &app, &worker, vec![path.into()]);
        }
    });
    on!(on_folded, |state, app, worker, path| {
        let st = state.borrow();
        {
            let mut k = st.views.keywords.borrow_mut();
            let at = keywords::at(&path);
            if k.open.remove(&at) {
                k.kept.open.retain(|p| keywords::at(p) != at);
            } else {
                k.open.insert(at);
                k.kept.open.push(path.into());
            }
            k.keep();
        }
        show(&st, &app);
    });
    on!(on_find_edited, |state, app, worker, typed| {
        let st = state.borrow();
        st.views.keywords.borrow_mut().find = typed.into();
        show(&st, &app);
    });
    on!(on_show_frames, |state, app, worker, path| {
        show_frames(&state, &app, &path);
    });
    on!(on_rename, |state, app, worker, path| {
        ask(&state.borrow(), &app, Asked::Name(path.into()));
    });
    on!(on_moved, |state, app, worker, from, onto| {
        moved_onto(&state, &app, &worker, &from, &onto);
    });
    on!(on_library_picked, |state, app, worker, at| {
        let st = state.borrow();
        let name = usize::try_from(at)
            .ok()
            .and_then(|at| st.views.keywords.borrow().names.get(at).cloned());
        pick(&st, &app, name.as_deref());
    });
    on!(on_command, |state, app, worker, key| {
        command(&state.borrow(), &app, &key);
    });
    on!(on_new_keyword, |state, app, worker, above| {
        ask(&state.borrow(), &app, Asked::Keyword(above.into()));
    });
    on!(on_library_remove, |state, app, worker, path| {
        change(&state.borrow(), &app, None, |tree| {
            tree.remove(&path);
        });
    });
    on!(on_library_add, |state, app, worker, path, library| {
        let st = state.borrow();
        let at = keywords::at(&path);
        let added: Vec<String> = {
            let k = st.views.keywords.borrow();
            let tree = k.tree();
            tree.nodes()
                .filter(|(node, _)| node.starts_with(&at))
                .map(|(node, _)| tree.path(node))
                .collect()
        };
        change(&st, &app, Some(&library), |tree| {
            for path in &added {
                tree.add(path);
            }
        });
        let path = meta::shown(&path);
        app.set_status(tr!("added {path} to {library}", path, library).into());
    });
    on!(on_sheet_edited, |state, app, worker, typed| {
        let st = state.borrow();
        let k = st.views.keywords.borrow();
        let error = k
            .asked
            .as_ref()
            .map_or_else(String::new, |asked| wrong_name(&k, asked, &typed));
        app.global::<KeywordTree>().set_sheet_error(error.into());
    });
    on!(on_sheet_done, |state, app, worker| {
        sheet_done(&state, &app, &worker);
    });
}

#[cfg(test)]
mod tests;
