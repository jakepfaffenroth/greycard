# Tabs on both sides, sections anywhere, and saved workspaces

A design, not yet built. It carries custom tabs (custom-tabs.md) to
the whole window. The parts marked "Proposed" or "Open" are for the
discussion to settle.

## The wish

Library and Develop are two fixed layouts. Someone who wants the frames
in a grid beside the photo, History next to the sliders, or the
Navigator over the histogram has to leave Develop or do without.
Capture One is the model here: what the panels hold does not depend on
how the photos are shown.

The user should be able to:

- make tabs on the left, the right, or both;
- put any section in any tab: Edit's, Effects', and Film's as now, and
  Presets, Snapshots, History, Metadata, Keywords, Keyword library,
  Navigator, and the histogram;
- pin any section at the top of its tab, so it stays in sight while the
  rest scrolls;
- put the filmstrip at the bottom, left, or right, as a grid at a side;
- save all of this as a workspace, and switch between workspaces.

With nothing changed, the window looks and works as it does today.

## The model

```
Workspace
  name
  left:  Side
  right: Side
  filmstrip: bottom | section

Side
  tabs: [Tab]        in the strip's order
  open: tab id, or none
  width

Tab
  id, name, icon, key
  pinned:   [section]
  sections: [section]
```

A built-in tab is a tab with a first arrangement to go back to. A
custom tab has none. That is the only difference between them, apart
from the tool tabs below.

**All sections are equal.** A section may be in any number of tabs,
pinned in one and scrolling in another. Within one tab it is in one
list or the other, never both.

**Pinning is a tab's own.** The Navigator and the histogram start
pinned in the built-in tabs and in a new one. A section is pinned by
dragging it above the line between the two lists, or from its heading's
menu, which also has Pin in all tabs and Unpin in all tabs.

**A section is drawn once.** With a tab open on each side, both may
list the same section. Two copies would share one set of values but
fight over droppers, keyboard focus, and the curve's histogram, which
all expect one. Proposed: the side opened last draws it, and the other
shows its heading alone, with a press to bring it over.

**What a later version adds is not lost.** A built-in tab's list has to
tell a section the user took out from one that did not exist when the
list was saved. So a built-in tab also keeps the names taken out, and
loading adds any name in neither, beside its neighbor in the first
order (`order::reconcile`). A custom tab is a selection, as now, and
nothing is added to it.

## The modules

Library and Develop stay at the top of the left strip, always. The left
side's tabs go under them, below a line. The right strip holds the
right side's tabs. A tab is dragged from one strip to the other.

This note changes Develop's layout. Library keeps its own, folders at
the left and the frame's details at the right.

## The filmstrip at a side

At the bottom, the filmstrip is what it is now, across the window.

Proposed: at a side it is a section, Filmstrip, that goes in a tab like
any other. It shows the frames as a grid, fills the height the tab has
left, and marks the open frame apart from the rest of the selection.

The question was what happens to a side's tabs when the filmstrip moves
there. As a section it raises no such question:

- hiding the tabs would take away sections the user put there;
- sending them across mixes two arrangements, and undoing that when the
  filmstrip goes back means remembering which tab came from where;
- a column of its own beside the tabs takes width from the photo twice
  on one side.

The cost is that another tab on that side covers the frames. Someone
who wants both puts them in one tab, or on opposite sides.

There is one filmstrip: putting it in a tab takes it from the bottom,
and from any other tab. The grid needs its own component, since
`Filmstrip` is a row throughout, but it can share the row list and the
maths in `grid.rs`.

## Crop, Masks, and Retouch

These stay tabs of their own. Opening one arms a tool on the photo, and
custom-tabs.md gives the reasons their sections are not offered
elsewhere. They can be on either side, and other sections can be pinned
in them. Only one can be open at a time across both sides.

## A mask's values and the photo's

This is the part most likely to do harm if it is wrong.

An edit is read back from the panel's own controls (`read_edit`), into
the target: the photo, or the chosen mask. Light, Color, Curves, and
the others a mask shares are one set of controls for both. Today that
is safe because Edit and Masks are never open together. With a tab on
each side they can be, and Edit's Light would then show the mask's
values and change the mask.

Proposed: while a mask is chosen, the sections that would edit it
outside the Masks tab are dimmed and take no input, with a line saying
why. Giving each side its own target is the fuller answer, but it means
two sets of values and a target passed through everything that reads the
panel. It should wait until someone needs it.

## Lists that fill

Presets, Snapshots, and History share the left panel's height by weight
(§603). A tab's sections have their natural height and scroll together,
which would make History as tall as its list.

Proposed: in a tab, a list has a height of its own, dragged at its
foot, remembered by section, and scrolls inside it. Filmstrip is the
exception and takes the height left over.

The pinned area has a limit too, about half the panel, and scrolls past
it. Otherwise a few pinned sections in a short window would leave no
room for the rest.

## Workspaces

A workspace keeps the arrangement: both sides' tabs, pins, orders, open
tabs, and widths, and where the filmstrip is. It does not keep edits,
the selection, the filter, or the zoom.

- Today's layout is built in, and cannot be changed or removed.
- Changes are kept as they are made, but not into the saved workspace.
  Update saves them there, and Reset goes back to it.
- A workspace can be written to a file and read from one, leniently, as
  the settings are: a name this version does not know is dropped.

The settings that exist (`hidden_sections`, `hidden_tabs`,
`custom_tabs`, `tab_order`, `section_orders`) are read once into the
first workspace, so nobody loses a tab.

"Workspace" needs agreeing as a word of the interface. The user guide
uses it in two other senses: for Library and Develop, which
`docs/ui-words.md` calls modules, and as a heading in Settings.

## Drawing it in Slint

The section stack is one block of `app.slint`, about 1,150 lines. It
uses 512 of the window's names, 315 of them bound both ways. Two facts
follow:

- Copying the block for each area is out of the question.
- Making it a component means passing all of those through, or moving
  them to globals first, which is a large change of its own.

Proposed: keep one block and repeat it where it is, with a `for` over
the areas to draw (left pinned, left scrolling, right pinned, right
scrolling), each with its own list, place, and scroll. Elements inside a
`for` cannot be named from outside it, but the stack already sits inside
an `if`, which has the same limit.

This is not yet tried. The prototype is to answer:

1. Does the repeated block compile, and what does it do to the build
   time and to the time taken to switch tabs?
2. Do folds, fields, and droppers survive a section moving between
   areas? Slint makes it afresh in the new one.
3. Can a heading be dragged from one area to another? Each
   `SectionStack` keeps its own drag now.
4. Does scrolling a slider or an opened section into view work with a
   scroll for each area? `panel-scroll` is one value now, and the test
   helpers find one `panel-view`.
5. With a mask chosen and Edit open on the other side, does the photo's
   own edit stay as it was?

If the first fails, the choice is globals or no pinning, and it should
be made before any saved format changes.

## Order of work

1. The prototype, with fixed lists, off unless asked for.
2. The tab model in Rust, without a window, with tests, and the old
   settings read into it.
3. Pinning, and tabs on both sides, for the sections custom tabs take
   now.
4. The other sections: Navigator, Metadata, Keywords, and Keyword
   library; the histogram, split from the panel's head; then Presets,
   Snapshots, and History.
5. The Filmstrip section and its grid.
6. Workspaces: saving, switching, and files.

Each step after the first is a pull request that works by itself. All
of them rest on custom tabs being merged first.

## Open

- Whether Library takes the same model later, or keeps its own layout.
- Where the file name, undo, redo, and Sync go once the histogram is a
  section. Leaving them as a fixed head on one side is the simplest.
- Whether the filmstrip can be in a tab and at the bottom at once.
- Editing every selected frame at once is wanted beside this and is
  already on the roadmap (issue 110). It does not depend on any of it.
