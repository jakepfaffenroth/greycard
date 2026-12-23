# Keywords in a section of their own

The Keywords field was the third of METADATA's seven, between the
caption and the location. It is used differently from the rest: a title
or a place is typed once, where keywords are added, taken off, and read
back as chips while going through a folder. To keep them in reach, the
whole tall section had to stay open, and a frame with many keywords
pushed the location down.

KEYWORDS is now a section under METADATA, everywhere METADATA is:
Develop's Info tab, the Loupe's and Compare's panel, and beside the
grid. The title says what the field is, so the label over the chips is
gone. Nothing under it changed: the same callbacks, the same state in
`panel/words.rs`, the same sidecar and XMP.

- **Its fold is its own**, kept as `keywords`. It starts open, also for
  someone who had METADATA folded. The list of sections that became
  several (`edit::WAS`) cannot carry that fold over: it reads an old
  name that is gone, and `metadata` still names a section, so a
  METADATA folded today would fold KEYWORDS at every start.
- **Its place in the Loupe's panel is after METADATA**, and it is
  dragged like any other. An order saved before it gets it straight
  after METADATA, wherever that was dragged (`order::reconcile`).
- **One section open at a time** folds one for the other, as they are
  two sections. Beside the grid the rule does not reach, as before.
- **The line under a selection of several** is in both sections. Only
  KEYWORDS' speaks of dimmed keywords.
- **The completions follow the section as it grows.** The field is now
  the panel's last thing, where the location's four were under it. The
  list opens at once but the section grows to it over the fold's 120 ms,
  and until then the panel has nowhere to scroll. So the list asks to be
  brought into view as the section's height moves, too.
