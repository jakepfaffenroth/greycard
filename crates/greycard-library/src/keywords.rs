//! Keyword trees and the lists kept of them: the tree a set of keyword
//! paths makes, the text files a keyword library is kept in and carried
//! to another editor by, and what the window remembers of its keywords
//! between sessions.
//!
//! A keyword library is a text file in [`DIR`], beside the index: one
//! keyword a line, a tab for each level it is under the one above, as
//! Lightroom, Capture One, and darktable write theirs. The file's name
//! is the library's. It says nothing about any frame: a keyword on a
//! frame is that frame's own text, so a library changed or deleted
//! leaves every frame as it was.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use greycard_edit::{Placement, meta};
use greycard_edit_io::on_disk::{
    FrameShape, Fresh, Lift, Trouble, file_name, migrate_from_file, read_sidecar_fresh,
};
use greycard_edit_io::xmp;
use serde::{Deserialize, Serialize};

use crate::collections::write_atomic;

/// The folder the keyword libraries are kept in, beside the index.
pub const DIR: &str = "keywords";

/// A library's file's extension.
pub const EXTENSION: &str = "txt";

/// What the window remembers between sessions, in [`DIR`].
pub const STATE_FILE: &str = "state.json";

/// How many recent keywords are kept: the section's grid of three by
/// three.
pub const RECENT: usize = 9;

/// The most a keyword list's file is read for. A list of every place
/// name there is comes to a few megabytes.
const MOST: u64 = 32 * 1024 * 1024;

/// The most a list's lines may come to with every parent's name
/// counted again in each, as a [`Tree`] holds them. A short file can
/// ask for far more than its own length: one long line, and many under
/// it. A list of half a million places comes to a third of this.
const MOST_HELD: usize = 256 * 1024 * 1024;

/// The most levels a list may have.
const DEEPEST: usize = 64;

/// A keyword's place in a tree: its parts, each in the case two
/// keywords are compared in, so the map's order is the tree's, every
/// parent just before what is under it.
pub type At = Vec<String>;

/// Where the keyword `path` goes in a tree; empty for no keyword.
pub fn at(path: &str) -> At {
    meta::parts(path).iter().map(|p| p.to_lowercase()).collect()
}

/// A tree of keywords: each one and every parent of it, each with its
/// last part's spelling as first met.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tree {
    nodes: BTreeMap<At, String>,
}

impl Tree {
    /// The tree the keywords `paths` make.
    pub fn of<S: AsRef<str>>(paths: impl IntoIterator<Item = S>) -> Tree {
        let mut tree = Tree::default();
        for path in paths {
            tree.add(path.as_ref());
        }
        tree
    }

    /// Put a keyword in, and each parent it needs; false when it was
    /// there already or is no keyword.
    pub fn add(&mut self, path: &str) -> bool {
        self.add_parts(&meta::parts(path))
    }

    fn add_parts(&mut self, parts: &[String]) -> bool {
        let mut key = At::with_capacity(parts.len());
        let mut new = false;
        for part in parts {
            key.push(part.to_lowercase());
            new = !self.nodes.contains_key(&key);
            if new {
                self.nodes.insert(key.clone(), part.clone());
            }
        }
        new
    }

    /// Take a keyword out, and everything under it; false when it was
    /// not there.
    pub fn remove(&mut self, path: &str) -> bool {
        let key = at(path);
        if key.is_empty() {
            return false;
        }
        let before = self.nodes.len();
        self.nodes.retain(|k, _| !k.starts_with(&key));
        self.nodes.len() != before
    }

    /// Move `from` and everything under it to `to`, joining what is
    /// there already; false when `from` is not in the tree.
    pub fn rename(&mut self, from: &str, to: &str) -> bool {
        let key = at(from);
        if key.is_empty() || !self.nodes.contains_key(&key) {
            return false;
        }
        let moved: Vec<String> = self
            .nodes
            .keys()
            .filter(|k| k.starts_with(&key))
            .filter_map(|k| moved(&self.path(k), from, to))
            .collect();
        self.remove(from);
        for path in moved {
            self.add(&path);
        }
        // A parent already there in another case takes the spelling
        // asked for: a rename that only changes the case is one.
        let parts = meta::parts(to);
        if let (Some(last), Some(name)) = (parts.last(), self.nodes.get_mut(&at(to))) {
            name.clone_from(last);
        }
        true
    }

    pub fn contains(&self, path: &str) -> bool {
        self.nodes.contains_key(&at(path))
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Every keyword's place and its last part, each parent just before
    /// what is under it.
    pub fn nodes(&self) -> impl Iterator<Item = (&At, &str)> {
        self.nodes.iter().map(|(k, name)| (k, name.as_str()))
    }

    /// The keyword at `key`, spelled as the tree has each part.
    pub fn path(&self, key: &[String]) -> String {
        meta::join_parts((1..=key.len()).filter_map(|n| self.nodes.get(&key[..n])))
    }

    /// Every keyword, each parent just before what is under it.
    pub fn paths(&self) -> impl Iterator<Item = String> + '_ {
        self.nodes.keys().map(|k| self.path(k))
    }

    /// The tree as a list's text: a line a keyword, a tab a level.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for (key, name) in &self.nodes {
            out.extend(std::iter::repeat_n('\t', key.len() - 1));
            // A line is a keyword and a tab a level, so neither can be
            // in a name.
            out.extend(name.chars().map(|c| if c.is_control() { ' ' } else { c }));
            out.push('\n');
        }
        out
    }

    /// A list's text read: our own, whose every line is a keyword as it
    /// stands.
    pub fn read(text: &str) -> std::io::Result<Tree> {
        Tree::read_lines(text, false)
    }

    /// Another editor's list read. Lightroom puts a keyword it leaves
    /// out of exports in `[ ]`, which is taken without them, and a
    /// keyword's synonyms under it in `{ }`, which are passed over.
    pub fn read_export(text: &str) -> std::io::Result<Tree> {
        Tree::read_lines(text, true)
    }

    fn read_lines(text: &str, marks: bool) -> std::io::Result<Tree> {
        let mut tree = Tree::default();
        let mut held = 0;
        let mut above: Vec<String> = Vec::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let level = line.chars().take_while(|&c| c == '\t').count();
            let mut name = line.trim();
            if marks {
                if name.starts_with('{') && name.ends_with('}') {
                    continue;
                }
                if let Some(inner) = name.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                    name = inner.trim();
                }
            }
            if name.is_empty() {
                continue;
            }
            // A line further in than one level under the last is under
            // the last.
            above.truncate(level);
            above.push(name.to_string());
            if above.len() > DEEPEST {
                return Err(invalid("too many levels for a keyword list"));
            }
            held += above
                .iter()
                .map(|part| part.len() + size_of::<String>())
                .sum::<usize>();
            if held > MOST_HELD {
                return Err(invalid("too much for a keyword list"));
            }
            tree.add_parts(&above);
        }
        Ok(tree)
    }
}

/// The keyword `word` with its `from` changed to `to`: `from` itself,
/// or anything under it; none for any other keyword.
pub fn moved(word: &str, from: &str, to: &str) -> Option<String> {
    let (parts, from) = (meta::parts(word), at(from));
    let under = !from.is_empty()
        && parts.len() >= from.len()
        && parts.iter().zip(&from).all(|(p, f)| p.to_lowercase() == *f);
    under.then(|| {
        let mut out = meta::parts(to);
        out.extend_from_slice(&parts[from.len()..]);
        meta::join_parts(out)
    })
}

/// A frame's keywords with `from` and everything under it changed to
/// `to`, a keyword it then has twice kept once; none when that changes
/// nothing.
pub fn renamed(words: &[String], from: &str, to: &str) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut seen = std::collections::HashSet::new();
    let mut any = false;
    for word in words {
        let next = moved(word, from, to);
        any |= next.as_ref().is_some_and(|n| n != word);
        let next = next.unwrap_or_else(|| word.clone());
        if seen.insert(meta::fold(&next)) {
            out.push(next);
        }
    }
    any.then_some(out)
}

/// What a rename of a keyword did to a frame no window holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnDisk {
    Renamed,
    /// The frame has no such keyword now.
    Untouched,
    /// The frame is not there: its disk is away, or it was moved.
    Missing,
    /// Its sidecar could not be read or written, and keeps the old
    /// keyword; the log has why.
    Failed,
}

/// `from`, and everything under it, changed to `to` on the frame at
/// `source`, for a frame no window holds: its sidecar read as an open
/// reads it and saved checked, the `.xmp` beside it with it when `xmp`
/// asks, as [`crate::export_record::record_on_disk`] writes one.
pub fn rename_on_disk(
    source: &Path,
    from: &str,
    to: &str,
    placement: Placement,
    xmp: bool,
    shape: FrameShape,
) -> OnDisk {
    if !source.is_file() {
        return OnDisk::Missing;
    }
    let failed = |why: &dyn std::fmt::Display| {
        log::warn!("{}: keyword not renamed: {why}", file_name(source));
        OnDisk::Failed
    };
    let (mut sidecar, trouble) = read_sidecar_fresh(source, &Fresh::default(), shape, Lift::Read);
    if let Some(Trouble::Unreadable(e)) = trouble {
        return failed(&e);
    }
    if let Err(e) = sidecar.writable() {
        return failed(&e);
    }
    let Some(words) = renamed(&sidecar.meta.keywords, from, to) else {
        return OnDisk::Untouched;
    };
    migrate_from_file(&mut sidecar, source, shape);
    sidecar.meta.set_keywords(words);
    if xmp {
        let turn = greycard_core::decode::stance_path_unmapped(source)
            .ok()
            .map(|s| xmp::Turn::new(s.orientation, sidecar.xmp_turn()));
        let taken = || crate::export_record::camera_time_of(source);
        match xmp::save_dated(source, &sidecar.meta, turn, taken, sidecar.xmp.as_ref()) {
            Ok(Some(mark)) => sidecar.xmp = Some(mark),
            Ok(None) => {}
            Err(e) => log::warn!("{}: xmp not written: {e}", file_name(source)),
        }
    }
    match sidecar.save_checked(source, placement, &greycard_edit::sync::Stamp::now()) {
        // Another writer's save, met since the read, can have been taken
        // in place of this one.
        Ok(_) if renamed(&sidecar.meta.keywords, from, to).is_some() => {
            failed(&"saved by another writer meanwhile")
        }
        Ok(_) => OnDisk::Renamed,
        Err(e) => failed(&e),
    }
}

/// Why a name will not do as a keyword library's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadName {
    Empty,
    /// It holds something a file's name cannot on one system or
    /// another.
    Characters,
    TooLong,
}

/// Whether `name` will do as a library's, which its file is named for,
/// on every system the file may be carried to.
pub fn check_name(name: &str) -> Result<(), BadName> {
    let name = name.trim();
    if name.is_empty() {
        return Err(BadName::Empty);
    }
    if name.len() > 120 {
        return Err(BadName::TooLong);
    }
    let stem = name.split('.').next().unwrap_or_default().to_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    if device
        || name.starts_with('.')
        || name.ends_with('.')
        || name.contains(|c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c))
    {
        return Err(BadName::Characters);
    }
    Ok(())
}

fn invalid(what: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, what)
}

/// The file of library `name` in `dir`.
fn file(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    check_name(name).map_err(|_| invalid("not a keyword library's name"))?;
    Ok(dir.join(format!("{}.{EXTENSION}", name.trim())))
}

/// The folder for an index at `library`: beside it.
pub fn dir_beside(library: &Path) -> PathBuf {
    library
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .join(DIR)
}

/// The keyword libraries in `dir` by name; none when there is no
/// folder yet.
pub fn list(dir: &Path) -> std::io::Result<Vec<String>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut out: Vec<String> = entries
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == EXTENSION) && p.is_file())
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .filter(|n| check_name(n).is_ok())
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    Ok(out)
}

/// A keyword list's text, from a file of ours or another editor's.
fn text_of(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MOST + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST {
        return Err(invalid("too long for a keyword list"));
    }
    String::from_utf8(bytes).map_err(|_| invalid("not UTF-8 text"))
}

/// Library `name` read from `dir`.
pub fn load(dir: &Path, name: &str) -> std::io::Result<Tree> {
    Tree::read(&text_of(&file(dir, name)?)?)
}

/// Library `name` written to `dir`, over the one there.
pub fn save(dir: &Path, name: &str, tree: &Tree) -> std::io::Result<()> {
    // What [`load`] would refuse is not written over what it reads.
    if tree.nodes.keys().any(|at| at.len() > DEEPEST) {
        return Err(invalid("too many levels for a keyword list"));
    }
    write_atomic(&file(dir, name)?, &tree.text())
}

/// Library `name`'s file deleted.
pub fn delete(dir: &Path, name: &str) -> std::io::Result<()> {
    std::fs::remove_file(file(dir, name)?)
}

/// Another editor's keyword list, or one exported here.
pub fn import(path: &Path) -> std::io::Result<Tree> {
    Tree::read_export(&text_of(path)?)
}

/// `tree` as a keyword list at `path`, for another editor.
pub fn export(path: &Path, tree: &Tree) -> std::io::Result<()> {
    write_atomic(path, &tree.text())
}

/// What the window remembers of its keywords between sessions.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Remembered {
    /// The keywords last put on a frame, the latest first.
    pub recent: Vec<String>,
    /// The parents open in the tree.
    pub open: Vec<String>,
    /// The library shown; none for every keyword.
    pub library: Option<String>,
}

impl Remembered {
    /// What `dir` holds; nothing when it holds none, or none that reads.
    pub fn load(dir: &Path) -> Remembered {
        let path = dir.join(STATE_FILE);
        let text = match text_of(&path) {
            Ok(text) => text,
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    log::warn!("{}: {e}", path.display());
                }
                return Remembered::default();
            }
        };
        let mut read: Remembered = serde_json::from_str(&text).unwrap_or_else(|e| {
            log::warn!("{}: {e}", path.display());
            Remembered::default()
        });
        read.recent.truncate(RECENT);
        read
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        write_atomic(&dir.join(STATE_FILE), &serde_json::to_string_pretty(self)?)
    }

    /// Keywords just put on a frame, first in the list, in the order
    /// given; whether the list changed.
    pub fn used(&mut self, words: &[String]) -> bool {
        let before = self.recent.clone();
        for word in words.iter().rev() {
            let word = meta::keyword(word);
            if word.is_empty() {
                continue;
            }
            self.recent.retain(|w| meta::fold(w) != meta::fold(&word));
            self.recent.insert(0, word);
        }
        self.recent.truncate(RECENT);
        self.recent != before
    }

    /// The lists following a keyword renamed.
    pub fn renamed(&mut self, from: &str, to: &str) {
        for list in [&mut self.recent, &mut self.open] {
            if let Some(next) = renamed(list, from, to) {
                *list = next;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::tests::scratch;

    fn paths(tree: &Tree) -> Vec<String> {
        tree.paths().collect()
    }

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|w| (*w).to_string()).collect()
    }

    #[test]
    fn a_tree_has_every_parent_once_before_what_is_under_it() {
        let tree = Tree::of(["Places/Scotland/Skye", "Birds", "places/Norway", r"AC\/DC"]);
        assert_eq!(
            paths(&tree),
            [
                r"AC\/DC",
                "Birds",
                "Places",
                "Places/Norway",
                "Places/Scotland",
                "Places/Scotland/Skye"
            ]
        );
    }

    #[test]
    fn a_name_that_begins_as_another_is_not_under_it() {
        let mut tree = Tree::of(["Sea/Boat", "Seal", "Sea bird"]);
        assert!(tree.remove("sea"));
        assert_eq!(paths(&tree), ["Sea bird", "Seal"]);
        assert!(!tree.remove("sea"));
    }

    #[test]
    fn a_list_written_reads_back() {
        let tree = Tree::of([
            "Places/Scotland/Skye",
            "Places/Norway",
            r"AC\/DC/Live",
            "[draft]",
            "{x}",
        ]);
        assert_eq!(Tree::read(&tree.text()).unwrap(), tree);
        assert!(
            tree.text()
                .contains("Places\n\tNorway\n\tScotland\n\t\tSkye\n")
        );
    }

    #[test]
    fn a_lightroom_list_is_read_without_its_marks_and_synonyms() {
        let text = "\u{feff}[PLACES]\r\n\tScotland\r\n\t\t{Alba}\r\n\t\tSkye\r\n\r\nBirds\r\n";
        let tree = Tree::read_export(text).unwrap();
        assert_eq!(
            paths(&tree),
            ["Birds", "PLACES", "PLACES/Scotland", "PLACES/Scotland/Skye"]
        );
    }

    #[test]
    fn a_line_too_far_in_goes_under_the_last_one() {
        let tree = Tree::read("A\n\t\t\tB\n\tC\n").unwrap();
        assert_eq!(paths(&tree), ["A", "A/B", "A/C"]);
    }

    /// A short file whose tree would not be: one long name with many
    /// under it, or level under level. Neither is read, and a library
    /// that would not read back is not written.
    #[test]
    fn a_list_that_would_grow_out_of_hand_is_refused() {
        let long = format!("{}\n{}", "a".repeat(1024 * 1024), "\tb\n".repeat(300));
        assert!(Tree::read(&long).is_err());
        assert!(Tree::read_export(&long).is_err());
        let levels =
            |n: usize| -> String { (0..n).map(|i| format!("{}a\n", "\t".repeat(i))).collect() };
        assert_eq!(Tree::read(&levels(DEEPEST)).unwrap().len(), DEEPEST);
        assert!(Tree::read(&levels(DEEPEST + 1)).is_err());

        let scratch = scratch("keywords-too-deep");
        let tree = Tree::of(["a"]);
        save(&scratch, "x", &tree).unwrap();
        let deep = Tree::of([vec!["a"; DEEPEST + 1].join("/")]);
        assert!(save(&scratch, "x", &deep).is_err());
        assert_eq!(load(&scratch, "x").unwrap(), tree);
    }

    #[test]
    fn a_rename_takes_what_is_under_it_and_nothing_beside_it() {
        let held = words(&["Edinbrugh/Castle", "Edinbrugh", "Edinbrugh Zoo"]);
        assert_eq!(
            renamed(&held, "edinbrugh", "Scotland/Edinburgh").unwrap(),
            [
                "Scotland/Edinburgh/Castle",
                "Scotland/Edinburgh",
                "Edinbrugh Zoo"
            ]
        );
        assert_eq!(renamed(&held, "Glencoe", "X"), None);
        // Onto one the frame has already, it is had once.
        let held = words(&["Sky", "Skye"]);
        assert_eq!(renamed(&held, "Sky", "Skye").unwrap(), ["Skye"]);
        // Of the case alone.
        assert_eq!(
            renamed(&words(&["skye"]), "skye", "Skye").unwrap(),
            ["Skye"]
        );
        assert_eq!(renamed(&words(&["Skye"]), "skye", "Skye"), None);
    }

    #[test]
    fn a_tree_is_renamed_as_frames_are() {
        let mut tree = Tree::of(["Alba/Skye", "Scotland/Glencoe"]);
        assert!(tree.rename("Alba", "Scotland"));
        assert_eq!(
            paths(&tree),
            ["Scotland", "Scotland/Glencoe", "Scotland/Skye"]
        );
        assert!(tree.rename("scotland", "SCOTLAND"));
        assert_eq!(paths(&tree)[1], "SCOTLAND/Glencoe");
        assert!(!tree.rename("Wales", "Cymru"));
    }

    #[test]
    fn libraries_are_text_files_by_name() {
        let scratch = scratch("keywords-libraries");
        let dir = scratch.join(DIR);
        assert!(list(&dir).unwrap().is_empty());
        let tree = Tree::of(["Birds/Gannet"]);
        save(&dir, "weddings", &Tree::default()).unwrap();
        save(&dir, "Birds of Scotland", &tree).unwrap();
        Remembered::default().save(&dir).unwrap();
        assert_eq!(list(&dir).unwrap(), ["Birds of Scotland", "weddings"]);
        assert_eq!(load(&dir, "Birds of Scotland").unwrap(), tree);
        delete(&dir, "weddings").unwrap();
        assert_eq!(list(&dir).unwrap(), ["Birds of Scotland"]);
    }

    #[test]
    fn a_name_no_file_can_have_is_refused() {
        for bad in [
            "", " ", "../x", "a/b", ".hidden", "nul", "com1", "a:b", "x.",
        ] {
            assert!(check_name(bad).is_err(), "{bad:?}");
            assert!(save(Path::new("/nowhere"), bad, &Tree::default()).is_err());
        }
        assert_eq!(check_name("Birds of Scotland, 2026"), Ok(()));
        assert_eq!(check_name("comet"), Ok(()));
    }

    #[test]
    fn a_file_that_is_no_text_is_refused() {
        let scratch = scratch("keywords-no-text");
        let path = scratch.join("x.txt");
        std::fs::write(&path, [0xff, 0xd8, 0xff]).unwrap();
        assert!(import(&path).is_err());
    }

    #[test]
    fn the_last_nine_used_are_kept_once_each_the_latest_first() {
        let mut kept = Remembered::default();
        for n in 0..12 {
            assert!(kept.used(&[format!("k{n}")]));
        }
        assert_eq!(kept.recent.len(), RECENT);
        assert_eq!(kept.recent[0], "k11");
        assert!(kept.used(&words(&["K5", " new "])));
        assert_eq!(kept.recent[..3], ["K5", "new", "k11"]);
        assert_eq!(kept.recent.len(), RECENT);
        assert!(!kept.used(&words(&["K5"])));

        let dir = scratch("keywords-remembered");
        kept.save(&dir).unwrap();
        assert_eq!(Remembered::load(&dir), kept);
        std::fs::write(dir.join(STATE_FILE), "{").unwrap();
        assert_eq!(Remembered::load(&dir), Remembered::default());
    }

    #[test]
    fn a_frame_no_window_holds_is_renamed_in_its_sidecar_and_xmp() {
        let dir = scratch("keywords-on-disk");
        let frame = dir.join("IMG_0001.CR3");
        std::fs::write(&frame, "no raw").unwrap();
        let mut sidecar = greycard_edit::Sidecar::default();
        sidecar
            .meta
            .set_keywords(words(&["Alba/Skye", "alba", "Sea"]));
        sidecar.save(&frame).unwrap();
        let rename = |from: &str, to: &str| {
            rename_on_disk(&frame, from, to, Placement::Beside, true, |_, _| None)
        };
        assert_eq!(rename("Alba", "Places/Scotland"), OnDisk::Renamed);
        let read = greycard_edit::Sidecar::load_as_file(&frame)
            .unwrap()
            .unwrap();
        assert_eq!(
            read.meta.keywords,
            ["Places/Scotland/Skye", "Places/Scotland", "Sea"]
        );
        let xmp = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| Some(e.ok()?.path()))
            .find(|p| p.extension().is_some_and(|e| e == "xmp"))
            .expect("an xmp");
        let xmp = std::fs::read_to_string(xmp).unwrap();
        assert!(xmp.contains("Places|Scotland|Skye"), "{xmp}");
        assert!(!xmp.contains("Alba"), "{xmp}");
        assert_eq!(rename("Alba", "Wales"), OnDisk::Untouched);
        std::fs::remove_file(&frame).unwrap();
        assert_eq!(rename("Sea", "Ocean"), OnDisk::Missing);
    }
}
