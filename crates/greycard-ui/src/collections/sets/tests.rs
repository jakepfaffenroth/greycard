use super::*;
use crate::collections::{Collection, DIR, Smart};
use crate::filter::Saved;
use std::path::PathBuf;

fn scratch(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "greycard-collection-sets-{what}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dunce::canonicalize(&dir).unwrap().join(DIR)
}

/// A store over `dir` holding collections named as typed, and smart
/// ones after `|` in the list, each written.
fn store(dir: &std::path::Path, names: &[&str]) -> Store {
    let mut store = Store::load(dir.to_path_buf());
    for typed in names {
        if let Some(smart) = typed.strip_prefix('|') {
            let s = Smart::new(smart, Saved::default(), None);
            let id = s.id.clone();
            store.smart.push(s);
            store.save(&id);
        } else {
            let c = Collection::new(typed);
            let id = c.id.clone();
            store.list.push(c);
            store.save(&id);
        }
    }
    store.sort();
    store
}

fn open(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

/// The tree as words: a set `+path` (open) or `-path` (shut) or
/// `.path` (nothing in it), after it ` =name` for the collection that
/// is its row (`=*name` a smart one), a collection by its name, a
/// smart one by `*name`, each indented by its depth.
fn drawn(store: &Store, open: &BTreeSet<String>) -> Vec<String> {
    store
        .tree(open)
        .into_iter()
        .map(|n| match n {
            Node::Set {
                path,
                depth,
                open,
                filled,
                own,
            } => {
                let mark = if !filled {
                    '.'
                } else if open {
                    '+'
                } else {
                    '-'
                };
                let own = match own {
                    None => String::new(),
                    Some(Own::Collection(at)) => format!(" ={}", store.list[at].name),
                    Some(Own::Smart(at)) => format!(" =*{}", store.smart[at].name),
                };
                format!("{}{mark}{path}{own}", "  ".repeat(depth))
            }
            Node::Collection { at, depth } => {
                format!("{}{}", "  ".repeat(depth), store.list[at].name)
            }
            Node::Smart { at, depth } => {
                format!("{}*{}", "  ".repeat(depth), store.smart[at].name)
            }
        })
        .collect()
}

fn set_of(store: &Store, name: &str) -> String {
    store
        .list
        .iter()
        .find(|c| c.name == name)
        .map(|c| c.set.clone())
        .or_else(|| {
            store
                .smart
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.set.clone())
        })
        .unwrap()
}

#[test]
fn the_tree_is_built_from_the_sets_sets_first_and_open_ones_unfolded() {
    let dir = scratch("tree");
    let s = store(
        &dir,
        &[
            "Loose",
            "Clients/2026/Cover",
            "Clients/Acme",
            "Clients/2025/Old",
            "|Clients/Best",
            "|Everything five",
            "archive/x",
        ],
    );
    // All shut: the top level only, sets by name, case aside.
    assert_eq!(
        drawn(&s, &open(&[])),
        ["-archive", "-Clients", "Loose", "*Everything five"]
    );
    // Clients open, 2026 under it open too; 2025 shut.
    assert_eq!(
        drawn(&s, &open(&["Clients", "Clients/2026"])),
        [
            "-archive",
            "+Clients",
            "  -Clients/2025",
            "  +Clients/2026",
            "    Cover",
            "  Acme",
            "  *Best",
            "Loose",
            "*Everything five",
        ]
    );
    // A set open inside a shut one draws nothing.
    assert_eq!(drawn(&s, &open(&["Clients/2026"]))[1], "-Clients");
}

/// A name with slashes from an older build is in its sets as it is,
/// and its file is not rewritten by being drawn.
#[test]
fn an_older_name_with_slashes_shows_in_its_sets_untouched() {
    let dir = scratch("older");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("abc.json"),
        r#"{"version":1,"name":"Cover","set":"Clients/2026","made":1,"refs":[]}"#,
    )
    .unwrap();
    let before = std::fs::read(dir.join("abc.json")).unwrap();
    let s = Store::load(dir.clone());
    assert_eq!(
        drawn(&s, &open(&["Clients", "Clients/2026"])),
        ["+Clients", "  +Clients/2026", "    Cover"]
    );
    assert_eq!(std::fs::read(dir.join("abc.json")).unwrap(), before);
    assert!(!dir.join("sets.txt").exists());
}

#[test]
fn an_empty_set_is_kept_on_disk_and_read_back() {
    let dir = scratch("empty");
    let mut s = store(&dir, &["Clients/Acme"]);
    assert_eq!(s.new_set(" Later / Plans "), Some("Later/Plans".into()));
    // There already: none.
    assert_eq!(s.new_set("Clients"), None);
    assert_eq!(s.new_set(" / "), None);
    assert_eq!(s.kept, ["Later/Plans"]);
    let again = Store::load(dir.clone());
    assert_eq!(
        drawn(&again, &open(&["Later"])),
        ["-Clients", "+Later", "  .Later/Plans"]
    );
    // Filled, it needs no line; emptied again, it keeps its place.
    let mut s = again;
    let id = s.list[0].id.clone();
    assert!(s.move_to(&id, "Later/Plans"));
    assert_eq!(s.kept, ["Clients"]);
    assert!(s.move_to(&id, ""));
    assert_eq!(s.kept, ["Clients", "Later/Plans"]);
    assert_eq!(
        drawn(&Store::load(dir), &open(&[])),
        [".Clients", "-Later", "Acme"]
    );
}

#[test]
fn renaming_a_set_rewrites_every_set_under_it_nested_and_smart() {
    let dir = scratch("rename");
    let mut s = store(
        &dir,
        &[
            "Clients/Acme",
            "Clients/2026/Cover",
            "Clients/2026/deep/Inner",
            "|Clients/2026/Smart",
            "Clientsville/Other",
            "Loose",
        ],
    );
    assert_eq!(
        s.new_set("Clients/2026/Empty"),
        Some("Clients/2026/Empty".into())
    );
    assert_eq!(s.rename_set("Clients/2026", "Work/Y2026"), Some(3));
    assert_eq!(set_of(&s, "Cover"), "Work/Y2026");
    assert_eq!(set_of(&s, "Inner"), "Work/Y2026/deep");
    assert_eq!(set_of(&s, "Smart"), "Work/Y2026");
    assert_eq!(set_of(&s, "Acme"), "Clients");
    // A set named alike is not under it.
    assert_eq!(set_of(&s, "Other"), "Clientsville");
    assert_eq!(set_of(&s, "Loose"), "");
    assert_eq!(s.kept, ["Work/Y2026/Empty"]);
    // On disk as well.
    let again = Store::load(dir);
    assert_eq!(set_of(&again, "Inner"), "Work/Y2026/deep");
    assert_eq!(set_of(&again, "Smart"), "Work/Y2026");
    assert!(again.sets().contains("Work/Y2026/Empty"));
    // Refused: not there, blank, the same.
    let mut s = again;
    assert_eq!(s.rename_set("Nowhere", "X"), None);
    assert_eq!(s.rename_set("Work", " "), None);
    assert_eq!(s.rename_set("Work", "Work"), None);
    // Nor inside itself.
    assert_eq!(s.rename_set("Work", "Work/Inner"), None);
    // Holding only a set is holding something.
    assert!(s.holds_any("Work"));
    s.new_set("Shell/Only").unwrap();
    assert_eq!(s.held_in("Shell"), 0);
    assert!(s.holds_any("Shell"));
    assert!(!s.holds_any("Shell/Only"));
}

#[test]
fn deleting_a_set_moves_what_it_held_up_a_level_and_deletes_no_collection() {
    let dir = scratch("delete");
    let mut s = store(
        &dir,
        &[
            "A/Top",
            "A/B/Mid",
            "A/B/C/Deep",
            "|A/B/Smart",
            "A/BB/Beside",
        ],
    );
    s.new_set("A/B/Empty").unwrap();
    let count = s.list.len() + s.smart.len();
    assert_eq!(s.held_in("A/B"), 3);
    assert_eq!(s.delete_set("A/B"), Some(3));
    assert_eq!(s.list.len() + s.smart.len(), count);
    assert_eq!(set_of(&s, "Mid"), "A");
    assert_eq!(set_of(&s, "Smart"), "A");
    assert_eq!(set_of(&s, "Deep"), "A/C");
    assert_eq!(set_of(&s, "Beside"), "A/BB");
    assert_eq!(set_of(&s, "Top"), "A");
    assert!(!s.sets().contains("A/B"));
    assert!(s.sets().contains("A/Empty"));
    // A top-level set's contents go to the top level.
    assert_eq!(s.delete_set("A"), Some(5));
    assert_eq!(set_of(&s, "Deep"), "C");
    assert_eq!(set_of(&s, "Top"), "");
    assert_eq!(s.kept, ["Empty"]);
    let again = Store::load(dir);
    assert_eq!(set_of(&again, "Beside"), "BB");
    assert_eq!(again.list.len() + again.smart.len(), count);
    // An empty set goes with nothing moved; one not there is none.
    let mut s = again;
    assert_eq!(s.delete_set("Empty"), Some(0));
    assert!(s.kept.is_empty());
    assert_eq!(s.delete_set("Empty"), None);
}

#[test]
fn moving_a_collection_changes_its_set_and_keeps_its_name() {
    let dir = scratch("move");
    let mut s = store(&dir, &["Clients/Acme", "|Saved"]);
    let acme = s.list[0].id.clone();
    let saved = s.smart[0].id.clone();
    assert!(s.move_to(&acme, "Archive/2025"));
    assert!(s.move_to(&saved, "Archive"));
    // Where it is already: nothing.
    assert!(!s.move_to(&saved, "Archive"));
    assert!(!s.move_to("no-such-id", "Archive"));
    let again = Store::load(dir);
    assert_eq!(set_of(&again, "Acme"), "Archive/2025");
    assert_eq!(set_of(&again, "Saved"), "Archive");
    // The set it left stays, empty.
    assert!(again.sets().contains("Clients"));
}

#[test]
fn the_open_sets_follow_a_rename_and_a_delete() {
    let o = open(&["A", "A/B", "A/B/C", "AB"]);
    assert_eq!(renamed_open(&o, "A/B", "Z"), open(&["A", "Z", "Z/C", "AB"]));
    assert_eq!(deleted_open(&o, "A/B"), open(&["A", "A/C", "AB"]));
    assert_eq!(deleted_open(&o, "A"), open(&["B", "B/C", "AB"]));
    assert_eq!(typed_in(""), "");
    assert_eq!(typed_in("A/B"), "A/B/");
}

/// Collection `name`'s frames set to `frames`, hashes with an optional
/// `@version`.
fn holding(store: &mut Store, name: &str, frames: &[&str]) {
    let c = store.list.iter_mut().find(|c| c.name == name).unwrap();
    c.refs = frames
        .iter()
        .map(|f| {
            let (hash, version) = match f.split_once('@') {
                Some((h, v)) => (h, Some(v.to_string())),
                None => (*f, None),
            };
            crate::collections::Reference {
                hash: hash.into(),
                hint: format!("{hash}.ARW"),
                version,
            }
        })
        .collect();
}

#[test]
fn a_set_totals_the_distinct_frames_of_its_collections_at_any_depth() {
    let dir = scratch("totals");
    let mut s = store(
        &dir,
        &[
            "Clients/2026/Cover",
            "Clients/Acme",
            "Clients/Empty",
            "|Clients/Best",
            "Loose",
            "archive/x",
        ],
    );
    holding(&mut s, "Cover", &["a", "b", "b@v1"]);
    // `a` in both: once in Clients.
    holding(&mut s, "Acme", &["a", "c"]);
    holding(&mut s, "Loose", &["a", "z"]);
    let totals = s.frames_in(["Clients", "Clients/2026", "archive", "Later"]);
    assert_eq!(totals["Clients"], 4);
    assert_eq!(totals["Clients/2026"], 3);
    // Nothing held, or a set none is in: none.
    assert_eq!(totals["archive"], 0);
    assert_eq!(totals["Later"], 0);
    // Only the sets asked for.
    assert_eq!(totals.len(), 4);
    assert!(s.frames_in([]).is_empty());
}

#[test]
fn a_collection_whose_path_is_a_set_is_that_set_s_row() {
    let dir = scratch("own");
    let s = store(
        &dir,
        &[
            "Clients",
            "Clients/Acme",
            "Clients/Acme/Prints",
            "|Clients/Acme",
            "Clients/2026/Cover",
            "|Work",
            "Work/Jobs",
            "Loose",
        ],
    );
    // Clients and Acme are their sets' rows, listed nowhere else; the
    // smart Acme shares the path and lists as any other. A smart one
    // owns a row when no hand-filled one does.
    assert_eq!(
        drawn(&s, &open(&["Clients", "Clients/Acme"])),
        [
            "+Clients =Clients",
            "  -Clients/2026",
            "  +Clients/Acme =Acme",
            "    Prints",
            "  *Acme",
            "-Work =*Work",
            "Loose",
        ]
    );
    let clients = s.list.iter().find(|c| c.name == "Clients").unwrap();
    assert_eq!(s.owner_of("Clients"), Some(clients.id.as_str()));
    assert_eq!(s.owner_of("Clients/2026"), None);
    // A collection whose path is no set is no set's row.
    assert_eq!(s.owner_of("Loose"), None);
    assert_eq!(s.path_of(&clients.id).as_deref(), Some("Clients"));
}

#[test]
fn renaming_a_collection_that_is_a_set_s_row_carries_the_set() {
    let dir = scratch("own-rename");
    let mut s = store(
        &dir,
        &[
            "A/Clients",
            "A/Clients/Acme",
            "A/Clients/Acme/Deep",
            "|A/Clients/Smart",
        ],
    );
    s.new_set("A/Clients/Empty").unwrap();
    let id = s
        .list
        .iter()
        .find(|c| c.name == "Clients")
        .unwrap()
        .id
        .clone();
    assert_eq!(
        s.rename(&id, "Work/Customers"),
        Some(("A/Clients".into(), "Work/Customers".into()))
    );
    assert_eq!(set_of(&s, "Customers"), "Work");
    assert_eq!(set_of(&s, "Acme"), "Work/Customers");
    assert_eq!(set_of(&s, "Deep"), "Work/Customers/Acme");
    assert_eq!(set_of(&s, "Smart"), "Work/Customers");
    // The set it left is kept, empty; the old path gone.
    assert!(s.sets().contains("A"));
    assert!(!s.sets().contains("A/Clients"));
    assert!(s.sets().contains("Work/Customers/Empty"));
    assert_eq!(s.owner_of("Work/Customers"), Some(id.as_str()));
    let again = Store::load(dir);
    assert_eq!(set_of(&again, "Deep"), "Work/Customers/Acme");
    // Renamed inside its own set, it goes alone.
    let mut s = again;
    assert_eq!(s.rename(&id, "Work/Customers/Old"), None);
    assert_eq!(set_of(&s, "Old"), "Work/Customers");
    assert_eq!(set_of(&s, "Acme"), "Work/Customers");
    // So does one that is no set's row.
    assert_eq!(s.rename(&id, "Old"), None);
    assert_eq!(set_of(&s, "Old"), "");
    assert_eq!(set_of(&s, "Acme"), "Work/Customers");
    // A set's row a level down carries its own set alone.
    let acme = s.list.iter().find(|c| c.name == "Acme").unwrap().id.clone();
    assert_eq!(
        s.rename(&acme, "Acme"),
        Some(("Work/Customers/Acme".into(), "Acme".into()))
    );
    assert_eq!(set_of(&s, "Deep"), "Acme");
    assert_eq!(set_of(&s, "Smart"), "Work/Customers");
}

#[test]
fn deleting_a_collection_that_is_a_set_s_row_leaves_the_set() {
    let dir = scratch("own-delete");
    let mut s = store(&dir, &["Clients", "Clients/Acme"]);
    s.new_set("Lone/Empty").unwrap();
    let id = s
        .list
        .iter()
        .find(|c| c.name == "Clients")
        .unwrap()
        .id
        .clone();
    let before = s.sets();
    assert!(s.delete(&id));
    s.keep_after(before);
    assert_eq!(
        drawn(&s, &open(&["Clients"])),
        ["+Clients", "  Acme", "-Lone"]
    );
    assert_eq!(set_of(&s, "Acme"), "Clients");
    // One that owned an empty set leaves it kept.
    let lone = store(&dir, &["Lone"])
        .list
        .iter()
        .find(|c| c.name == "Lone")
        .unwrap()
        .id
        .clone();
    let mut s = Store::load(dir);
    assert_eq!(s.owner_of("Lone"), Some(lone.as_str()));
    let before = s.sets();
    assert!(s.delete(&lone));
    s.keep_after(before);
    assert!(s.sets().contains("Lone/Empty"));
}
