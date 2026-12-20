# Collection folders (2026-12-20)

The COLLECTIONS pane listed every collection flat, its set path muted
before its name. A library with a few dozen collections needs grouping,
as Lightroom's collection sets give. This note covers how the pane now
draws them as a tree of folders, and what a folder is.

## A folder is a set path

Each collection and smart collection already has a `set`, a slash
path (`Clients/2026`), which a name typed with slashes has always
filled. A folder is that path and nothing more: it has no file, no id,
and no frames of its own. Opening one shows what is in it, never the
photos of the collections inside. So:

- The collection files do not change. A name typed as `A/B/name` in an
  older build shows up in folders `A` and `A/B` as it is, and an older
  build reading a file this build wrote sees the same `set` it always
  did.
- Moving a collection between folders rewrites only its `set`, through
  the store's usual save (the join with another editor's changes, the
  stamp, and the copy carried beside the frames).
- Renaming a folder rewrites the `set` of every collection and smart
  collection under it, nested ones included. A path that is there
  already takes the renamed folder in. The new path is typed whole, so
  a rename can also move a folder.
- Deleting a folder moves what it held up a level: its collections into
  its parent, and its subfolders, with their contents, into the parent
  under the same names. It never deletes a collection, and it asks
  first only when the folder holds something.

The path logic is in `greycard_library::collection_sets`, the store's
side (`folders()`, `new_folder`, `rename_folder`, `delete_folder`,
`move_to`, `tree`) in `greycard-ui`'s `collections::folders`.

## Empty folders

A folder with a collection in it at any depth needs no record, since
the set names it. An empty one does: New folder... makes one, and a
collection moved, renamed, or deleted out of the last folder that held
it leaves that folder behind rather than making it vanish. Folders go
only when deleted.

Those are kept in `sets.txt` beside `recent.txt` in the library's
`collections/` folder, one path a line, written through a part file.
It belongs to the library rather than the settings, so two windows on
one library see the same folders. The list is kept to the least that
says it: a folder that fills drops its line, an empty folder under an
empty one that is named needs none, and the file is removed when
nothing is left to keep. A file in that folder whose name ends neither
in `.json` nor `.smart.json` is passed over by the collection reader,
so older builds ignore it.

## Open folders

Which folders are open is a window preference, kept in the settings as
`collection_folders_open` and written as a folder opens or shuts, like
the presets' folds. Every folder starts shut, so a library whose names
already had slashes opens on its top level. A folder made, or one a
collection is made, renamed, or dragged into, is opened with the
folders it is in, so what was just done is in sight. A rename or a
delete carries the open state along with the paths.

## The pane

The tree reuses the Folders pane's row shape: a triangle slot at each
depth so names line up, 12 px of indent a level, the same menu
behavior on a right-click or a Mac's Control+click. At each level the
folders come first by name, then the collections, then the smart ones.
A click on a folder's row opens or shuts it, as its triangle does.

The window's flat `collections` model is unchanged; the strip's source
menu still reads it. The pane reads a second model, `collection-lines`,
of `CollectionLine` rows.

A collection is dragged by its row, as the tool strip's tabs are: a
press held past 6 px is a drag, and the release that ends one is not a
click. The row under the pointer picks the folder: a folder's row is
that folder, a collection's row the folder it sits in, and past the
list the top level, which lights the list's border. Folders themselves
do not drag; Rename folder... moves one.

## Totals

A set's row shows, muted at its right as a collection's count is, how
many frames the hand-filled collections inside it hold at any depth.
A frame is counted once however many of them hold it, since the total
answers how many pictures are in there, not how many memberships;
smart collections hold no frames of their own and add nothing. None
shows no number. Only the set rows drawn are counted, in one pass over
the collections each time the pane is shown.

## Tree or list

The pane's header button switches the tree for the old flat list and
back, for a library whose sets are few or whose names are easier read
whole. The list is every collection and smart collection at the top in
the store's order, its set muted before its name as before, and no set
rows. The choice is a window preference, `collections_as_list` in the
settings, false for the tree; the open sets are kept either way, so the
tree comes back as it was left. A drag in the list works as in the
tree: onto a row moves into that row's set, past the end to the top
level. The button shows the way it would switch to: a list icon and
Show as list in the tree, a tree icon and Show as tree in the list.

## Not verified

The drag is tested by pointer events in the test backend, not by hand
in a running window. A drag does not scroll the list, so a folder out of
sight must be scrolled to first.
