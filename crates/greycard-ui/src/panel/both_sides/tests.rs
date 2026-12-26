//! The five questions of docs/notes/custom-workspaces.md ("Drawing it
//! in Slint"), each asked of the window with the prototype on. The
//! areas' panes are found in the window's own order: the right side's
//! pinned and scrolling (the main one), then the left side's.

use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

use super::*;
use crate::panel::edit::read_edit;
use crate::testing::{click, press, settle, window};
use crate::{Shared, Typing};

const RIGHT_PINNED_PANE: usize = 0;
const MAIN_PANE: usize = 1;
const LEFT_PINNED_PANE: usize = 2;
const LEFT_PANE: usize = 3;

/// The window on Develop with the prototype on, every section folded.
fn both(height: f32) -> (App, Rc<Shared>, Rc<crate::worker::Worker>) {
    let app = window(1);
    app.window()
        .set_size(slint::LogicalSize::new(1500.0, height));
    let (state, worker) = crate::testing::state_for(&app, Vec::new());
    crate::panel::order::install(&app);
    for (_, _, set) in crate::panel::edit::FOLDS {
        set(&app, true);
    }
    turn_on(&app);
    settled(&app);
    (app, state, worker)
}

fn settled(app: &App) {
    for _ in 0..6 {
        settle(app);
    }
}

fn all(app: &App, id: &str) -> Vec<ElementHandle> {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(0.0, 0.0),
    });
    ElementHandle::find_by_element_id(app, id).collect()
}

fn panes(app: &App) -> Vec<ElementHandle> {
    all(app, "App::panel-view")
}

/// The sections of the type `section` (as `LightSection`) in a pane.
fn in_pane(app: &App, pane: usize, section: &str) -> Vec<ElementHandle> {
    panes(app)[pane]
        .query_descendants()
        .match_id(format!("{section}::root"))
        .find_all()
}

fn the(app: &App, pane: usize, section: &str) -> ElementHandle {
    in_pane(app, pane, section)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no {section} in pane {pane}"))
}

fn middle(e: &ElementHandle) -> (f32, f32) {
    let (at, size) = (e.absolute_position(), e.size());
    (at.x + size.width / 2.0, at.y + size.height / 2.0)
}

fn part(e: &ElementHandle, id: &str) -> ElementHandle {
    e.query_descendants()
        .match_id(id)
        .find_first()
        .unwrap_or_else(|| panic!("no {id}"))
}

/// How far each pane is scrolled: its sections' top against its own.
fn scrolls(app: &App) -> Vec<f32> {
    let sections = all(app, "App::panel-sections");
    panes(app)
        .iter()
        .zip(&sections)
        .map(|(p, s)| (s.absolute_position().y - p.absolute_position().y).round())
        .collect()
}

/// A point `along` the track of the slider `id` (as
/// `LightSection::exposure`) in a pane, from 0 at its left end to 1.
fn on_track(app: &App, pane: usize, id: &str, along: f32) -> (f32, f32) {
    let slider = part(&panes(app)[pane], id);
    let field = part(&slider, "EditSlider::field");
    let (at, size) = (slider.absolute_position(), slider.size());
    let from = at.x + app.global::<crate::LabelColumn>().get_width();
    let to = field.absolute_position().x - 8.0;
    (from + (to - from) * along, at.y + size.height / 2.0)
}

fn pointer(app: &App, event: &str, (x, y): (f32, f32)) {
    let position = slint::LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    app.window().dispatch_event(match event {
        "down" => WindowEvent::PointerPressed { position, button },
        "up" => WindowEvent::PointerReleased { position, button },
        _ => WindowEvent::PointerMoved { position },
    });
}

/// A notch of the wheel down, over the middle of a pane.
fn wheel(app: &App, pane: usize) {
    let (x, y) = middle(&panes(app)[pane]);
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: slint::LogicalPosition::new(x, y),
        delta_x: 0.0,
        delta_y: -60.0,
    });
    settled(app);
}

fn drag_through(app: &App, from: (f32, f32), path: &[(f32, f32)]) {
    pointer(app, "move", from);
    pointer(app, "down", from);
    for &p in path {
        pointer(app, "move", p);
        slint::platform::update_timers_and_animations();
    }
    pointer(app, "up", *path.last().unwrap());
    settled(app);
}

/// Off, which is how every other test runs, the window is given
/// nothing: one pane, one stack, and the left pane in its place.
#[test]
fn off_the_window_has_its_one_panel() {
    let app = window(1);
    settled(&app);
    assert!(!app.get_both_sides());
    assert_eq!(panes(&app).len(), 1);
    assert_eq!(all(&app, "App::develop-stack").len(), 1);
    assert!(!moved("develop", 0, 2), "a move is the built-in view's");
}

/// Question 1. The one block draws four areas: each section once, in
/// the area that lists it, the left side's where the left pane was and
/// a side's pinned area over its scrolling one.
#[test]
fn the_one_block_is_drawn_in_four_areas() {
    let (app, _state, _worker) = both(900.0);
    assert_eq!(app.get_workspace(), "develop");
    let panes = panes(&app);
    assert_eq!(panes.len(), 4);
    assert_eq!(all(&app, "App::develop-stack").len(), 4);
    let held = |pane: usize, section: &str| in_pane(&app, pane, section).len();
    for (section, pane) in [
        ("CurvesSection", RIGHT_PINNED_PANE),
        ("WhiteBalanceSection", LEFT_PINNED_PANE),
        ("LightSection", LEFT_PANE),
        ("ColorSection", LEFT_PANE),
        ("MixerSection", LEFT_PANE),
        ("VignetteSection", LEFT_PANE),
        ("LookSection", MAIN_PANE),
        ("DetailSection", MAIN_PANE),
    ] {
        for at in 0..4 {
            assert_eq!(
                held(at, section),
                usize::from(at == pane),
                "{section} in pane {at}"
            );
        }
    }
    let rect = |i: usize| (panes[i].absolute_position(), panes[i].size());
    let (right_pinned, main) = (rect(RIGHT_PINNED_PANE), rect(MAIN_PANE));
    let (left_pinned, left) = (rect(LEFT_PINNED_PANE), rect(LEFT_PANE));
    // The left side's, at the window's left, as wide as the left pane.
    assert!(
        left.0.x < 100.0 && left.0.x + left.1.width < 500.0,
        "{left:?}"
    );
    assert_eq!(left.0.x, left_pinned.0.x);
    assert!(main.0.x > 1000.0, "{main:?}");
    assert_eq!(main.0.x, right_pinned.0.x);
    // Pinned over scrolling, meeting it, and no taller than what it holds.
    for (pinned, under) in [(left_pinned, left), (right_pinned, main)] {
        assert!(
            pinned.1.height > 10.0 && pinned.1.height < 200.0,
            "{pinned:?}"
        );
        assert!((pinned.0.y + pinned.1.height - under.0.y).abs() < 1.0);
        assert!(under.1.height > 300.0, "{under:?}");
    }
    // A tab on the right is the main area's alone.
    app.set_panel_tab("Effects".into());
    settled(&app);
    assert_eq!(held(MAIN_PANE, "BloomSection"), 1);
    assert_eq!(
        held(MAIN_PANE, "VignetteSection"),
        0,
        "the left side has it"
    );
    assert_eq!(held(LEFT_PANE, "VignetteSection"), 1);
    assert_eq!(held(LEFT_PANE, "LightSection"), 1);
}

/// Question 1's other half, a measurement and no test: how long a
/// change of tab takes with the prototype off and on. Run by hand,
/// `cargo test -p greycard-ui -- --ignored --nocapture tab_switch`.
#[test]
#[ignore = "a measurement, printed"]
fn tab_switch_takes() {
    let time = |app: &App| {
        let mut took = Vec::new();
        for _ in 0..5 {
            for tab in ["Effects", "Develop"] {
                let start = std::time::Instant::now();
                app.set_panel_tab(tab.into());
                settle(app);
                took.push(start.elapsed().as_secs_f64() * 1000.0);
            }
        }
        took.sort_by(|a, b| a.total_cmp(b));
        took[took.len() / 2]
    };
    let off = {
        let app = window(1);
        app.window()
            .set_size(slint::LogicalSize::new(1500.0, 900.0));
        settled(&app);
        time(&app)
    };
    let (app, _state, _worker) = both(900.0);
    let on = time(&app);
    println!("a change of tab, median of ten: off {off:.1} ms, on {on:.1} ms");
}

/// Question 2. A section moved to another area is made anew there, and
/// no other section is. What the window holds for it stays (its fold,
/// the dropper in hand); what the section held itself is gone, and a
/// field open in it is left open with nobody to close it.
#[test]
fn a_section_moved_between_areas_is_made_anew_with_what_the_window_holds() {
    let (app, _state, _worker) = both(900.0);
    app.set_collapsed_light(false);
    app.set_collapsed_wb(false);
    settled(&app);
    let light = the(&app, LEFT_PANE, "LightSection");
    let color = the(&app, LEFT_PANE, "ColorSection");
    let look = the(&app, MAIN_PANE, "LookSection");
    let curves = the(&app, RIGHT_PINNED_PANE, "CurvesSection");
    // A field of Light's open for typing.
    let field = part(&part(&light, "LightSection::exposure"), "EditSlider::field");
    let (x, y) = middle(&field);
    click(&app, x, y);
    settled(&app);
    assert!(app.global::<Typing>().get_editing(), "the field is open");

    move_to(&app, "light", RIGHT_PINNED);
    settled(&app);
    assert_eq!(sections(LEFT), ["color", "mixer", "vignette"]);
    assert_eq!(sections(RIGHT_PINNED), ["curves", "light"]);
    assert!(!light.is_valid(), "made anew");
    assert!(
        color.is_valid() && look.is_valid() && curves.is_valid(),
        "and only it"
    );
    let light = the(&app, RIGHT_PINNED_PANE, "LightSection");
    assert_eq!(in_pane(&app, LEFT_PANE, "LightSection").len(), 0);
    // Its fold is the window's: open still, its sliders built.
    assert!(!app.get_collapsed_light());
    part(&light, "LightSection::exposure");
    // The open field went with the section and said nothing.
    assert!(
        app.global::<Typing>().get_editing(),
        "the window still believes a field is open"
    );

    // The white balance dropper in hand is the window's too.
    app.set_picking("white".into());
    move_to(&app, "white-balance", LEFT);
    settled(&app);
    assert_eq!(app.get_picking(), "white", "the dropper is still in hand");
    assert_eq!(in_pane(&app, LEFT_PANE, "WhiteBalanceSection").len(), 1);
    // Back to its tab: the main area draws it again.
    move_to(&app, "white-balance", "main");
    settled(&app);
    assert_eq!(in_pane(&app, MAIN_PANE, "WhiteBalanceSection").len(), 1);
    assert_eq!(in_pane(&app, LEFT_PANE, "WhiteBalanceSection").len(), 0);
}

/// Question 3. A heading is dragged within its own area, and a drag
/// into another area drops nothing: each stack knows only its own
/// slots, and the pointer past its side is nowhere.
#[test]
fn a_heading_is_dragged_within_its_area_and_not_into_another() {
    let (app, _state, _worker) = both(900.0);
    let header = |pane: usize, section: &str| {
        middle(&part(&the(&app, pane, section), "Section::title-words"))
    };
    let light = header(LEFT_PANE, "LightSection");
    let mixer = header(LEFT_PANE, "MixerSection");
    let vignette = header(LEFT_PANE, "VignetteSection");
    // Within the left area: LIGHT to between COLOR MIXER and VIGNETTE.
    let between = (light.0, (mixer.1 + vignette.1) / 2.0);
    drag_through(&app, light, &[(light.0, light.1 + 12.0), between]);
    assert_eq!(sections(LEFT), ["color", "mixer", "light", "vignette"]);

    // Into the right side's pinned area, under CURVES.
    let light = header(LEFT_PANE, "LightSection");
    let curves = header(RIGHT_PINNED_PANE, "CurvesSection");
    let under = (curves.0, curves.1 + 14.0);
    drag_through(
        &app,
        light,
        &[(light.0, light.1 + 12.0), (700.0, light.1), under],
    );
    assert_eq!(sections(LEFT), ["color", "mixer", "light", "vignette"]);
    assert_eq!(sections(RIGHT_PINNED), ["curves"]);
    // Up into the pinned area of its own side, over WHITE BALANCE: the
    // pointer is within its stack's sides and above its first slot, so
    // the drop is the top of its own list, not the pinned one.
    let wb = header(LEFT_PINNED_PANE, "WhiteBalanceSection");
    drag_through(
        &app,
        light,
        &[(light.0, light.1 - 12.0), (wb.0, wb.1 - 8.0)],
    );
    assert_eq!(sections(LEFT), ["light", "color", "mixer", "vignette"]);
    assert_eq!(sections(LEFT_PINNED), ["white-balance"]);
}

/// Question 4, the keys. A slider reached by a key is brought into view
/// by the pane it is in, and no other pane moves.
#[test]
fn a_slider_reached_by_key_scrolls_its_own_area() {
    // Short, so the left side's scrolling area has more than it shows.
    let (app, _state, _worker) = both(560.0);
    app.set_collapsed_light(false);
    app.set_collapsed_color(false);
    settled(&app);
    assert_eq!(scrolls(&app), [0.0, 0.0, 0.0, 0.0]);
    // Light's first slider takes the keys, and a period goes slider to
    // slider past the pane's foot.
    let (x, y) = on_track(&app, LEFT_PANE, "LightSection::exposure", 0.5);
    click(&app, x, y);
    for _ in 0..14 {
        press(&app, ".");
        settled(&app);
    }
    let after = scrolls(&app);
    assert!(
        after[LEFT_PANE] < -40.0,
        "the left area followed: {after:?}"
    );
    assert_eq!(after[MAIN_PANE], 0.0, "{after:?}");
    assert_eq!(after[RIGHT_PINNED_PANE], 0.0, "{after:?}");
    assert_eq!(after[LEFT_PINNED_PANE], 0.0, "{after:?}");
    assert_eq!(
        app.get_panel_scroll(),
        0.0,
        "the main area's scroll is the window's"
    );

    // The main area's own, and the window's `panel-scroll` with it:
    // Light and Color given back to the tab, under its first headings,
    // in a window tall enough to give it room under the panel's head.
    app.window()
        .set_size(slint::LogicalSize::new(1500.0, 900.0));
    move_to(&app, "light", "main");
    move_to(&app, "color", "main");
    settled(&app);
    let after = scrolls(&app);
    assert_eq!(after[MAIN_PANE], 0.0, "{after:?}");
    // Set from Rust, as the tests' helpers and a change of tab do, it
    // is the main area's at once and no other's.
    app.set_panel_scroll(-20.0);
    assert_eq!(scrolls(&app)[MAIN_PANE], -20.0);
    assert_eq!(scrolls(&app)[LEFT_PANE], after[LEFT_PANE]);
    app.set_panel_scroll(0.0);
    let (x, y) = on_track(&app, MAIN_PANE, "LightSection::exposure", 0.5);
    click(&app, x, y);
    for _ in 0..14 {
        press(&app, ".");
        settled(&app);
    }
    let last = scrolls(&app);
    assert!(last[MAIN_PANE] < -40.0, "the main area followed: {last:?}");
    assert_eq!(last[MAIN_PANE], app.get_panel_scroll().round());
    assert_eq!(last[LEFT_PANE], after[LEFT_PANE], "{last:?}");
    assert_eq!(last[RIGHT_PINNED_PANE], 0.0, "{last:?}");
}

/// Question 4, the folds. Under One section open at a time, a section
/// opened by its header is brought into view by its own pane alone.
#[test]
fn a_section_opened_alone_is_brought_into_view_by_its_own_area() {
    let (app, _state, _worker) = both(560.0);
    app.set_one_section(true);
    app.set_collapsed_light(false);
    settled(&app);
    // COLOR MIXER is under the pane's foot, below the open LIGHT: the wheel
    // brings its header in, and the main area's as far down as its own.
    for _ in 0..20 {
        if !in_pane(&app, LEFT_PANE, "MixerSection").is_empty() {
            break;
        }
        wheel(&app, LEFT_PANE);
    }
    wheel(&app, LEFT_PANE);
    wheel(&app, MAIN_PANE);
    let before = scrolls(&app);
    assert!(
        before[LEFT_PANE] < 0.0 && before[MAIN_PANE] < 0.0,
        "{before:?}"
    );
    assert_eq!(
        before[MAIN_PANE],
        app.get_panel_scroll().round(),
        "the wheel's, kept by the window"
    );
    let row = part(&the(&app, LEFT_PANE, "MixerSection"), "Section::row");
    let (x, y) = middle(&row);
    click(&app, x, y);
    settled(&app);
    assert!(!app.get_collapsed_mixer() && app.get_collapsed_light());
    let pane = &panes(&app)[LEFT_PANE];
    let (top, foot) = (
        pane.absolute_position().y,
        pane.absolute_position().y + pane.size().height,
    );
    let row = part(&the(&app, LEFT_PANE, "MixerSection"), "Section::row");
    let at = row.absolute_position().y;
    assert!(
        at >= top && at + row.size().height <= foot,
        "COLOR MIXER's header at {at}, its pane {top}..{foot}"
    );
    let now = scrolls(&app);
    assert_ne!(
        now[LEFT_PANE], before[LEFT_PANE],
        "the left area moved: {now:?}"
    );
    assert_eq!(now[MAIN_PANE], before[MAIN_PANE], "{now:?}");
    assert_eq!(now[RIGHT_PINNED_PANE], 0.0, "{now:?}");
    assert_eq!(now[LEFT_PINNED_PANE], 0.0, "{now:?}");
}

/// Question 5. A mask chosen on the right and Edit's sections open on
/// the left: Light is drawn twice, the mask's and Edit's, over the one
/// set of controls. Moved on the left it changes the mask, as the
/// note feared, and the photo's own edit stays as it was. A section a
/// mask does not share (the vignette, the photo's white balance) still
/// edits the photo.
#[test]
fn with_a_mask_chosen_the_other_sides_light_edits_the_mask_and_the_photos_stays() {
    let (app, state, _worker) = both(900.0);
    app.set_panel_tab("Masks".into());
    app.invoke_new_mask();
    app.invoke_target_changed(1);
    app.set_collapsed_light(false);
    app.set_collapsed_vignette(false);
    app.set_collapsed_wb(false);
    settled(&app);
    assert_eq!(
        in_pane(&app, MAIN_PANE, "LightSection").len(),
        1,
        "the mask's"
    );
    assert_eq!(in_pane(&app, LEFT_PANE, "LightSection").len(), 1, "Edit's");
    let edit = || {
        let st = state.borrow();
        read_edit(&app, &st.develop.edit, st.develop.target)
    };
    let without_masks = |e: &greycard_edit::Edit| {
        let mut e = e.clone();
        e.adjustments.clear();
        e
    };
    let before = edit();
    assert_eq!(before.adjustments.len(), 1);

    // Edit's Exposure, on the left, moved by its own slider.
    let (x, y) = on_track(&app, LEFT_PANE, "LightSection::exposure", 0.8);
    click(&app, x, y);
    settled(&app);
    assert!(
        app.get_exposure() > 0.2,
        "the slider moved: {}",
        app.get_exposure()
    );
    let after = edit();
    assert_eq!(
        without_masks(&after),
        without_masks(&before),
        "the photo's own edit"
    );
    assert_eq!(after.target_look(None), before.target_look(None));
    assert_ne!(
        after.adjustments[0].look, before.adjustments[0].look,
        "the mask took Edit's Exposure"
    );
    // What the window keeps, not only what the panel reads.
    let kept = state.borrow().develop.edit.clone();
    assert_eq!(
        without_masks(&kept),
        without_masks(&before),
        "the edit kept"
    );

    // The vignette is the photo's alone: moved on the left, it edits
    // the photo and leaves the mask.
    let (x, y) = on_track(&app, LEFT_PANE, "VignetteSection::amount", 0.2);
    click(&app, x, y);
    settled(&app);
    let last = edit();
    assert_ne!(last.vignette, after.vignette);
    assert_eq!(last.adjustments, after.adjustments);
    assert_eq!(last.target_look(None), before.target_look(None));
}

/// The window drawn off and on, for the pull request: no test. Run by
/// hand, `GREYCARD_BOTH_SIDES_SHOTS=<dir> cargo test -p greycard-ui --
/// --ignored the_window_drawn`.
#[test]
#[ignore = "writes screenshots"]
fn the_window_drawn_off_and_on() {
    let Some(dir) = std::env::var_os("GREYCARD_BOTH_SIDES_SHOTS").map(std::path::PathBuf::from)
    else {
        return;
    };
    crate::testing::drawing_backend();
    let shot = |app: &App, name: &str| {
        settled(app);
        let pixels = app.window().take_snapshot().expect("the window draws");
        image::RgbaImage::from_raw(pixels.width(), pixels.height(), pixels.as_bytes().to_vec())
            .expect("the snapshot's size")
            .save(dir.join(name))
            .expect("the screenshot is written");
    };
    let open = |app: &App| {
        for (_, _, set) in crate::panel::edit::FOLDS {
            set(app, true);
        }
        app.set_collapsed_light(false);
        app.set_collapsed_wb(false);
        app.set_collapsed_curves(false);
    };
    {
        let app = window(3);
        app.window()
            .set_size(slint::LogicalSize::new(1500.0, 900.0));
        let (_state, _worker) = crate::testing::state_for(&app, Vec::new());
        open(&app);
        shot(&app, "off-edit.png");
        app.set_panel_tab("Masks".into());
        app.invoke_new_mask();
        app.invoke_target_changed(1);
        shot(&app, "off-masks.png");
    }
    let (app, _state, _worker) = both(900.0);
    open(&app);
    shot(&app, "on-edit.png");
    app.set_panel_tab("Effects".into());
    shot(&app, "on-effects.png");
    app.set_panel_tab("Masks".into());
    app.invoke_new_mask();
    app.invoke_target_changed(1);
    shot(&app, "on-masks.png");
}

/// Why a section is to be drawn once. Color Grading tells the window
/// how big its wheels are drawn, and the window draws their pictures at
/// that size: with a mask chosen, the mask's on the right and Edit's on
/// the left are two sections of two widths writing the one value.
#[test]
fn two_color_gradings_write_the_one_wheel_size() {
    let (app, _state, _worker) = both(900.0);
    move_to(&app, "grading", LEFT);
    app.set_panel_tab("Masks".into());
    app.invoke_new_mask();
    app.invoke_target_changed(1);
    app.set_collapsed_grading(false);
    settled(&app);
    assert_eq!(in_pane(&app, LEFT_PANE, "GradingSection").len(), 1);
    assert_eq!(in_pane(&app, MAIN_PANE, "GradingSection").len(), 1);
    let width = |pane: usize| the(&app, pane, "GradingSection").size().width;
    assert_ne!(width(LEFT_PANE), width(MAIN_PANE));
    // One of the two has its wheels drawn at the other's size. The
    // software renderer the tests draw with goes further and panics on
    // this window (`Window::take_snapshot`, a rounded clip's rectangle).
    assert!(app.get_grade_small_px() > 0.0);
}
