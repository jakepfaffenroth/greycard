# Frames dragged into a collection (2026-12-20)

A frame dragged from the grid or the strip and let go on a collection's
row in COLLECTIONS goes into that collection, as Add to collection puts
it there. The drag carries the selection when the frame pressed is in
it, and the frame alone when it is not, as a drag onto a folder does.
Nothing moves on disk.

## The drag

The grid and the strip already drag frames onto the Folders pane's
rows and the roots, through the window's `FrameDrag` state: the pointer,
how many frames go, and the row or root under it. A collection is one
more target there, `target-collection`, by its id. The Collections pane
finds the row under the pointer the way the Folders pane does, from the
pointer's height, the scroll, and the row pitch, and lights it. When the
pointer is let go, the grid and the strip ask for a folder first, then
a root, then a collection, so the targets never compete: they are in
different panes.

Only a collection's own row takes the drop: a plain set's row has no
collection to add to, and a smart collection's frames are its filter's
to choose. A collection that heads a set (one whose path is the set's)
takes it, since its row is the collection's.

The label beside the pointer says "Add {n} frames to {name}" over a
collection, against "Move ... to" over a folder, so it is plain before
the drop which one happens.

## The adding

The drop goes through `add_to`, the same path as the menu's Add to
collection: a frame already in moves its hint to this copy, the status
says how many went in, the collection becomes the one B adds to, and
an open view of it is read again.

## Not verified

The strip's drop is tested by its callback, not by a pointer drag, as
the strip only shows beside the viewer. The pane scrolls under a drag
held at its edge (`collection-sets.md`, Scrolling under a drag); that
the drop then lands on the row come under the pointer is seen in a
trace, not checked by a test, as the test backend draws no frames. Not
looked at in a running window.
