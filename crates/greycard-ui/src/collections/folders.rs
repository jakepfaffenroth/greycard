//! The folders of the collections pane, as the store holds them: built
//! from the collections' sets and the empty ones kept in `sets.txt`
//! (`greycard_library::collection_sets`), made, renamed and deleted,
//! and a collection moved into one. A folder is grouping only: none of
//! this touches a frame, and none of it deletes a collection.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use greycard_library::collection_sets::{
    clean, folders_of, kept_for, leaf, lifted, parent, renamed, within, write_kept,
};

use super::Store;

/// A row of the pane's tree, in the order it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A folder by its path, at `depth` (0 the top level): whether it
    /// is open, and whether it holds anything to open.
    Folder {
        path: String,
        depth: usize,
        open: bool,
        filled: bool,
    },
    /// A collection filled by hand, by its place in `Store::list`.
    Collection { at: usize, depth: usize },
    /// A smart collection, by its place in `Store::smart`.
    Smart { at: usize, depth: usize },
}

impl Store {
    /// Each collection's and smart collection's set, cleaned, the
    /// hand-filled ones first, in the store's order.
    fn sets(&self) -> Vec<String> {
        self.list
            .iter()
            .map(|c| clean(&c.set))
            .chain(self.smart.iter().map(|s| clean(&s.set)))
            .collect()
    }

    /// Every folder of the pane: those a set names, and those kept
    /// empty, each with the folders it is in.
    pub fn folders(&self) -> BTreeSet<String> {
        let sets = self.sets();
        let mut all = folders_of(sets.iter().map(String::as_str));
        all.extend(folders_of(self.kept.iter().map(String::as_str)));
        all
    }

    /// Whether the folder `path` holds anything: a collection, a smart
    /// one, or a folder, at any depth.
    pub fn holds_any(&self, path: &str) -> bool {
        self.held_in(path) > 0
            || self
                .folders()
                .iter()
                .any(|f| f.len() > path.len() && within(f, path))
    }

    /// How many collections and smart collections the folder `path`
    /// holds, at any depth.
    pub fn held_in(&self, path: &str) -> usize {
        self.sets().iter().filter(|s| within(s, path)).count()
    }

    /// The empty ones among `all` kept, so every folder of it lasts;
    /// the file written when what it names changed, said in the log
    /// when it will not be.
    fn keep_folders(&mut self, all: &BTreeSet<String>) {
        let sets = self.sets();
        let kept = kept_for(all, sets.iter().map(String::as_str));
        if kept == self.kept {
            return;
        }
        self.kept = kept;
        if let Some(dir) = self.dir.as_deref()
            && let Err(e) = write_kept(dir, &self.kept)
        {
            tracing::warn!("collections: the empty folders not kept: {e}");
        }
    }

    /// The folders there were before a change (`before`, from
    /// [`Store::folders`]) kept, so a collection renamed or deleted out
    /// of the last folder that held it leaves the folder empty, not
    /// gone.
    pub fn keep_after(&mut self, before: BTreeSet<String>) {
        let mut all = before;
        all.extend(self.folders());
        self.keep_folders(&all);
    }

    /// Each one's set put through `change`: those it gives a new set
    /// take it and are written. How many moved.
    fn reset(&mut self, change: impl Fn(&str) -> Option<String>) -> usize {
        let mut moved = Vec::new();
        for c in &mut self.list {
            if let Some(to) = change(&clean(&c.set)).filter(|to| *to != c.set) {
                c.set = to;
                moved.push(c.id.clone());
            }
        }
        for s in &mut self.smart {
            if let Some(to) = change(&clean(&s.set)).filter(|to| *to != s.set) {
                s.set = to;
                moved.push(s.id.clone());
            }
        }
        self.sort();
        for id in &moved {
            self.save(id);
        }
        moved.len()
    }

    /// A folder made at `typed`, a slash path from the top level: its
    /// path, none for a blank one or one that is there already.
    pub fn new_folder(&mut self, typed: &str) -> Option<String> {
        let path = clean(typed);
        let mut all = self.folders();
        if path.is_empty() || all.contains(&path) {
            return None;
        }
        all.extend(folders_of([path.as_str()]));
        self.keep_folders(&all);
        Some(path)
    }

    /// The folder `from` renamed to the path `typed`, from the top
    /// level: it and every folder under it, and the set of everything
    /// they hold, rewritten. A path that is there already takes it in.
    /// How many collections moved; none when nothing was renamed (a
    /// folder not there, a blank path, the same one, or one inside
    /// itself).
    pub fn rename_folder(&mut self, from: &str, typed: &str) -> Option<usize> {
        let to = clean(typed);
        let before = self.folders();
        if from.is_empty() || to.is_empty() || within(&to, from) || !before.contains(from) {
            return None;
        }
        let moved = self.reset(|set| renamed(set, from, &to));
        let mut all: BTreeSet<String> = before
            .into_iter()
            .map(|f| renamed(&f, from, &to).unwrap_or(f))
            .collect();
        all.extend(folders_of([to.as_str()]));
        self.keep_folders(&all);
        Some(moved)
    }

    /// The folder `path` deleted: what it held moved up a level, its
    /// folders with their contents and its collections into the folder
    /// it was in. No collection is deleted. How many moved; none for a
    /// folder not there.
    pub fn delete_folder(&mut self, path: &str) -> Option<usize> {
        let before = self.folders();
        if path.is_empty() || !before.contains(path) {
            return None;
        }
        let moved = self.reset(|set| lifted(set, path));
        let all: BTreeSet<String> = before
            .into_iter()
            .filter(|f| f != path)
            .map(|f| lifted(&f, path).unwrap_or(f))
            .collect();
        self.keep_folders(&all);
        Some(moved)
    }

    /// Collection or smart collection `id` put in the folder `folder`,
    /// `""` the top level, its name as it was; the folder it left kept,
    /// empty or not. True when it moved.
    pub fn move_to(&mut self, id: &str, folder: &str) -> bool {
        let folder = clean(folder);
        let mut all = self.folders();
        let set = if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            &mut c.set
        } else if let Some(s) = self.smart.iter_mut().find(|s| s.id == id) {
            &mut s.set
        } else {
            return false;
        };
        if clean(set) == folder {
            return false;
        }
        *set = folder.clone();
        self.sort();
        self.save(id);
        all.extend(folders_of([folder.as_str()]));
        self.keep_folders(&all);
        true
    }

    /// The pane's rows: at each level its folders by name, then its
    /// collections, then its smart ones, in the store's order; a folder
    /// open (`open`, by path) with its own rows under it.
    pub fn tree(&self, open: &BTreeSet<String>) -> Vec<Node> {
        let folders = self.folders();
        let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for f in &folders {
            children.entry(parent(f)).or_default().push(f);
        }
        for list in children.values_mut() {
            list.sort_by_key(|f| (leaf(f).to_lowercase(), leaf(f).to_string()));
        }
        let mut hand: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, c) in self.list.iter().enumerate() {
            hand.entry(clean(&c.set)).or_default().push(i);
        }
        let mut smart: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, s) in self.smart.iter().enumerate() {
            smart.entry(clean(&s.set)).or_default().push(i);
        }
        let walk = Walk {
            children: &children,
            hand: &hand,
            smart: &smart,
            open,
        };
        let mut out = Vec::new();
        walk.level("", 0, &mut out);
        out
    }
}

/// What [`Store::tree`] walks.
struct Walk<'a> {
    children: &'a BTreeMap<&'a str, Vec<&'a str>>,
    hand: &'a HashMap<String, Vec<usize>>,
    smart: &'a HashMap<String, Vec<usize>>,
    open: &'a BTreeSet<String>,
}

impl Walk<'_> {
    fn level(&self, folder: &str, depth: usize, out: &mut Vec<Node>) {
        for &child in self.children.get(folder).into_iter().flatten() {
            let filled = self.children.contains_key(child)
                || self.hand.contains_key(child)
                || self.smart.contains_key(child);
            let open = self.open.contains(child);
            out.push(Node::Folder {
                path: child.to_string(),
                depth,
                open,
                filled,
            });
            if open {
                self.level(child, depth + 1, out);
            }
        }
        for &at in self.hand.get(folder).into_iter().flatten() {
            out.push(Node::Collection { at, depth });
        }
        for &at in self.smart.get(folder).into_iter().flatten() {
            out.push(Node::Smart { at, depth });
        }
    }
}

/// The open folders after `from` is renamed to `to`: each open one
/// under it, renamed alike.
pub fn renamed_open(open: &BTreeSet<String>, from: &str, to: &str) -> BTreeSet<String> {
    let to = clean(to);
    open.iter()
        .map(|f| renamed(f, from, &to).unwrap_or_else(|| f.clone()))
        .collect()
}

/// The open folders after `path` is deleted: it gone, those under it
/// lifted a level as their folders are.
pub fn deleted_open(open: &BTreeSet<String>, path: &str) -> BTreeSet<String> {
    open.iter()
        .filter(|f| *f != path)
        .map(|f| lifted(f, path).unwrap_or_else(|| f.clone()))
        .filter(|f| !f.is_empty())
        .collect()
}

/// The folder a new one made in `folder` is typed under: its path and
/// a slash, ready for the name.
pub fn typed_in(folder: &str) -> String {
    match folder {
        "" => String::new(),
        f => format!("{f}/"),
    }
}

#[cfg(test)]
mod tests;
