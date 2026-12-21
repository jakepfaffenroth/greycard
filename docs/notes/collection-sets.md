# Collection sets as a tree (2026-12-20)

The COLLECTIONS pane listed every collection flat, its set path muted
before its name. A Lightroom catalog import brings hundreds of nested
sets that way, cut off and repeated past reading (issue 688; the
backlog's "Collection sets that fold and unfold under COLLECTIONS",
from discussion 59). This note covers how the pane draws them as a
tree of sets, and what a set is.

## A set is a path

Each collection and smart collection already has a `set`, a slash
path (`Clients/2026`), which a name typed with slashes has always
filled. A set is that path and nothing more: it has no file, no id,
and no frames of its own. So:

- The collection files do not change. A name typed as `A/B/name` in an
  older build shows up in sets `A` and `A/B` as it is, and an older
  build reading a file this build wrote sees the same `set` it always
  did.
- Moving a collection between sets rewrites only its `set`, through
  the store's usual save (the join with another editor's changes, the
  stamp, and the copy carried beside the frames).
- Renaming a set rewrites the `set` of every collection and smart
  collection under it, nested ones included. A path that is there
  already takes the renamed set in. The new path is typed whole, so a
  rename can also move a set; one inside itself is refused.
- Deleting a set moves what it held up a level: its collections into
  its parent, and the sets under it, with their contents, into the
  parent under the same names. It never deletes a collection, and it
  asks first only when the set holds something.

The path logic is in `greycard_library::collection_sets`, the store's
side (`sets()`, `new_set`, `rename_set`, `delete_set`, `move_to`,
`tree`) in `greycard-ui`'s `collections::sets`.

## Empty sets

A set with a collection in it at any depth needs no record, since the
collection's `set` names it. An empty one does: New set... makes one,
and a collection moved, renamed, or deleted out of the last set that
held it leaves that set behind rather than making it vanish. Sets go
only when deleted.

Those are kept in `sets.txt` beside `recent.txt` in the library's
`collections/` folder, one path a line, written through a part file.
It belongs to the library rather than the settings, so two windows on
one library see the same sets. The list is kept to the least that
says it: a set that fills drops its line, an empty set under an empty
one that is named needs none, and the file is removed when nothing is
left to keep. A file there whose name ends neither in `.json` nor
`.smart.json` is passed over by the collection reader, so older builds
ignore it.

## Open sets

Which sets are open is a window preference, kept in the settings as
`collection_sets_open` and written as a set opens or shuts, like the
presets' folds. Every set starts shut, so a big import opens on its top
level. A set made, or one a collection is made, renamed, or dragged
into, is opened with the sets it is in, so what was just done is in
sight. A rename or a delete carries the open state along with the
paths.

## The pane

The tree reuses the Folders pane's row shape: a triangle slot at each
depth so names line up, 12 px of indent a level, the same menu
behavior on a right-click or a Mac's Control+click. At each level the
sets come first by name, then the collections, then the smart ones. A
click on a plain set's row opens or shuts it, as its triangle does.
The row's icon is the folder one; the words say set, as
`docs/ui-words.md` keeps the word for collection sets.

A set's menu has New collection here... and New set..., which ask a
name inside that set: the sheet's title names the set ("New collection
in Projects") and the field starts empty. What is typed is joined to the
set's path, so `Japan` makes `Projects/Japan` and `2027/Japan` makes
`Projects/2027/Japan`. Filling the field with `Projects/` instead put
the set's path where only the new name belongs, and made a long path
hard to read in a short field.

The window's flat `collections` model is unchanged; the strip's source
menu still reads it. The pane reads a second model, `collection-lines`,
of `CollectionLine` rows.

A collection is dragged by its row, as the tool strip's tabs are: a
press held past 6 px is a drag, and the release that ends one is not a
click. The row under the pointer picks the set: a set's row is that
set, a collection's row the set it sits in, and past the list the top
level, which lights the list's border. Sets themselves do not drag;
Rename set... moves one.

## Totals

A set's row shows, muted at its right as a collection's count is, how
many frames the hand-filled collections inside it hold at any depth.
A frame is counted once however many of them hold it, since the total
answers how many pictures are in there, not how many memberships;
smart collections hold no frames of their own and add nothing. None
shows no number. Only the set rows drawn are counted, in one pass over
the collections each time the pane is shown.

## Tree or list

The pane's header command switches the tree for the old flat list and
back, for a library whose sets are few or whose names are easier read
whole. The list is every collection and smart collection at the top in
the store's order, its set muted before its name as before, and no set
rows. The choice is a window preference, `collections_as_list` in the
settings, false for the tree; the open sets are kept either way, so the
tree comes back as it was left. A drag in the list works as in the
tree: onto a row moves into that row's set, past the end to the top
level. The command says the way it would switch to: Show as list in
the tree, Show as tree in the list. It is the section's `action`, the
words at the header's right, so the switch needs nothing new in the
section kit and works with the section folded.

## A collection that holds collections

Discussion 598 asks for a collection that can hold other collections
as well as frames of its own, as Lightroom's sets cannot. It needs no
new field: a collection whose own path, its set and name joined
(`Clients` at the top level), is a set's path is drawn as that set's
row. `Store::owner_of` finds it, and `Store::tree` gives the set row
the collection (`Node::Set`'s `own`) and lists it nowhere else. When
two share a path, the first in the store's order, hand-filled before
smart, takes the row and the rest list as any other, so nothing is
hidden. A file from an older build already holds such a pair when its
names happened to line up, and draws this way unchanged.

The row is the collection's: a click opens it, its count shows, its
right-click is the collection's menu, and only its triangle folds the
set. It does not drag, since a set does not; Rename... moves it. The
collection's menu has New collection inside..., which asks a name
inside the collection's own path, as a set's menu does; a plain set's menu keeps its
New collection here... entry. The words differ because "here" in a
collection's menu reads as beside it, in its set.

Renaming such a collection takes its set along: everything under the
old path is renamed to the new one, through the same rewrite Rename
set... uses, with the open sets. A new path inside its own set renames
the collection alone, since a set cannot go inside itself. Deleting
it deletes only the collection; the set and what is in it stay, a
plain set again. The set's own menu (New set..., Rename set...,
Delete set...) is not on such a row; the + menu makes a set by its
path, and deleting the collection gives the set its menu back.

Open question: opening the parent shows only its own frames, not
those of the collections inside it. Lightroom's sets show nothing and
its collections hold no others, so there is no model to follow; a
union view, or a choice of it, waits on a request.

## Scrolling under a drag

A drag held within a row and a half of the top or the bottom of the
rows in sight scrolls them, faster the nearer the edge, up to 12 px a
16 ms tick, so a set or a collection out of sight can be reached. It
works for a collection dragged to a set and for frames dragged from the
grid or the strip. A timer does the scrolling, as nothing else moves
while the pointer is still; after each step it works out again what is
under the pointer, since the rows moved and the pointer did not.

## Not verified

The drag is tested by pointer events in the test backend, not by hand
in a running window. The scroll under a held drag is tested; which row
a still pointer is over after it is not, as the test backend draws no
frames and leaves unread values unworked. The icons, the muted set text of the list,
and the totals have not been looked at in a running window.
