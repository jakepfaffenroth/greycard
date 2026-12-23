use super::*;
use crate::panel::browser::show_set;
use crate::panel::words::completions;
use crate::testing::{self, folder, settle, state_for, window};

/// Frames with these keywords open, the first `chosen` of them chosen,
/// and the section unfolded; what is kept goes in `dir`.
fn open(words: &[&[&str]], chosen: usize, dir: Option<&Path>) -> (App, Rc<Shared>, Rc<Worker>) {
    let app = window(words.len());
    let (state, worker) = state_for(&app, folder(words.len()));
    app.set_collapsed_keyword_library(false);
    {
        let mut st = state.borrow_mut();
        // A rename is refused with nowhere to write it.
        st.window.write_sidecars = true;
        for (sidecar, words) in st.sidecars.iter_mut().zip(words) {
            sidecar
                .meta
                .set_keywords(words.iter().map(|w| w.to_string()).collect());
        }
        if let Some(dir) = dir {
            load(&mut st, &dir.join("library.sqlite"));
        }
    }
    app.invoke_select(0);
    {
        let mut st = state.borrow_mut();
        st.views.picked = (0..chosen).collect();
        show_set(&mut st, &app);
        show(&st, &app);
    }
    (app, state, worker)
}

fn view(app: &App) -> KeywordTree<'_> {
    app.global::<KeywordTree>()
}

/// Each row as it reads: indented, its name, its count.
fn tree_of(app: &App) -> Vec<String> {
    view(app)
        .get_rows()
        .iter()
        .map(|r| {
            let depth = usize::try_from(r.depth).unwrap();
            format!("{}{} {}", "  ".repeat(depth), r.name, r.count)
        })
        .collect()
}

fn state_of(app: &App, path: &str) -> i32 {
    let rows = view(app).get_rows();
    rows.iter().find(|r| r.path == path).expect("a row").state
}

fn recent_of(app: &App) -> Vec<(String, i32)> {
    let recent = view(app).get_recent();
    recent.iter().map(|r| (r.name.into(), r.state)).collect()
}

fn keywords_of(state: &Rc<Shared>, i: usize) -> Vec<String> {
    state.borrow().sidecars[i].meta.keywords.clone()
}

/// The sheet answered with `name`.
fn answer(app: &App, name: &str) {
    assert!(view(app).get_sheet_open());
    view(app).set_sheet_name(name.into());
    view(app).invoke_sheet_edited(name.into());
    view(app).invoke_sheet_done();
}

/// Parents start folded, are counted once a frame however many of the
/// keywords under them it has, and open and fold at a press.
#[test]
fn the_tree_counts_each_frame_once_and_unfolds() {
    let (app, _state, _worker) = open(
        &[
            &["Places/Scotland/Skye", "Places/Scotland/Glencoe"],
            &["Places/Norway", "dusk"],
            &["places/scotland"],
        ],
        1,
        None,
    );
    assert_eq!(tree_of(&app), ["dusk 1", "Places 3"]);
    view(&app).invoke_folded("Places".into());
    assert_eq!(
        tree_of(&app),
        ["dusk 1", "Places 3", "  Norway 1", "  Scotland 2"]
    );
    view(&app).invoke_folded("Places/Scotland".into());
    view(&app).invoke_folded("Places".into());
    assert_eq!(tree_of(&app), ["dusk 1", "Places 3"]);
    // What was open under it is again.
    view(&app).invoke_folded("Places".into());
    assert_eq!(tree_of(&app).len(), 6);
}

/// The field finds by a keyword's own name, with the parents that lead
/// to it, whatever is folded; emptied, the folds are as they were.
#[test]
fn find_shows_what_matches_and_the_way_to_it() {
    let (app, _state, _worker) = open(&[&["Places/Scotland/Skye", "Skerries", "dusk"]], 1, None);
    view(&app).invoke_find_edited("SK".into());
    assert_eq!(
        tree_of(&app),
        [
            "dusk 1",
            "Places 1",
            "  Scotland 1",
            "    Skye 1",
            "Skerries 1"
        ]
    );
    view(&app).invoke_find_edited("skye".into());
    assert_eq!(tree_of(&app), ["Places 1", "  Scotland 1", "    Skye 1"]);
    view(&app).invoke_find_edited("nowhere".into());
    assert!(tree_of(&app).is_empty());
    assert_eq!(
        view(&app).get_none_text(),
        "No keyword has this in its name."
    );
    view(&app).invoke_find_edited("".into());
    assert_eq!(tree_of(&app), ["dusk 1", "Places 1", "Skerries 1"]);
}

/// A box is a dash over a keyword some of the frames have, and a check
/// over one they all have: a press gives it to all, the next takes it
/// off all. A parent's box is its own keyword's, not its children's.
#[test]
fn a_box_puts_a_keyword_on_every_frame_and_takes_it_off() {
    let (app, state, _worker) = open(&[&["dusk", "Places/Skye"], &["Places/Skye"], &[]], 2, None);
    assert_eq!(state_of(&app, "dusk"), 1);
    assert_eq!(state_of(&app, "Places"), 0);
    view(&app).invoke_toggled("dusk".into(), 1);
    assert_eq!(state_of(&app, "dusk"), 2);
    assert_eq!(tree_of(&app), ["dusk 2", "Places 2"]);
    assert_eq!(keywords_of(&state, 1), ["Places/Skye", "dusk"]);
    view(&app).invoke_toggled("dusk".into(), 2);
    assert_eq!(tree_of(&app), ["Places 2"]);
    assert!(keywords_of(&state, 2).is_empty(), "not chosen");
}

/// The last nine put on, the latest first, from the field or the tree;
/// a press in the grid adds or takes off and moves nothing in it. They
/// are there at the next start.
#[test]
fn the_recent_keywords_are_offered_and_remembered() {
    let dir = testing::scratch_dir("keywords-recent");
    let (app, state, _worker) = open(&[&[], &[]], 1, Some(&dir));
    assert!(recent_of(&app).is_empty());
    app.invoke_keyword_added("Places/Skye, dusk".into());
    app.invoke_keyword_added("Anna".into());
    let on = |name: &str| (name.to_string(), 2);
    let names: Vec<_> = recent_of(&app).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names[0], "Anna");
    assert_eq!(names.len(), 3);
    assert!(recent_of(&app).contains(&on("Skye")), "by its own name");

    view(&app).invoke_recent_pressed("Places/Skye".into(), 2);
    assert_eq!(keywords_of(&state, 0), ["dusk", "Anna"]);
    view(&app).invoke_recent_pressed("Places/Skye".into(), 0);
    assert_eq!(keywords_of(&state, 0), ["dusk", "Anna", "Places/Skye"]);
    let after: Vec<_> = recent_of(&app).into_iter().map(|(n, _)| n).collect();
    assert_eq!(after, names, "in their places");

    for i in 0..12 {
        app.invoke_keyword_added(format!("w{i}").into());
    }
    assert_eq!(recent_of(&app).len(), 9);
    assert_eq!(recent_of(&app)[0].0, "w11");
    let (again, _state, _worker) = open(&[&[]], 1, Some(&dir));
    assert_eq!(recent_of(&again)[0], ("w11".to_string(), 0));
    testing::remove_dir_retry(&dir);
}

/// A library made, filled, and picked: its keywords stand in the tree
/// with no frame having them, and the KEYWORDS field offers them.
/// Taking one out, or deleting the library, leaves the frames alone.
#[test]
fn a_keyword_library_is_a_list_of_its_own() {
    let dir = testing::scratch_dir("keywords-library");
    let (app, state, _worker) = open(&[&["Ceremony/Vows", "dusk"]], 1, Some(&dir));
    view(&app).invoke_command("new".into());
    answer(&app, "a/b");
    assert!(view(&app).get_sheet_open(), "no file's name");
    assert_ne!(view(&app).get_sheet_error(), "");
    answer(&app, "Weddings");
    assert!(!view(&app).get_sheet_open());
    assert_eq!(view(&app).get_library(), "Weddings");
    assert_eq!(view(&app).get_none_text(), "This library has no keywords.");

    view(&app).invoke_command("keyword".into());
    answer(&app, "Party/First dance");
    assert_eq!(tree_of(&app), ["Party 0", "  First dance 0"]);
    view(&app).invoke_new_keyword("Party".into());
    answer(&app, "first DANCE");
    assert!(view(&app).get_sheet_open(), "there already");
    answer(&app, "Speeches");
    assert_eq!(
        tree_of(&app),
        ["Party 0", "  First dance 0", "  Speeches 0"]
    );
    assert_eq!(completions(&state.borrow(), "fir"), ["Party/First dance"]);

    // From every keyword, one goes into it with what is under it.
    view(&app).invoke_library_picked(-1);
    assert_eq!(tree_of(&app), ["Ceremony 1", "dusk 1"]);
    assert!(completions(&state.borrow(), "fir").is_empty());
    view(&app).invoke_library_add("Ceremony".into(), "Weddings".into());
    view(&app).invoke_library_picked(0);
    view(&app).invoke_folded("Ceremony".into());
    assert!(tree_of(&app).contains(&"  Vows 1".to_string()));
    view(&app).invoke_library_remove("Ceremony".into());
    assert!(!tree_of(&app).iter().any(|r| r.contains("Vows")));
    assert_eq!(keywords_of(&state, 0), ["Ceremony/Vows", "dusk"]);

    // Picked at the next start, too.
    let (again, _state, _worker) = open(&[&[]], 1, Some(&dir));
    assert_eq!(view(&again).get_library(), "Weddings");

    let file = keywords::dir_beside(&dir.join("library.sqlite")).join("Weddings.txt");
    assert!(file.exists());
    view(&app).invoke_command("delete".into());
    view(&app).invoke_sheet_done();
    assert!(!file.exists());
    assert_eq!(view(&app).get_library(), "");
    assert_eq!(view(&app).get_libraries().row_count(), 0);
    assert_eq!(keywords_of(&state, 0), ["Ceremony/Vows", "dusk"]);
    testing::remove_dir_retry(&dir);
}

/// A list read from a file asks its name and is shown.
#[test]
fn a_list_is_imported_under_a_name() {
    let dir = testing::scratch_dir("keywords-import");
    let (app, state, _worker) = open(&[&[]], 1, Some(&dir));
    let file = dir.join("Birds.txt");
    std::fs::write(&file, "Birds\n\t[Waders]\n\t\t{Shorebirds}\n\tGulls\n").unwrap();
    imported(&state.borrow(), &app, Ok((keywords::import(&file), file)));
    assert_eq!(view(&app).get_sheet_name(), "Birds");
    view(&app).invoke_sheet_done();
    assert_eq!(view(&app).get_library(), "Birds");
    view(&app).invoke_folded("Birds".into());
    assert_eq!(tree_of(&app), ["Birds 0", "  Gulls 0", "  Waders 0"]);
    testing::remove_dir_retry(&dir);
}

/// A rename asks with its number of frames, and takes everything under
/// the keyword along: on the frames, in the libraries, and among the
/// recent. A new name another keyword has makes the two one, and says
/// so first.
#[test]
fn a_rename_asks_and_reaches_the_frames_and_the_lists() {
    let dir = testing::scratch_dir("keywords-rename");
    let (app, state, _worker) = open(
        &[
            &["Places/Edinbrugh/Leith", "dusk"],
            &["places/edinbrugh", "Places/Edinburgh"],
            &["dusk"],
        ],
        1,
        Some(&dir),
    );
    view(&app).invoke_command("new".into());
    answer(&app, "Trips");
    view(&app).invoke_command("keyword".into());
    answer(&app, "Places/Edinbrugh");
    view(&app).invoke_recent_pressed("dusk".into(), 2);
    app.invoke_keyword_added("Places/Edinbrugh/Leith".into());

    view(&app).invoke_rename("Places/Edinbrugh".into());
    assert_eq!(view(&app).get_sheet_name(), "Edinbrugh");
    answer(&app, "Edinburgh");
    assert!(view(&app).get_sheet_open(), "asked about");
    assert_eq!(
        view(&app).get_sheet_title(),
        "Rename Edinbrugh to Edinburgh on 2 frames?"
    );
    assert!(view(&app).get_sheet_note().contains("become one"));
    assert_eq!(keywords_of(&state, 0)[0], "Places/Edinbrugh/Leith");
    view(&app).invoke_sheet_done();
    assert_eq!(keywords_of(&state, 0), ["Places/Edinburgh/Leith"]);
    assert_eq!(keywords_of(&state, 1), ["Places/Edinburgh"]);
    assert_eq!(
        app.get_status(),
        "renamed Places/Edinbrugh to Places/Edinburgh on 2 frames"
    );
    assert_eq!(view(&app).get_recent().row_data(0).unwrap().name, "Leith");
    assert_eq!(
        view(&app).get_recent().row_data(0).unwrap().word,
        "Places/Edinburgh/Leith"
    );
    let library =
        keywords::load(&keywords::dir_beside(&dir.join("library.sqlite")), "Trips").unwrap();
    assert_eq!(library.paths().last().unwrap(), "Places/Edinburgh");
    testing::remove_dir_retry(&dir);
}

/// A row dropped on another goes under it; on itself or under itself,
/// or where it is already, nowhere.
#[test]
fn a_keyword_dropped_on_another_goes_under_it() {
    let (app, state, _worker) = open(&[&["Skye/Portree", "Scotland"]], 1, None);
    for onto in ["Skye", "Skye/Portree"] {
        view(&app).invoke_moved("Skye".into(), onto.into());
        assert!(!view(&app).get_sheet_open(), "{onto}");
    }
    view(&app).invoke_moved("Skye/Portree".into(), "Skye".into());
    assert!(!view(&app).get_sheet_open());
    view(&app).invoke_moved("Skye".into(), "Scotland".into());
    assert_eq!(
        view(&app).get_sheet_title(),
        "Move Skye to Scotland/Skye on 1 frame?"
    );
    view(&app).invoke_sheet_done();
    assert_eq!(
        keywords_of(&state, 0),
        ["Scotland/Skye/Portree", "Scotland"]
    );
    view(&app).invoke_moved("Scotland/Skye".into(), "".into());
    view(&app).invoke_sheet_done();
    assert_eq!(keywords_of(&state, 0), ["Skye/Portree", "Scotland"]);
}

/// Frames of folders not in hand are counted from the index, and a
/// rename reaches their sidecars on disk; the count stands before the
/// index has read them again. A frame gone from disk is counted out.
#[test]
fn a_rename_reaches_the_frames_not_in_hand() {
    use greycard_library::fixture::{R5, write_frame};
    let dir = testing::scratch_dir("keywords-elsewhere");
    let other = dir.join("other");
    std::fs::create_dir_all(&other).unwrap();
    let frame = |name: &str| other.join(name);
    for (i, name) in ["a.tif", "b.tif"].into_iter().enumerate() {
        write_frame(&frame(name), &R5, i as u16 + 1);
        let mut s = greycard_edit::Sidecar::default();
        s.meta.set_keywords(vec!["Alba/Skye".into(), "Alba".into()]);
        s.save(&frame(name)).unwrap();
    }
    let mut lib = greycard_library::Library::open_in_memory().unwrap();
    lib.index_folder(&other, &mut |_| {}).unwrap();
    std::fs::remove_file(frame("b.tif")).unwrap();

    let (app, state, _worker) = open(&[&["Alba"], &["dusk"]], 1, None);
    state.borrow_mut().views.index_reader = Some(lib);
    index_moved(&state, &app);
    assert_eq!(tree_of(&app), ["Alba 3", "dusk 1"]);
    view(&app).invoke_rename("Alba".into());
    answer(&app, "Scotland");
    assert_eq!(
        view(&app).get_sheet_title(),
        "Rename Alba to Scotland on 3 frames?"
    );
    view(&app).invoke_sheet_done();
    assert_eq!(keywords_of(&state, 0), ["Scotland"]);
    let read = greycard_edit::Sidecar::load_as_file(&frame("a.tif"))
        .unwrap()
        .unwrap();
    assert_eq!(read.meta.keywords, ["Scotland/Skye", "Scotland"]);
    assert_eq!(
        app.get_status(),
        "renamed Alba to Scotland on 2 frames; 1 is offline and keeps the old keyword"
    );
    assert_eq!(tree_of(&app)[0], "Alba 1");
    assert!(tree_of(&app).contains(&"Scotland 2".to_string()));
    drop(state);
    testing::remove_dir_retry(&dir);
}

/// Show frames is a pick in the filter's Keyword column, whatever the
/// keyword has in it.
#[test]
fn show_frames_filters_the_grid() {
    let (app, state, _worker) = open(
        &[&["Black and white/Grain"], &["dusk"], &["Black and white"]],
        1,
        None,
    );
    view(&app).invoke_show_frames("Black and white".into());
    let st = state.borrow();
    assert_eq!(st.views.filter.chosen(Facet::Keyword), ["black and white"]);
    assert_eq!(st.views.shown.len(), 2, "it and what is under it");
}

/// The Keyword column is a tree: a parent counts each frame under it
/// once, and one with a pick under it is open.
#[test]
fn the_filters_column_is_a_tree() {
    let (app, state, _worker) = open(
        &[
            &["Places/Scotland/Skye", "Places/Norway"],
            &["Places/Scotland", "dusk"],
        ],
        1,
        None,
    );
    let rows = |state: &Rc<Shared>| -> Vec<(String, i32, i32, bool)> {
        let row = crate::panel::filter_columns::column(&state.borrow(), Facet::Keyword, &[], 2);
        assert!(row.tree);
        (row.chips.iter().skip(1))
            .map(|c| (c.text.to_string(), c.depth, c.count, c.on))
            .collect()
    };
    let row = |name: &str, depth, count, on| (name.to_string(), depth, count, on);
    assert_eq!(
        rows(&state),
        [row("dusk", 0, 1, false), row("Places", 0, 2, false)]
    );
    view(&app).invoke_show_frames("Places/Scotland".into());
    assert_eq!(
        rows(&state),
        [
            row("dusk", 0, 1, false),
            row("Places", 0, 2, false),
            row("Norway", 1, 1, false),
            row("Scotland", 1, 2, true),
        ]
    );
}

/// A rename is followed by the filter on the bar and the ones kept.
#[test]
fn a_rename_reaches_the_filters() {
    use crate::filter::SavedBar;
    let (app, state, _worker) = open(&[&["Places/Skye"], &["dusk"]], 1, None);
    view(&app).invoke_show_frames("Places/Skye".into());
    {
        let mut st = state.borrow_mut();
        let saved = crate::filter::Saved::of(&st.views.filter);
        st.views.filter_saved.add("Skye", saved.clone());
        let smart = greycard_library::collections::Smart::new("Skye", saved, None);
        st.views.collections.smart.push(smart);
    }
    view(&app).invoke_rename("Places/Skye".into());
    answer(&app, "Raasay");
    view(&app).invoke_sheet_done();
    let st = state.borrow();
    let want = ["places/raasay"];
    assert_eq!(st.views.filter.chosen(Facet::Keyword), want);
    assert_eq!(st.views.shown.len(), 1, "still the frame it showed");
    assert_eq!(st.views.filter_saved.list[0].filter.facets["keyword"], want);
    assert_eq!(st.views.collections.smart[0].filter.facets["keyword"], want);
}

/// The rows are drawn and answer the pointer: a press on a parent
/// unfolds it, one on its box takes the keyword, and a row dragged
/// onto another asks to move it.
#[test]
fn the_rows_answer_the_pointer() {
    use i_slint_backend_testing::ElementHandle;
    use slint::platform::{PointerEventButton, WindowEvent};
    let (app, state, _worker) = open(&[&["Places/Skye"], &["dusk"]], 1, None);
    app.set_panel_tab("Info".into());
    app.set_collapsed_metadata(true);
    settle(&app);
    let row = |path: &str| -> slint::LogicalPosition {
        let e = ElementHandle::find_by_element_id(&app, "KeywordLibrarySection::line")
            .find(|e| e.accessible_id().as_deref() == Some(path))
            .unwrap_or_else(|| panic!("no row {path}"));
        let (at, size) = (e.absolute_position(), e.size());
        slint::LogicalPosition::new(at.x + size.width * 0.6, at.y + size.height / 2.0)
    };
    let send = |event| app.window().dispatch_event(event);
    let button = PointerEventButton::Left;
    let press = |position| {
        send(WindowEvent::PointerMoved { position });
        send(WindowEvent::PointerPressed { position, button });
    };
    let release = |position| send(WindowEvent::PointerReleased { position, button });
    let places = row("Places");
    press(places);
    release(places);
    settle(&app);
    assert_eq!(tree_of(&app), ["dusk 1", "Places 1", "  Skye 1"]);

    let (from, to) = (row("dusk"), row("Places/Skye"));
    press(from);
    send(WindowEvent::PointerMoved { position: to });
    release(to);
    settle(&app);
    assert_eq!(
        view(&app).get_sheet_title(),
        "Move dusk to Places/Skye/dusk on 1 frame?"
    );
    view(&app).set_sheet_open(false);
    assert_eq!(keywords_of(&state, 1), ["dusk"]);
}
