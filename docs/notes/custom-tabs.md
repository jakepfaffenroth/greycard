# Custom tabs, and sections and tabs hidden

## What it is

Settings' Editing page has a DEVELOP TABS part at its foot. It lists
Develop's tabs as the tool strip shows them, and from it the user can:

- hide sections of Edit and of Effects, so those tabs show only what
  the user works with;
- hide any of the built-in tabs, Edit among them, from the tool strip,
  so long as one tab stays on show;
- make custom tabs: a name, an icon, and a list of the picture's
  sections taken from Edit, Effects, and Film, in any mix. A custom
  tab's sections are dragged into order inside the tab, as a built-in
  view's are (§689).

Every tab on the tool strip, built-in or custom, is dragged up or down
the strip into an order of the user's. A right-click on the strip opens
its menu: for the tab under the pointer its Sections, to switch on or
off, and Move up and Move down; for the strip, Show tabs (the built-in
tabs to show or hide), New tab, Remove tab for a custom one, and Tab
settings, which opens the Editing page with that tab's sections listed.

Nothing hidden hides an edit. A hidden section that holds a change no
tab on show draws (no custom tab holds it) is drawn in its tab all the
same, faded, in a dashed box, marked Hidden.

The hidden tabs gather at the foot of the strip, under a button (a
chevron, down while shut and up while open) that opens their group or
shuts it.
The group starts shut at each run. Open, it lists every hidden tab in
the strip's order; shut, only those that hold a change no tab on show
draws, and the one open now by its key (C, M, E, W for the white
balance's pipette, and the rest), which leaves when the panel goes to
another tab. A hidden tab is drawn faded, in a dashed box, its dot
saying whether it holds a change.

Dragging a tab on show opens the group for as long as the drag lasts,
and dropping the tab on the group's button hides it; a custom tab, or
the last tab on show, is not taken. Dragging a hidden tab up out of
the group shows it again, where it is dropped. Within the group the
tabs keep the strip's order: only the tabs on show are put in one.
Only a tab on show opens the group as it is dragged, so the rows above
a dragged hidden tab never move under the pointer.

When the tab on show is taken off the strip, the panel goes to the
first tab on show, in the strip's order. With Edit hidden, W goes to a
custom tab holding the white balance, if one is on the strip, and to
Edit, shown for now, if none is.

A custom tab is put on the tool strip after the built-in tabs. A new
one starts with Edit's sections on show, since the usual wish is Edit
made over: keep Crop and Masks as they are, and have an Edit of one's
own. Edit stays on the strip beside it, with whatever sections the
user leaves on show there, unless the user hides it too.

It answers two backlog items: "Default folds", whose tester asked for a
section hidden outright and named layouts of sections for a kind of
work, and "Sections switched off in Settings".

## How

Edit, Masks, Effects, Film, and the custom tabs are now drawn by one
`SectionStack` in app.slint, which iterates `panel-order`. Each slot
holds one section, and a slot shows its section only when
`shows(view, section)` is true. That asks Rust's pure
`section-shown(view, section, panels-epoch)`; the epoch is there only
so Slint asks again when the layout changes. A custom tab therefore
needs no layout of its own: its list is `custom-order`, and every
section it may hold is already one of the stack's slots.

The layout lives in the settings as four keys: `hidden_sections` (a
view's hidden sections, by view), `hidden_tabs` (built-in tabs off the
strip, by tool id), `custom_tabs` (each with its id, name, icon, and
sections), and `tab_order` (the strip's order by id, written once a tab
is moved; a tab it does not name follows those it does, in its first
place). A hidden tab keeps its place in the order, so it comes back
where it was; a removed custom tab leaves it.

The tabs are their own settings part, not a category of the sheet: a
tenth category made the sheet's column taller than a short window, and
the sheet's scroll pane ran off its foot. A custom tab's id is `custom-` and a number, the lowest
free one. On screen a custom tab is the panel tab "Custom", and
`custom-panel` names which one.

The settings are read leniently, as the section order is. Loading
tidies the layout: a section or tab name no longer known is dropped, a
repeat is dropped, Edit comes back when no tab would be on show, and a
custom tab with no id or
a taken one gets a fresh one. `panel::panels::Layout` does all of this
without a window, and its tests hold it.

### Keys

Each custom tab can have a key of its own, set in Settings, Keys, under
Custom tabs. It is kept on the tab (`CustomTab::key`), so it goes with
the tab when the tab is removed. A key that an action or a fixed key
already has is turned down, and the row says what has it; Backspace or
Delete takes the key off; Reset to defaults takes every tab's key off.
The key opens its tab in Develop, as the tab's button does, and pressed
again shuts the right sidebar. An action moved onto a tab's key later
wins, and the tab's row turns red. The keys sheet (?) does not list the
tabs' keys yet; the strip's tip does.

### Favorites

Favorites is a custom tab every user has (id `favorites`), filled by
the star in a section's heading. It starts empty and hidden, can be
hidden but not renamed or removed, and a hidden Favorites is never
drawn faded for its edits. See favorite-sections.md.

## Why Crop, Masks, and Retouch's sections are left out

They are tools on the picture as much as sections: the crop frame, a
mask's pins and brushes, the retouch spots are drawn over the picture
and take its pointer, and each is keyed to its own tab. A section of
theirs on a custom tab would need its tool to follow it there. A
mask's sections stay on Masks. Crop, Masks, and Retouch can still be
hidden from the strip.

## What stays

What is hidden is the panel's alone, like the section order. A hidden
section's values still develop, and so do a hidden tab's. A custom tab
edits the same fields its sections edit on their own tabs, so the
edit, the sidecars, the presets, and the exports never see the layout.

## Limits of this first cut

- W alone of the keys looks for a custom tab holding its section; the
  rest open their own tab, shown for now when it is hidden.
- The last tab the panel showed is not kept between runs, so Develop
  opens on the first tab on show when Edit is hidden.
- A hidden section is marked only on its own tab, not on Masks, where a
  mask draws its own sections.
- The new strings are not yet in the translation catalogs.
