//! The sets of the collections pane, as the store holds them: built
//! from the collections' sets and the empty ones kept in `sets.txt`
//! (`greycard_library::collection_sets`), made, renamed and deleted,
//! and a collection moved into one. A set is grouping only: none of
//! this touches a frame, and none of it deletes a collection.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use greycard_library::collection_sets::{
    clean, join, kept_for, leaf, lifted, parent, renamed, sets_of, within, write_kept,
};

use super::{Pair, Reference, Store};

/// A row of the pane's tree, in the order it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A set by its path, at `depth` (0 the top level): whether it
    /// is open, whether it holds anything to open, and the collection
    /// whose own path it is, if one is ([`Store::owner_of`]).
    Set {
        path: String,
        depth: usize,
        open: bool,
        filled: bool,
        own: Option<Own>,
    },
    /// A collection filled by hand, by its place in `Store::list`.
    Collection { at: usize, depth: usize },
    /// A smart collection, by its place in `Store::smart`.
    Smart { at: usize, depth: usize },
}

/// A collection a set's row is: one whose set and name, joined, are
/// the set's path, so it holds what is in the set as well as its own
/// frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Own {
    /// By its place in `Store::list`.
    Collection(usize),
    /// By its place in `Store::smart`.
    Smart(usize),
}

/// A collection's own path: its set and its name, cleaned; none for a
/// blank name.
fn own_path(set: &str, name: &str) -> Option<String> {
    let path = clean(&join(&clean(set), name));
    (!name.trim().is_empty()).then_some(path)
}

impl Store {
    /// Each collection's and smart collection's set, cleaned, the
    /// hand-filled ones first, in the store's order.
    fn item_sets(&self) -> Vec<String> {
        self.list
            .iter()
            .map(|c| clean(&c.set))
            .chain(self.smart.iter().map(|s| clean(&s.set)))
            .collect()
    }

    /// Every set of the pane: those a collection names, and those kept
    /// empty, each with the sets it is in.
    pub fn sets(&self) -> BTreeSet<String> {
        let sets = self.item_sets();
        let mut all = sets_of(sets.iter().map(String::as_str));
        all.extend(sets_of(self.kept.iter().map(String::as_str)));
        all
    }

    /// Whether the set `path` holds anything: a collection, a smart
    /// one, or a set, at any depth.
    pub fn holds_any(&self, path: &str) -> bool {
        self.held_in(path) > 0
            || self
                .sets()
                .iter()
                .any(|f| f.len() > path.len() && within(f, path))
    }

    /// How many collections and smart collections the set `path`
    /// holds, at any depth.
    pub fn held_in(&self, path: &str) -> usize {
        self.item_sets().iter().filter(|s| within(s, path)).count()
    }

    /// How many frames the hand-filled collections in each set of
    /// `paths` hold, at any depth, a frame in two of them once. One
    /// pass over the collections, each frame put in every set of
    /// `paths` it is under; a smart collection holds none.
    pub fn frames_in<'a>(
        &self,
        paths: impl IntoIterator<Item = &'a str>,
    ) -> HashMap<String, usize> {
        let mut held: HashMap<&str, HashSet<Pair<'_>>> =
            paths.into_iter().map(|p| (p, HashSet::new())).collect();
        for c in &self.list {
            let set = clean(&c.set);
            let mut at = set.as_str();
            while !at.is_empty() {
                if let Some(frames) = held.get_mut(at) {
                    frames.extend(c.refs.iter().map(Reference::pair));
                }
                at = parent(at);
            }
        }
        held.into_iter()
            .map(|(p, frames)| (p.to_string(), frames.len()))
            .collect()
    }

    /// Each set's collection by its own path, the first in the store's
    /// order taking it, the hand-filled ones first: the rest that share
    /// a path list as any other.
    fn owners(&self) -> HashMap<String, Own> {
        let sets = self.sets();
        let mut owners = HashMap::new();
        let hand = self.list.iter().map(|c| (&c.set, &c.name));
        let smart = self.smart.iter().map(|s| (&s.set, &s.name));
        let own = (0..self.list.len())
            .map(Own::Collection)
            .chain((0..self.smart.len()).map(Own::Smart));
        for ((set, name), own) in hand.chain(smart).zip(own) {
            if let Some(path) = own_path(set, name).filter(|p| sets.contains(p)) {
                owners.entry(path).or_insert(own);
            }
        }
        owners
    }

    /// The collection or smart one, by id, that the set `path`'s row
    /// is: the first whose own path it is.
    pub fn owner_of(&self, path: &str) -> Option<&str> {
        Some(match self.owners().get(path)? {
            Own::Collection(at) => self.list[*at].id.as_str(),
            Own::Smart(at) => self.smart[*at].id.as_str(),
        })
    }

    /// Collection or smart collection `id`'s own path: its set and
    /// its name.
    pub fn path_of(&self, id: &str) -> Option<String> {
        let (set, name) = if let Some(c) = self.list.iter().find(|c| c.id == id) {
            (&c.set, &c.name)
        } else {
            let s = self.smart.iter().find(|s| s.id == id)?;
            (&s.set, &s.name)
        };
        own_path(set, name)
    }

    /// Collection or smart collection `id` renamed to `typed`, a name
    /// after its sets. One that is a set's row takes the set along,
    /// everything in it renamed to its new path, unless that is inside
    /// the set, where it goes alone. The set's old and new paths, when
    /// it went along.
    pub fn rename(&mut self, id: &str, typed: &str) -> Option<(String, String)> {
        let before = self.sets();
        let from = self.path_of(id)?;
        let held = self.owner_of(&from) == Some(id);
        let (set, name) = greycard_library::collections::split_name(typed);
        if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            (c.set, c.name) = (set, name);
        } else if let Some(s) = self.smart.iter_mut().find(|s| s.id == id) {
            (s.set, s.name) = (set, name);
        }
        self.sort();
        self.save(id);
        let to = self.path_of(id)?;
        let carried = (held && !within(&to, &from)).then_some((from, to));
        let before = match &carried {
            Some((from, to)) => {
                self.rename_set(from, to);
                before
                    .into_iter()
                    .map(|f| renamed(&f, from, to).unwrap_or(f))
                    .collect()
            }
            None => before,
        };
        self.keep_after(before);
        carried
    }

    /// The empty ones among `all` kept, so every set of it lasts;
    /// the file written when what it names changed, said in the log
    /// when it will not be.
    fn keep_sets(&mut self, all: &BTreeSet<String>) {
        let sets = self.item_sets();
        let kept = kept_for(all, sets.iter().map(String::as_str));
        if kept == self.kept {
            return;
        }
        self.kept = kept;
        if let Some(dir) = self.dir.as_deref()
            && let Err(e) = write_kept(dir, &self.kept)
        {
            tracing::warn!("collections: the empty sets not kept: {e}");
        }
    }

    /// The sets there were before a change (`before`, from
    /// [`Store::sets`]) kept, so a collection renamed or deleted out
    /// of the last set that held it leaves the set empty, not
    /// gone.
    pub fn keep_after(&mut self, before: BTreeSet<String>) {
        let mut all = before;
        all.extend(self.sets());
        self.keep_sets(&all);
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

    /// A set made at `typed`, a slash path from the top level: its
    /// path, none for a blank one or one that is there already.
    pub fn new_set(&mut self, typed: &str) -> Option<String> {
        let path = clean(typed);
        let mut all = self.sets();
        if path.is_empty() || all.contains(&path) {
            return None;
        }
        all.extend(sets_of([path.as_str()]));
        self.keep_sets(&all);
        Some(path)
    }

    /// The set `from` renamed to the path `typed`, from the top
    /// level: it and every set under it, and the set of everything
    /// they hold, rewritten. A path that is there already takes it in.
    /// How many collections moved; none when nothing was renamed (a
    /// set not there, a blank path, the same one, or one inside
    /// itself).
    pub fn rename_set(&mut self, from: &str, typed: &str) -> Option<usize> {
        let to = clean(typed);
        let before = self.sets();
        if from.is_empty() || to.is_empty() || within(&to, from) || !before.contains(from) {
            return None;
        }
        let moved = self.reset(|set| renamed(set, from, &to));
        let mut all: BTreeSet<String> = before
            .into_iter()
            .map(|f| renamed(&f, from, &to).unwrap_or(f))
            .collect();
        all.extend(sets_of([to.as_str()]));
        self.keep_sets(&all);
        Some(moved)
    }

    /// The set `path` deleted: what it held moved up a level, its
    /// sets with their contents and its collections into the set
    /// it was in. No collection is deleted. How many moved; none for a
    /// set not there.
    pub fn delete_set(&mut self, path: &str) -> Option<usize> {
        let before = self.sets();
        if path.is_empty() || !before.contains(path) {
            return None;
        }
        let moved = self.reset(|set| lifted(set, path));
        let all: BTreeSet<String> = before
            .into_iter()
            .filter(|f| f != path)
            .map(|f| lifted(&f, path).unwrap_or(f))
            .collect();
        self.keep_sets(&all);
        Some(moved)
    }

    /// Collection or smart collection `id` put in the set `path`,
    /// `""` the top level, its name as it was; the set it left kept,
    /// empty or not. True when it moved.
    pub fn move_to(&mut self, id: &str, path: &str) -> bool {
        let path = clean(path);
        let mut all = self.sets();
        let slot = if let Some(c) = self.list.iter_mut().find(|c| c.id == id) {
            &mut c.set
        } else if let Some(s) = self.smart.iter_mut().find(|s| s.id == id) {
            &mut s.set
        } else {
            return false;
        };
        if clean(slot) == path {
            return false;
        }
        *slot = path.clone();
        self.sort();
        self.save(id);
        all.extend(sets_of([path.as_str()]));
        self.keep_sets(&all);
        true
    }

    /// The pane's rows: at each level its sets by name, then its
    /// collections, then its smart ones, in the store's order; a set
    /// open (`open`, by path) with its own rows under it. A collection
    /// that is a set's row is drawn there alone.
    pub fn tree(&self, open: &BTreeSet<String>) -> Vec<Node> {
        let sets = self.sets();
        let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for f in &sets {
            children.entry(parent(f)).or_default().push(f);
        }
        for list in children.values_mut() {
            list.sort_by_key(|f| (leaf(f).to_lowercase(), leaf(f).to_string()));
        }
        // A set's own collection is its row, and not listed again.
        let owners = self.owners();
        let owned: HashSet<Own> = owners.values().copied().collect();
        let mut hand: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, c) in self.list.iter().enumerate() {
            if !owned.contains(&Own::Collection(i)) {
                hand.entry(clean(&c.set)).or_default().push(i);
            }
        }
        let mut smart: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, s) in self.smart.iter().enumerate() {
            if !owned.contains(&Own::Smart(i)) {
                smart.entry(clean(&s.set)).or_default().push(i);
            }
        }
        let walk = Walk {
            children: &children,
            hand: &hand,
            smart: &smart,
            owners: &owners,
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
    owners: &'a HashMap<String, Own>,
    open: &'a BTreeSet<String>,
}

impl Walk<'_> {
    fn level(&self, set: &str, depth: usize, out: &mut Vec<Node>) {
        for &child in self.children.get(set).into_iter().flatten() {
            let filled = self.children.contains_key(child)
                || self.hand.contains_key(child)
                || self.smart.contains_key(child);
            let open = self.open.contains(child);
            out.push(Node::Set {
                path: child.to_string(),
                depth,
                open,
                filled,
                own: self.owners.get(child).copied(),
            });
            if open {
                self.level(child, depth + 1, out);
            }
        }
        for &at in self.hand.get(set).into_iter().flatten() {
            out.push(Node::Collection { at, depth });
        }
        for &at in self.smart.get(set).into_iter().flatten() {
            out.push(Node::Smart { at, depth });
        }
    }
}

/// The open sets after `from` is renamed to `to`: each open one
/// under it, renamed alike.
pub fn renamed_open(open: &BTreeSet<String>, from: &str, to: &str) -> BTreeSet<String> {
    let to = clean(to);
    open.iter()
        .map(|f| renamed(f, from, &to).unwrap_or_else(|| f.clone()))
        .collect()
}

/// The open sets after `path` is deleted: it gone, those under it
/// lifted a level as their sets are.
pub fn deleted_open(open: &BTreeSet<String>, path: &str) -> BTreeSet<String> {
    open.iter()
        .filter(|f| *f != path)
        .map(|f| lifted(f, path).unwrap_or_else(|| f.clone()))
        .filter(|f| !f.is_empty())
        .collect()
}

/// What a new one made in the set `set` is typed under: its path and
/// a slash, ready for the name.
pub fn typed_in(set: &str) -> String {
    match set {
        "" => String::new(),
        f => format!("{f}/"),
    }
}

#[cfg(test)]
mod tests;
