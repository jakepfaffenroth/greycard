use super::*;

fn names_of(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

fn tab(id: &str, sections: &[&str]) -> CustomTab {
    CustomTab {
        id: id.to_string(),
        name: "Mine".to_string(),
        icon: String::new(),
        sections: names_of(sections),
        key: String::new(),
    }
}

fn with_custom(tabs: Vec<CustomTab>) -> Layout {
    Layout {
        custom: tabs,
        ..Layout::default()
    }
}

fn ids(layout: &Layout) -> Vec<String> {
    layout.custom.iter().map(|t| t.id.clone()).collect()
}

fn sections_of(layout: &Layout, id: &str) -> Vec<String> {
    layout.custom(id).unwrap().sections.clone()
}

/// Edit's sections, in their first order, less `hidden`.
fn develop_less(hidden: &[&str]) -> Vec<String> {
    SECTIONS
        .iter()
        .filter(|s| s.view == "develop" && !hidden.contains(&s.id))
        .map(|s| s.id.to_string())
        .collect()
}

// tidy

#[test]
fn tidy_keeps_a_hidden_section_of_its_own_view_once() {
    let mut layout = Layout::default();
    layout.hidden_sections.insert(
        "develop".into(),
        names_of(&["look", "gone", "look", "vignette", "light"]),
    );

    layout.tidy();

    assert_eq!(
        layout.hidden_sections.get("develop"),
        Some(&names_of(&["look", "light"]))
    );
}

#[test]
fn tidy_drops_a_view_whose_sections_cannot_be_hidden() {
    let mut layout = Layout::default();
    layout
        .hidden_sections
        .insert("crop".into(), names_of(&["crop"]));
    layout
        .hidden_sections
        .insert("film".into(), names_of(&["film"]));
    layout
        .hidden_sections
        .insert("effects".into(), names_of(&["grain"]));

    layout.tidy();

    assert_eq!(layout.hidden_sections.len(), 1);
    assert_eq!(
        layout.hidden_sections.get("effects"),
        Some(&names_of(&["grain"]))
    );
}

#[test]
fn tidy_drops_a_view_left_with_no_hidden_section() {
    let mut layout = Layout::default();
    layout.hidden_sections.insert("develop".into(), Vec::new());
    layout
        .hidden_sections
        .insert("effects".into(), names_of(&["gone"]));

    layout.tidy();

    assert!(layout.hidden_sections.is_empty());
}

#[test]
fn tidy_keeps_a_hideable_tab_once_edit_among_them() {
    let mut layout = Layout {
        hidden_tabs: names_of(&["crop", "edit", "nowhere", "crop", "film", "custom-1"]),
        ..Layout::default()
    };

    layout.tidy();

    assert_eq!(
        layout.hidden_tabs,
        names_of(&["crop", "edit", "film", FAVORITES])
    );
}

#[test]
fn tidy_brings_edit_back_when_no_tab_is_on_show() {
    let mut hidden = names_of(FIRST);
    hidden.push(FAVORITES.into());
    let mut layout = Layout {
        hidden_tabs: hidden,
        ..Layout::default()
    };

    layout.tidy();

    assert!(layout.tab_shown("edit"));
    assert_eq!(layout.strip(), names_of(&["edit"]));
}

#[test]
fn tidy_gives_a_custom_tab_with_a_bad_or_taken_id_a_fresh_one() {
    let mut layout = with_custom(vec![
        tab("custom-1", &[]),
        tab("x", &[]),
        tab("custom-1", &[]),
        tab("", &[]),
    ]);

    layout.tidy();

    // Favorites, every user's, first.
    assert_eq!(
        ids(&layout),
        names_of(&["favorites", "custom-1", "custom-2", "custom-3", "custom-4"])
    );
}

#[test]
fn tidy_keeps_a_custom_tabs_known_sections_once_in_its_order() {
    let mut layout = with_custom(vec![tab(
        "custom-1",
        &[
            "vignette", "gone", "look", "vignette", "crop", "film", "mask",
        ],
    )]);

    layout.tidy();

    assert_eq!(
        sections_of(&layout, "custom-1"),
        names_of(&["vignette", "look", "film"])
    );
}

#[test]
fn a_tidy_layout_is_left_as_it_is() {
    let mut layout = with_custom(vec![
        favorites(names_of(&["grain"])),
        tab("custom-2", &["light", "grain"]),
    ]);
    layout
        .hidden_sections
        .insert("develop".into(), names_of(&["demosaic"]));
    layout.hidden_tabs = names_of(&["remove"]);
    let before = layout.clone();

    layout.tidy();

    assert_eq!(layout, before);
}

// A built-in tab's sections

#[test]
fn every_section_is_shown_until_hidden() {
    let layout = Layout::default();

    assert!(SECTIONS.iter().all(|s| layout.section_shown(s.view, s.id)));
}

#[test]
fn a_section_hidden_on_edit_is_hidden_in_the_develop_view_and_shown_again() {
    let mut layout = Layout::default();

    assert!(layout.set_section("edit", "light", false));
    assert!(!layout.section_shown("develop", "light"));
    assert!(layout.section_shown("develop", "color"));
    assert!(layout.section_shown("effects", "light"));

    assert!(layout.set_section("edit", "light", true));
    assert!(layout.section_shown("develop", "light"));
}

#[test]
fn a_section_hidden_on_effects_is_hidden_in_the_effects_view() {
    let mut layout = Layout::default();

    assert!(layout.set_section("effects", "grain", false));

    assert!(!layout.section_shown("effects", "grain"));
    assert_eq!(
        layout.hidden_sections.get("effects"),
        Some(&names_of(&["grain"]))
    );
    // The mask's grain, in the develop view, is another section.
    assert!(layout.section_shown("develop", "grain"));
}

#[test]
fn hiding_or_showing_a_section_already_so_changes_nothing() {
    let mut layout = Layout::default();

    assert!(!layout.set_section("edit", "light", true));
    assert!(layout.set_section("edit", "light", false));
    assert!(!layout.set_section("edit", "light", false));
    assert_eq!(
        layout.hidden_sections.get("develop"),
        Some(&names_of(&["light"]))
    );
}

#[test]
fn a_built_in_tab_refuses_a_section_of_another_view() {
    let mut layout = Layout::default();

    assert!(!layout.set_section("edit", "vignette", false));
    assert!(!layout.set_section("effects", "light", false));
    assert!(!layout.set_section("edit", "gone", false));
    assert!(layout.hidden_sections.is_empty());
}

#[test]
fn a_tab_whose_sections_cannot_be_hidden_refuses_them() {
    let mut layout = Layout::default();

    assert!(!layout.set_section("crop", "crop", false));
    assert!(!layout.set_section("film", "film", false));
    assert!(!layout.set_section("custom-1", "light", true));
    assert_eq!(layout, Layout::default());
}

#[test]
fn the_last_section_shown_again_takes_its_view_out_of_the_map() {
    let mut layout = Layout::default();
    layout.set_section("edit", "light", false);
    layout.set_section("edit", "color", false);

    layout.set_section("edit", "light", true);
    assert_eq!(
        layout.hidden_sections.get("develop"),
        Some(&names_of(&["color"]))
    );
    layout.set_section("edit", "color", true);

    assert!(!layout.hidden_sections.contains_key("develop"));
}

// A custom tab's sections

#[test]
fn a_section_put_on_a_custom_tab_goes_at_its_end() {
    let mut layout = with_custom(vec![tab("custom-1", &["light", "color"])]);

    assert!(layout.set_section("custom-1", "vignette", true));
    assert!(layout.set_section("custom-1", "film", true));

    assert_eq!(
        sections_of(&layout, "custom-1"),
        names_of(&["light", "color", "vignette", "film"])
    );
}

#[test]
fn a_section_taken_off_a_custom_tab_leaves_the_rest_in_order() {
    let mut layout = with_custom(vec![tab("custom-1", &["light", "color", "curves"])]);

    assert!(layout.set_section("custom-1", "color", false));

    assert_eq!(
        sections_of(&layout, "custom-1"),
        names_of(&["light", "curves"])
    );
}

#[test]
fn a_custom_tab_refuses_an_unknown_section_and_a_change_to_nothing() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);

    assert!(!layout.set_section("custom-1", "gone", true));
    assert!(!layout.set_section("custom-1", "crop", true));
    assert!(!layout.set_section("custom-1", "mask", true));
    assert!(!layout.set_section("custom-1", "light", true));
    assert!(!layout.set_section("custom-1", "color", false));

    assert_eq!(sections_of(&layout, "custom-1"), names_of(&["light"]));
}

#[test]
fn a_custom_tabs_sections_leave_the_built_in_tabs_alone() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);

    layout.set_section("custom-1", "light", false);

    assert!(layout.hidden_sections.is_empty());
    assert!(layout.section_shown("develop", "light"));
}

// Built-in tabs on the strip

#[test]
fn a_built_in_tab_is_hidden_from_the_strip_and_shown_again() {
    let mut layout = Layout::default();

    for id in ["crop", "masks", "remove", "effects", "film"] {
        assert!(layout.set_tab_shown(id, false), "{id}");
        assert!(!layout.tab_shown(id), "{id}");
    }
    assert!(layout.set_tab_shown("masks", true));

    assert!(layout.tab_shown("masks"));
    assert_eq!(
        layout.hidden_tabs,
        names_of(&["crop", "remove", "effects", "film"])
    );
}

#[test]
fn an_unknown_or_custom_tab_cannot_be_hidden() {
    let mut layout = with_custom(vec![tab("custom-1", &[])]);

    assert!(!layout.set_tab_shown("nowhere", false));
    assert!(!layout.set_tab_shown("custom-1", false));

    assert!(layout.hidden_tabs.is_empty());
}

#[test]
fn edit_hides_and_the_panel_falls_back_to_the_first_tab_on_show() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    assert!(layout.move_tab(6, 0));

    assert!(layout.set_tab_shown("edit", false));

    assert!(!layout.strip().contains(&"edit".to_string()));
    assert_eq!(layout.fallback(), "custom-1");
}

#[test]
fn the_last_tab_on_show_cannot_be_hidden() {
    let mut layout = Layout::default();
    for id in ["crop", "masks", "remove", "effects", "film"] {
        assert!(layout.set_tab_shown(id, false));
    }

    assert!(!layout.set_tab_shown("edit", false));
    assert_eq!(layout.strip(), names_of(&["edit"]));
}

#[test]
fn removing_the_last_custom_tab_with_every_built_in_hidden_brings_edit_back() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    for id in FIRST {
        layout.set_tab_shown(id, false);
    }
    assert!(!layout.tab_shown("edit"));

    assert!(layout.remove("custom-1"));

    assert!(layout.tab_shown("edit"));
}

#[test]
fn hiding_or_showing_a_tab_already_so_changes_nothing() {
    let mut layout = Layout::default();

    assert!(!layout.set_tab_shown("crop", true));
    assert!(layout.set_tab_shown("crop", false));
    assert!(!layout.set_tab_shown("crop", false));

    assert_eq!(layout.hidden_tabs, names_of(&["crop"]));
}

// New custom tabs

#[test]
fn new_custom_tabs_take_the_lowest_free_number() {
    let mut layout = Layout::default();

    assert_eq!(layout.add("A".into()), "custom-1");
    assert_eq!(layout.add("B".into()), "custom-2");
    layout.custom.retain(|t| t.id != "custom-1");

    assert_eq!(layout.add("C".into()), "custom-1");
    assert_eq!(layout.add("D".into()), "custom-3");
    assert_eq!(
        ids(&layout),
        names_of(&["custom-2", "custom-1", "custom-3"])
    );
}

#[test]
fn a_new_custom_tab_holds_edits_sections_on_show() {
    let mut layout = Layout::default();
    layout.set_section("edit", "look", false);
    layout.set_section("edit", "demosaic", false);
    layout.set_section("effects", "grain", false);

    let id = layout.add("Mine".into());

    let tab = layout.custom(&id).unwrap();
    assert_eq!(tab.sections, develop_less(&["look", "demosaic"]));
    assert_eq!(tab.name, "Mine");
    assert_eq!(tab.icon, crate::sidebars::CUSTOM_ICONS[0].0);
}

#[test]
fn a_new_custom_tab_with_nothing_hidden_holds_all_of_edit() {
    let mut layout = Layout::default();

    let id = layout.add("Mine".into());

    assert_eq!(sections_of(&layout, &id), develop_less(&[]));
    assert!(
        !sections_of(&layout, &id)
            .iter()
            .any(|s| s == "vignette" || s == "film")
    );
}

// The strip

#[test]
fn the_strip_is_the_built_in_tabs_then_the_custom_ones() {
    let layout = with_custom(vec![tab("custom-2", &[]), tab("custom-1", &[])]);

    assert_eq!(
        layout.strip(),
        names_of(&[
            "edit", "crop", "masks", "remove", "effects", "film", "custom-2", "custom-1"
        ])
    );
}

#[test]
fn the_strip_leaves_out_a_hidden_built_in_tab() {
    let mut layout = with_custom(vec![tab("custom-1", &[])]);
    layout.set_tab_shown("crop", false);
    layout.set_tab_shown("film", false);

    assert_eq!(
        layout.strip(),
        names_of(&["edit", "masks", "remove", "effects", "custom-1"])
    );
}

#[test]
fn the_strip_follows_develop_tools_order() {
    let layout = Layout::default();

    let tools: Vec<String> = crate::sidebars::DEVELOP_TOOLS
        .iter()
        .map(|t| t.id.to_string())
        .collect();

    assert_eq!(layout.strip(), tools);
}

// Order inside a custom tab

fn four() -> Layout {
    with_custom(vec![tab(
        "custom-1",
        &["look", "light", "vignette", "film"],
    )])
}

#[test]
fn a_section_dragged_down_lands_before_the_slot_it_is_dropped_on() {
    let mut layout = four();

    assert!(layout.moved("custom-1", 0, 3));

    assert_eq!(
        sections_of(&layout, "custom-1"),
        names_of(&["light", "vignette", "look", "film"])
    );
}

#[test]
fn a_section_dragged_up_lands_before_the_slot_it_is_dropped_on() {
    let mut layout = four();

    assert!(layout.moved("custom-1", 3, 1));

    assert_eq!(
        sections_of(&layout, "custom-1"),
        names_of(&["look", "film", "light", "vignette"])
    );
}

#[test]
fn a_section_dropped_past_the_last_slot_goes_to_the_end() {
    let mut layout = four();

    assert!(layout.moved("custom-1", 0, 4));

    assert_eq!(
        sections_of(&layout, "custom-1"),
        names_of(&["light", "vignette", "film", "look"])
    );
}

#[test]
fn a_section_dropped_onto_itself_or_just_under_moves_nothing() {
    let mut layout = four();

    assert!(!layout.moved("custom-1", 1, 1));
    assert!(!layout.moved("custom-1", 1, 2));
    assert!(!layout.moved("custom-1", 4, 0));
    assert!(!layout.moved("custom-1", 0, 5));

    assert_eq!(layout, four());
}

#[test]
fn a_drag_in_an_unknown_tab_moves_nothing() {
    let mut layout = four();

    assert!(!layout.moved("custom-9", 0, 3));
    assert!(!layout.moved("edit", 0, 3));

    assert_eq!(layout, four());
}

// Ids and the section list

#[test]
fn a_fresh_id_skips_the_taken_ones() {
    assert_eq!(fresh_id(&[]), "custom-1");
    assert_eq!(fresh_id(&names_of(&["custom-1", "custom-3"])), "custom-2");
    assert_eq!(fresh_id(&names_of(&["custom-2", "x"])), "custom-1");
}

#[test]
fn every_section_id_is_listed_once() {
    let mut seen: Vec<&str> = Vec::new();
    for s in SECTIONS {
        assert!(!seen.contains(&s.id), "{} twice", s.id);
        seen.push(s.id);
    }
}

#[test]
fn every_section_is_in_its_views_first_order() {
    for s in SECTIONS {
        let view = crate::panel::order::VIEWS
            .iter()
            .find(|v| v.name == s.view)
            .unwrap_or_else(|| panic!("no view {}", s.view));
        assert!(
            view.first.contains(&s.id),
            "{} not in {}'s first order",
            s.id,
            s.view
        );
    }
}

#[test]
fn the_sections_are_in_their_views_first_order_edit_then_effects_then_film() {
    let views: Vec<&str> = SECTIONS.iter().map(|s| s.view).collect();
    let mut grouped = views.clone();
    grouped.dedup();
    assert_eq!(grouped, ["develop", "effects", "film"]);
    for name in ["develop", "effects", "film"] {
        let first = crate::panel::order::VIEWS
            .iter()
            .find(|v| v.name == name)
            .unwrap()
            .first;
        let ours: Vec<&str> = SECTIONS
            .iter()
            .filter(|s| s.view == name)
            .map(|s| s.id)
            .collect();
        let theirs: Vec<&str> = first.iter().copied().filter(|n| ours.contains(n)).collect();
        assert_eq!(ours, theirs, "{name}");
    }
}

// The tool strip's order

const FIRST: &[&str] = &["edit", "crop", "masks", "remove", "effects", "film"];

#[test]
fn the_strip_starts_in_its_first_order_with_custom_tabs_last() {
    let layout = with_custom(vec![tab("custom-1", &["light"])]);
    let mut want = names_of(FIRST);
    want.push("custom-1".into());
    assert_eq!(layout.strip(), want);
}

#[test]
fn a_tab_dragged_up_goes_before_the_one_at_the_slot() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    assert!(layout.move_tab(6, 0));
    assert_eq!(layout.strip()[0], "custom-1");
    assert_eq!(layout.strip()[1], "edit");
}

#[test]
fn a_tab_dragged_to_the_foot_goes_last() {
    let mut layout = Layout::default();
    assert!(layout.move_tab(0, FIRST.len()));
    assert_eq!(
        layout.strip(),
        names_of(&["crop", "masks", "remove", "effects", "film", "edit"])
    );
}

#[test]
fn a_drop_on_its_own_place_changes_nothing() {
    let mut layout = Layout::default();
    assert!(!layout.move_tab(2, 2));
    assert!(!layout.move_tab(2, 3));
    assert!(layout.tab_order.is_empty());
}

#[test]
fn a_hidden_tab_keeps_its_place_when_others_move_past_it() {
    let mut layout = Layout::default();
    layout.set_tab_shown("masks", false);
    // Strip: edit crop remove effects film; Edit before Effects.
    assert!(layout.move_tab(0, 3));
    assert_eq!(
        layout.strip(),
        names_of(&["crop", "remove", "edit", "effects", "film"])
    );
    layout.set_tab_shown("masks", true);
    assert_eq!(
        layout.strip(),
        names_of(&["crop", "masks", "remove", "edit", "effects", "film"])
    );
}

#[test]
fn nudge_moves_one_place_and_holds_at_the_ends() {
    let mut layout = Layout::default();
    assert!(!layout.nudge("edit", -1, ""));
    assert!(!layout.nudge("film", 1, ""));
    assert!(layout.nudge("crop", -1, ""));
    assert_eq!(layout.strip()[..2], names_of(&["crop", "edit"]));
    assert!(layout.nudge("crop", 1, ""));
    assert_eq!(layout.strip(), names_of(FIRST));
}

#[test]
fn nudge_steps_over_a_tab_not_drawn() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    // Film is not drawn: custom-1 up goes above Effects, not Film.
    assert!(layout.nudge("custom-1", -1, "film"));
    assert_eq!(
        layout.strip()[4..],
        names_of(&["custom-1", "effects", "film"])
    );
    // And Effects is then the last drawn: no further down.
    assert!(layout.neighbour("effects", 1, "film").is_none());
}

#[test]
fn tidy_drops_unknown_and_repeated_ids_from_the_order() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    layout.tab_order = names_of(&["film", "nope", "custom-1", "film", "custom-9"]);
    layout.tidy();
    assert_eq!(layout.tab_order, names_of(&["film", "custom-1"]));
    assert_eq!(layout.strip()[..3], names_of(&["film", "custom-1", "edit"]));
}

#[test]
fn a_removed_custom_tab_leaves_the_order_without_a_gap() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    assert!(layout.move_tab(6, 0));
    assert!(layout.remove("custom-1"));
    assert!(layout.tab_order.iter().all(|t| t != "custom-1"));
    assert_eq!(layout.strip(), names_of(FIRST));
}

// Hidden, and drawn for an edit or while open

#[test]
fn a_hidden_section_with_an_edit_is_drawn_unless_a_custom_tab_has_it() {
    let mut layout = Layout::default();
    layout.set_section("edit", "light", false);

    assert!(!layout.section_ghost("develop", "light", false));
    assert!(layout.section_ghost("develop", "light", true));
    // On show, it is no ghost.
    assert!(!layout.section_ghost("develop", "color", true));

    layout.custom.push(tab("custom-1", &["light"]));
    assert!(!layout.section_ghost("develop", "light", true));
}

#[test]
fn a_hidden_tab_with_an_edit_no_tab_on_show_draws_is_marked() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    layout.set_tab_shown("crop", false);
    layout.set_tab_shown("edit", false);

    // Crop's change no other tab can show.
    assert!(layout.tab_ghost("crop", true, &|_| false));
    assert!(!layout.tab_ghost("crop", false, &|_| false));
    // Edit's only changed section is in the custom tab: not marked.
    assert!(!layout.tab_ghost("edit", true, &|s| s == "light"));
    // One it does not hold is.
    assert!(layout.tab_ghost("edit", true, &|s| s == "light" || s == "color"));
    // An edit no section names: only Edit shows it.
    assert!(layout.tab_ghost("edit", true, &|_| false));
    // A tab on show is never marked.
    assert!(!layout.tab_ghost("masks", true, &|_| false));
}

#[test]
fn a_marked_tab_is_in_the_hidden_group_at_the_foot_while_it_is_shut() {
    let mut layout = with_custom(vec![tab("custom-1", &["light"])]);
    layout.set_tab_shown("crop", false);
    layout.set_tab_shown("film", false);
    let shown = names_of(&["edit", "masks", "remove", "effects", "custom-1"]);
    assert_eq!(layout.strip(), shown);
    assert_eq!(layout.split(), 5);
    assert_eq!(layout.hidden_count(), 2);

    layout.ghost_tabs = names_of(&["crop"]);
    assert!(layout.marked("crop"));
    let mut want = shown.clone();
    want.push("crop".into());
    assert_eq!(layout.strip(), want);

    layout.ghost_tabs.clear();
    layout.visiting = Some("film".into());
    let mut want = shown.clone();
    want.push("film".into());
    assert_eq!(layout.strip(), want);
    // A tab on show is never marked, visited or not.
    layout.visiting = Some("masks".into());
    assert!(!layout.marked("masks"));
}

#[test]
fn the_rows_hold_every_hidden_tab_after_those_on_show_folded_unless_marked() {
    let mut layout = Layout::default();
    layout.set_tab_shown("film", false);
    layout.set_tab_shown("crop", false);
    layout.ghost_tabs = names_of(&["film"]);

    assert_eq!(
        layout.rows(),
        names_of(&["edit", "masks", "remove", "effects", "crop", "film"])
    );
    assert!(layout.folded("crop"));
    assert!(!layout.folded("film"), "marked, so drawn");
    assert!(!layout.folded("edit"));
}

#[test]
fn a_hidden_tab_dragged_out_of_the_group_is_shown_where_it_is_dropped() {
    let mut layout = Layout::default();
    layout.set_tab_shown("crop", false);
    // Rows: edit masks remove effects film | crop.
    assert!(layout.move_tab(5, 1));
    assert!(layout.tab_shown("crop"));
    assert_eq!(
        layout.strip(),
        names_of(&["edit", "crop", "masks", "remove", "effects", "film"])
    );

    layout.set_tab_shown("masks", false);
    // Rows: edit crop remove effects film | masks; to the foot.
    assert!(layout.move_tab(5, 5));
    assert_eq!(
        layout.strip(),
        names_of(&["edit", "crop", "remove", "effects", "film", "masks"])
    );
}

#[test]
fn nothing_is_dropped_past_the_tabs_on_show() {
    let mut layout = Layout::default();
    layout.set_tab_shown("crop", false);
    assert!(!layout.move_tab(0, 6));
    assert!(layout.move_tab(0, 5), "to the foot of the tabs on show");
    assert_eq!(
        layout.rows(),
        names_of(&["masks", "remove", "effects", "film", "edit", "crop"])
    );
    assert!(!layout.nudge("crop", -1, ""));
    assert!(!layout.nudge("edit", 1, ""), "not past the group's head");
}

#[test]
fn a_custom_tab_and_the_last_on_show_stay_out_of_the_group() {
    let layout = with_custom(vec![tab("custom-1", &[])]);
    assert!(layout.fixed("custom-1"));
    assert!(!layout.fixed("edit"));

    let mut alone = Layout::default();
    for id in ["crop", "masks", "remove", "effects", "film"] {
        alone.set_tab_shown(id, false);
    }
    assert!(alone.fixed("edit"));
}

#[test]
fn w_goes_to_edit_or_a_custom_tab_holding_the_white_balance() {
    let mut layout = with_custom(vec![
        tab("custom-1", &["light"]),
        tab("custom-2", &["white-balance"]),
    ]);
    assert_eq!(layout.routes(), ("edit".into(), "edit".into()));

    layout.set_tab_shown("edit", false);
    assert_eq!(layout.routes(), ("crop".into(), "custom-2".into()));

    layout.custom.pop();
    assert_eq!(layout.routes().1, "edit", "Edit, shown for the pick");
}

// Favorites

/// The layout a first start with no tabs kept makes.
fn fresh() -> Layout {
    Layout::from_settings(&crate::settings::Settings::default())
}

/// The layout a start makes from `sections` starred while Favorites
/// was a list of its own.
fn starred(sections: &[&str]) -> Layout {
    Layout::from_settings(&crate::settings::Settings {
        favorite_sections: names_of(sections),
        ..Default::default()
    })
}

#[test]
fn favorites_is_there_empty_and_hidden_on_fresh_settings() {
    let layout = fresh();

    let favorites = layout.custom(FAVORITES).expect("Favorites");
    assert!(favorites.sections.is_empty());
    assert_eq!(favorites.icon, FAVORITES_ICON);
    assert!(!layout.tab_shown(FAVORITES));
    assert_eq!(layout.strip(), names_of(FIRST));
    assert_eq!(layout.rows().last().map(String::as_str), Some(FAVORITES));
    assert!(layout.folded(FAVORITES));
    assert_eq!(layout.hidden_count(), 1);
}

#[test]
fn favorites_takes_the_starred_list_shown_its_known_sections_once() {
    let layout = starred(&["film", "gone", "light", "film", "mask", "crop", "bloom"]);

    assert_eq!(
        sections_of(&layout, FAVORITES),
        names_of(&["film", "light", "bloom"])
    );
    assert!(layout.tab_shown(FAVORITES));
    assert!(layout.strip().iter().any(|t| t == FAVORITES));
}

#[test]
fn a_kept_favorites_is_not_filled_again_from_the_starred_list() {
    let layout = Layout::from_settings(&crate::settings::Settings {
        custom_tabs: vec![favorites(names_of(&["grain"]))],
        hidden_tabs: names_of(&[FAVORITES]),
        favorite_sections: names_of(&["light"]),
        ..Default::default()
    });

    assert_eq!(sections_of(&layout, FAVORITES), names_of(&["grain"]));
    assert!(!layout.tab_shown(FAVORITES), "hidden as the user left it");
}

#[test]
fn a_star_puts_a_section_at_the_end_of_a_hidden_favorites_and_shows_it() {
    let mut layout = fresh();

    assert_eq!(layout.star("light"), Some(true));
    assert_eq!(layout.star("grain"), Some(true));

    assert_eq!(
        sections_of(&layout, FAVORITES),
        names_of(&["light", "grain"])
    );
    assert!(layout.tab_shown(FAVORITES));
    assert!(layout.holds(FAVORITES, "light"));
    assert!(!layout.holds(FAVORITES, "color"));
}

#[test]
fn the_last_star_taken_off_leaves_favorites_shown_and_empty() {
    let mut layout = fresh();
    layout.star("light");

    assert_eq!(layout.star("light"), Some(false));

    assert!(sections_of(&layout, FAVORITES).is_empty());
    assert!(layout.tab_shown(FAVORITES));
    assert!(layout.strip().iter().any(|t| t == FAVORITES));
}

#[test]
fn a_star_on_a_section_no_tab_can_hold_changes_nothing() {
    let mut layout = fresh();
    let before = layout.clone();

    for name in ["mask", "crop", "history", "gone"] {
        assert_eq!(layout.star(name), None, "{name}");
    }

    assert_eq!(layout, before);
    // With no Favorites at all, nothing to star into.
    assert_eq!(Layout::default().star("light"), None);
}

#[test]
fn favorites_hides_and_shows_as_a_built_in_tab_does() {
    let mut layout = starred(&["light"]);

    assert!(layout.set_tab_shown(FAVORITES, false));
    assert!(!layout.tab_shown(FAVORITES));
    assert_eq!(layout.hidden_count(), 1);
    assert!(!layout.fixed(FAVORITES), "it goes in the hidden group");

    assert!(layout.set_tab_shown(FAVORITES, true));
    assert!(layout.tab_shown(FAVORITES));
}

#[test]
fn a_hidden_favorites_is_not_a_tab_on_show() {
    let mut layout = fresh();
    for id in ["crop", "masks", "remove", "effects", "film"] {
        assert!(layout.set_tab_shown(id, false));
    }

    assert!(!layout.set_tab_shown("edit", false), "Edit is the last");

    layout.star("light");
    assert!(layout.set_tab_shown("edit", false), "Favorites on show now");
    assert_eq!(layout.strip(), names_of(&[FAVORITES]));
}

#[test]
fn favorites_is_never_renamed_or_removed() {
    let mut layout = starred(&["light"]);
    let before = layout.clone();

    assert!(!layout.rename(FAVORITES, "Mine"));
    assert!(!layout.remove(FAVORITES));

    assert_eq!(layout, before);
}

#[test]
fn tidy_gives_favorites_back_its_name_and_icon_and_a_second_one_a_fresh_id() {
    let mut named = favorites(names_of(&["light"]));
    named.name = "Mine".into();
    named.icon = "heart".into();
    let mut layout = with_custom(vec![named, tab(FAVORITES, &["grain"])]);

    layout.tidy();

    assert_eq!(ids(&layout), names_of(&["favorites", "custom-1"]));
    let kept = layout.custom(FAVORITES).unwrap();
    assert!(kept.name.is_empty());
    assert_eq!(kept.icon, FAVORITES_ICON);
    assert_eq!(kept.sections, names_of(&["light"]));
}

#[test]
fn a_section_in_a_hidden_favorites_is_in_no_tab_on_show() {
    let mut layout = Layout::from_settings(&crate::settings::Settings {
        custom_tabs: vec![favorites(names_of(&["light"]))],
        hidden_tabs: names_of(&[FAVORITES, "edit"]),
        hidden_sections: [("develop".to_string(), names_of(&["light"]))].into(),
        ..Default::default()
    });

    // Hidden, Favorites shows nothing: Light is drawn on Edit for its
    // edit, and Edit marked on the strip.
    assert!(!layout.in_custom("light"));
    assert!(layout.section_ghost("develop", "light", true));
    assert!(layout.tab_ghost("edit", true, &|s| s == "light"));

    assert!(layout.set_tab_shown(FAVORITES, true));
    assert!(layout.in_custom("light"));
    assert!(!layout.section_ghost("develop", "light", true));
    assert!(!layout.tab_ghost("edit", true, &|s| s == "light"));
}

#[test]
fn a_tabs_sections_are_listed_in_three_columns_read_down() {
    let layout = with_custom(vec![tab("mine", &["grain", "light"])]);

    let edit: Vec<i32> = section_rows(&layout, "edit")
        .iter()
        .map(|r| r.col)
        .collect();
    assert_eq!(edit, [[0; 6], [1; 6], [2; 6]].concat());

    let mine = section_rows(&layout, "mine");
    let per = mine.len().div_ceil(3);
    assert_eq!(mine[0].id, "grain");
    assert_eq!(mine[1].id, "light");
    assert!(
        mine.iter()
            .enumerate()
            .all(|(i, r)| r.col == i32::try_from(i / per).unwrap())
    );
    assert_eq!(mine.last().map(|r| r.col), Some(2));
}
