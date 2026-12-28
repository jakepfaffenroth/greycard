# Tabs on both sides, sections anywhere, and saved workspaces

A design, not yet built, but for a prototype of how it is drawn
("Drawing it in Slint", below). It carries custom tabs (custom-tabs.md)
to the whole window. The parts marked "Proposed" or "Open" are for the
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

The prototype met one such fight. Color Grading tells the window how
big its wheels are drawn (`grade-small-px`, `grade-big-px`), and the
window draws their pictures at that size. Two of them of two widths
write the one value, and one has its wheels drawn at the other's size
(`two_color_gradings_write_the_one_wheel_size`). The software renderer
the tests draw with panics on that window, in a rounded clip's
rectangle. So the prototype's main area leaves out a section another
area lists, and "drawn once" is a rule the build needs, not a nicety.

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

The prototype tried it (question 5, below). The photo's own edit is not
harmed: Light on the other side shows the mask's values and changes the
mask, and nothing of the photo's moves. Its heading says so already,
"Mask 1 · LIGHT", since a section a mask shares is headed with the
chosen mask wherever it is drawn. What is wrong is that such a section
is then drawn twice, the mask's own and the other side's, and that is
the fight above. So the choice is narrower than it looked: with a mask
chosen, a section it shares is drawn once, on Masks, and the other
side's is its heading alone or dimmed. The sections a mask does not
share (the vignette, the photo's white balance) go on editing the photo
and need nothing.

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

The limit cannot be a binding on the window's height: the window's
least height comes from its panels, so Slint reports a binding loop. The
prototype's is a fixed 300 px. The real one is the host's to set as the
window is sized, and it should be a share of the room the sections
have, not of the panel: on Masks, under the panel's head and the list
of masks, a 900 px window with a full pinned area left the mask's own
sections 91 px.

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

So the block is kept as one and repeated with a `for` over the areas to
draw: left pinned, left scrolling, right pinned, right scrolling. The
prototype does this (`panel::both_sides`, on with
`GREYCARD_BOTH_SIDES=1`, fixed lists, nothing saved). The block's own
bindings needed one change, made by search and replace: where a section
asks whether its tab shows it, or whether a mask is chosen on Masks, it
asks that of its area. The main area, the panel as it is today, answers
as before; any other answers as a custom tab does.

The block cannot be repeated where it is. It sits inside the panel's
scroll pane, which clips, and each area needs a scroll of its own. The
`for` goes around the pane: one pane an area, one column of panes a
side. Off, the list is one side of one area, and the window is the tree
it was with two repeaters and a box around the pane.

The right side's column is the panel's own room. The left side's has
none there. The prototype gives its box no height and draws its column
over the left pane's place, which it leaves empty: nothing between the
panel and the window clips, and Slint passes a press to a child outside
its parent unless the parent clips. That is a shortcut. Hiding the right
panel takes the left side's sections with it, and Presets, Snapshots,
and History are gone while it is on. Built for keeps, the columns belong
at the window's level, where the left pane is.

One pane cannot bind its scroll to `panel-scroll` and the next not: a
binding written on a repeated element is every instance's. An element
made in the main area alone links the two (`ScrollLink`), so
`panel-scroll` is still the main area's scroll, set and read at once,
and the Rust that uses it stands.

The `LabelColumn` global is sized from the right panel's width. A left
side narrower than the right cuts its labels and its headings short
("L..." for LIGHT at 240 px). It needs a width for each side.

### What the prototype answered

The tests are `panel::both_sides::tests`, one or two a question. The
numbers are from a four-core Linux machine, a debug build with
incremental compilation off.

1. **Does the repeated block compile, and what does it cost?** It
   compiles. Building `greycard-slint` went from 7.8 s to 8.3 s in the
   Slint compiler and from 264 s to 278 s in rustc, with the same peak
   of memory (13.8 GB before, 13.7 GB after); the generated Rust grew
   from 133.0 MB to 133.8 MB. A change of tab, timed in the tests'
   window with nothing drawn (the median of ten, over six runs), took
   13 to 18 ms off and 9 to 11 ms on: quicker, since the sections in
   the other areas are not made again. It was not timed in the real
   window, with a photo open and a GPU drawing.
2. **Do folds, fields, and droppers survive a move between areas?** The
   section is made anew in the new area, and only it, when the lists are
   models that last and the move takes a row from one and gives it to
   the other. Its fold survives, and the dropper in hand: both are the
   window's. A field open for typing goes with the section and says
   nothing, so `Typing.editing` stays set: the move has to call
   `Typing.close-all()`, as a change of tab does. Anything else a
   section keeps in itself is lost the same way; only the field was
   tested.
3. **Can a heading be dragged from one area to another?** Not as the
   stack is. Within its own area it is dragged as ever. Into another
   side it drops nothing: a stack asks only its own slots, and a pointer
   off its sides is nowhere. Up into the pinned area of its own side it
   lands at the top of its own list, since the pointer is within its
   sides and above its first slot. A drag between areas needs the drag
   itself in `SectionDrag` (which stack, which section, where the
   pointer is), every stack's slots answering, and a move that names two
   lists. That was not built.
4. **Does scrolling into view work with a scroll for each area?** Yes.
   The code that follows a slider reached by a key, and a section
   opened under One section open at a time, is inside the pane, so
   every area has its own. Each has to know the asker is one of its
   own. A slider's reveal already said where it is across the window; a
   fold's did not, and `Folds.reveal-x` was added. Sides are told apart
   by that. A pinned area and the scrolling one under it are told apart
   by where the asker is down the window, with one case a place cannot
   settle: a control scrolled up out of the scrolling area lies under
   the pinned area, where one of the pinned area's own may be. There the
   prototype leaves it to Slint, which brings whatever takes the focus
   into view by itself. The sure answer is for the reveal to say which
   area it is in. The tests show each area following its own and the
   others still; they do not show that the check is what keeps them
   still. The test helpers (`in_panel_view`, `panel_scroll_and_end`)
   take the first `panel-view`, which is now the right side's pinned
   area, not the main one: on, they need to be told the area.
5. **With a mask chosen and Edit open on the other side, does the
   photo's own edit stay as it was?** Yes. Edit's Exposure moved on the
   left goes to the mask, and the photo's edit is the same before and
   after, read from the panel and as the window keeps it. The vignette
   moved on the left edits the photo and leaves the mask. See "A mask's
   values and the photo's" for what this leaves to decide.

The first did not fail, so the choice between globals and no pinning
does not arise.

## Order of work

1. The prototype, with fixed lists, off unless asked for. Done:
   `GREYCARD_BOTH_SIDES=1`.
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
