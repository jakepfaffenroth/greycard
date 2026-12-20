//! The folders of the collections pane: the sets a collection sits in
//! (`Collection::set`, a slash path such as `Clients/2026`) read as a
//! tree, and the few folders that hold nothing kept beside the
//! collections so they last.
//!
//! A folder is grouping only. It has no file of its own: one that holds
//! a collection or a smart collection, at any depth, is there because
//! the set path names it, so the collection files stay as they always
//! were and a name typed with slashes in an older build shows up in its
//! folders as it is. A folder with nothing in it is named in
//! [`KEPT_FILE`], one path a line, beside `recent.txt`; that list is
//! kept to the least that says it, so a folder that has something in
//! it, or an empty one under another empty one that is named, has no
//! line.
//!
//! A folder stays until it is deleted: a collection moved out of the
//! last folder that held it leaves the folder empty rather than gone.
//! Renaming a folder rewrites the set of everything under it; deleting
//! one moves what it held up a level and never deletes a collection.

use std::collections::BTreeSet;
use std::path::Path;

use crate::collections::write_atomic;

/// The file in the collections folder naming the folders that hold
/// nothing. Its name has neither end a collection's file has, so
/// `read_folder` passes it over.
pub const KEPT_FILE: &str = "sets.txt";

/// A folder path as typed, cleaned: pieces trimmed, empty ones gone,
/// joined by single slashes. `" Clients//2026 /"` is `Clients/2026`;
/// a path of nothing is the top level, `""`.
pub fn clean(typed: &str) -> String {
    typed
        .split('/')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("/")
}

/// The folder `path` is in: `""` for one at the top level.
pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| p)
}

/// The last piece of `path`: the folder's own name.
pub fn leaf(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, l)| l)
}

/// `name` inside the folder `folder`, `""` the top level.
pub fn join(folder: &str, name: &str) -> String {
    match (folder.is_empty(), name.is_empty()) {
        (true, _) => name.to_string(),
        (_, true) => folder.to_string(),
        _ => format!("{folder}/{name}"),
    }
}

/// How deep `path` is: 0 at the top level.
pub fn depth(path: &str) -> usize {
    path.matches('/').count()
}

/// Whether the set `set` is the folder `folder` or inside it, at any
/// depth. Every set is within the top level.
pub fn within(set: &str, folder: &str) -> bool {
    folder.is_empty()
        || set == folder
        || (set.len() > folder.len()
            && set.starts_with(folder)
            && set.as_bytes()[folder.len()] == b'/')
}

/// `set` with the folder `from` renamed to `to`: the folder itself, or
/// one under it, with its start rewritten. None for a set outside it.
pub fn renamed(set: &str, from: &str, to: &str) -> Option<String> {
    if from.is_empty() || !within(set, from) {
        return None;
    }
    Some(join(to, set[from.len()..].trim_start_matches('/')))
}

/// `set` with the folder `folder` taken out of it, what it held moved
/// up a level: the folder's own contents into its parent, a folder
/// under it into the parent under the same name. None for a set
/// outside it.
pub fn lifted(set: &str, folder: &str) -> Option<String> {
    if folder.is_empty() || !within(set, folder) {
        return None;
    }
    Some(join(
        parent(folder),
        set[folder.len()..].trim_start_matches('/'),
    ))
}

/// Every folder that a set names: each set and each folder it is in,
/// the top level left out.
pub fn folders_of<'a>(sets: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for set in sets {
        let mut at = set;
        while !at.is_empty() && out.insert(at.to_string()) {
            at = parent(at);
        }
    }
    out
}

/// The folders to keep in [`KEPT_FILE`] so that `all` lasts, when the
/// sets of the collections are `used`: those `used` names no part of,
/// less any that one kept under it names already. In order.
pub fn kept_for<'a>(
    all: &BTreeSet<String>,
    used: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let implied = folders_of(used);
    let empty: Vec<&String> = all.iter().filter(|f| !implied.contains(*f)).collect();
    empty
        .iter()
        .filter(|f| !empty.iter().any(|g| g.len() > f.len() && within(g, f)))
        .map(|f| (*f).clone())
        .collect()
}

/// The folders named in the folder's [`KEPT_FILE`], cleaned and each
/// once; none when there is no file or it will not read.
pub fn read_kept(dir: &Path) -> Vec<String> {
    use std::io::Read;
    // Ours and small: a damaged one is read no further than this.
    const MOST: u64 = 256 * 1024;
    let Ok(file) = std::fs::File::open(dir.join(KEPT_FILE)) else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    if file.take(MOST).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let mut seen = BTreeSet::new();
    String::from_utf8_lossy(&bytes)
        .lines()
        .map(clean)
        .filter(|p| !p.is_empty() && seen.insert(p.clone()))
        .collect()
}

/// `kept` as the folder's [`KEPT_FILE`], through a part file; the file
/// removed when there is nothing to keep, and the folder made when
/// there is and it is not there yet.
pub fn write_kept(dir: &Path, kept: &[String]) -> std::io::Result<()> {
    let file = dir.join(KEPT_FILE);
    if kept.is_empty() {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(dir)?;
    write_atomic(&file, &format!("{}\n", kept.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_typed_path_is_cleaned_to_single_slashes() {
        assert_eq!(clean(" Clients//2026 /"), "Clients/2026");
        assert_eq!(clean("/"), "");
        assert_eq!(clean(""), "");
    }

    #[test]
    fn parent_leaf_and_join_take_a_path_apart_and_back() {
        assert_eq!(parent("A/B/C"), "A/B");
        assert_eq!(parent("A"), "");
        assert_eq!(leaf("A/B/C"), "C");
        assert_eq!(leaf("A"), "A");
        assert_eq!(join("", "A"), "A");
        assert_eq!(join("A", ""), "A");
        assert_eq!(join("A/B", "C"), "A/B/C");
        assert_eq!(depth(""), 0);
        assert_eq!(depth("A/B"), 1);
    }

    #[test]
    fn within_is_the_folder_or_under_it_and_not_a_name_that_starts_alike() {
        assert!(within("A", "A"));
        assert!(within("A/B/C", "A"));
        assert!(within("A/B", ""));
        assert!(!within("AB", "A"));
        assert!(!within("A", "A/B"));
        assert!(!within("", "A"));
    }

    #[test]
    fn renaming_a_folder_rewrites_it_and_every_folder_under_it() {
        assert_eq!(renamed("A", "A", "Z").as_deref(), Some("Z"));
        assert_eq!(renamed("A/B/C", "A", "Z/Y").as_deref(), Some("Z/Y/B/C"));
        assert_eq!(renamed("A/B", "A/B", "A/X").as_deref(), Some("A/X"));
        assert_eq!(renamed("AB", "A", "Z"), None);
        assert_eq!(renamed("", "A", "Z"), None);
        // To the top level: what was in it, there.
        assert_eq!(renamed("A/B", "A", "").as_deref(), Some("B"));
    }

    #[test]
    fn deleting_a_folder_lifts_what_it_held_one_level() {
        assert_eq!(lifted("A/B", "A/B").as_deref(), Some("A"));
        assert_eq!(lifted("A/B/C/D", "A/B").as_deref(), Some("A/C/D"));
        assert_eq!(lifted("A", "A").as_deref(), Some(""));
        assert_eq!(lifted("A/C", "A").as_deref(), Some("C"));
        assert_eq!(lifted("A/C", "A/B"), None);
    }

    #[test]
    fn the_folders_of_sets_take_in_every_folder_they_are_in() {
        assert_eq!(
            folders_of(["A/B/C", "A/D", "", "E"]),
            set(&["A", "A/B", "A/B/C", "A/D", "E"])
        );
    }

    #[test]
    fn only_empty_folders_no_other_kept_one_names_are_kept() {
        let all = set(&["A", "A/B", "A/B/C", "D", "E", "E/F"]);
        // A/B/C holds a collection, so A and A/B need nothing; E/F is
        // empty and says E too; D is empty on its own.
        assert_eq!(kept_for(&all, ["A/B/C"]), ["D", "E/F"]);
        assert!(kept_for(&all, ["A/B/C", "D", "E/F"]).is_empty());
    }

    #[test]
    fn the_kept_file_round_trips_and_goes_when_empty() {
        let dir = std::env::temp_dir().join(format!(
            "greycard-collection-sets-{}-{}",
            std::process::id(),
            crate::collections::new_id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = Dir(dir);
        assert!(read_kept(dir.path()).is_empty());
        write_kept(dir.path(), &["A/B".into(), "C".into()]).unwrap();
        assert_eq!(read_kept(dir.path()), ["A/B", "C"]);
        std::fs::write(dir.path().join(KEPT_FILE), "A//B\n\n C \nC\n").unwrap();
        assert_eq!(read_kept(dir.path()), ["A/B", "C"]);
        write_kept(dir.path(), &[]).unwrap();
        assert!(!dir.path().join(KEPT_FILE).exists());
        // None to take away is no trouble.
        write_kept(dir.path(), &[]).unwrap();
    }

    /// A scratch folder, removed when the test ends.
    struct Dir(std::path::PathBuf);

    impl Dir {
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
