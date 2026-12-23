# The keyword tree, keyword libraries, and renames

KEYWORDS says what is on the selected frames. What could be on them was
only offered as you typed, eight at a time, so a keyword had to be
remembered to be found, a list could not be made before a shoot, and a
typo was put right a frame at a time. KEYWORD LIBRARY, under KEYWORDS,
is every keyword as a tree; the KEYWORDS field has the last nine used
under it.

**A keyword is still only text.** The tree is drawn from the paths the
frames hold (`greycard_library::keywords::Tree`), so the sidecar, the
XMP, and exports are as they were, and nothing has to agree with the
frames. Two places in the tree are one under `meta::fold`, as two
keywords are, in the spelling met first.

- **The counts are of frames, once each.** A frame with Skye and
  Glencoe is one of Scotland's. No SQL count gives that from paths, so
  every file's keywords are read (`Library::keyword_files`) and tallied
  by place. The frames in hand are counted from their sidecars and left
  out of the index's, so a keyword just added counts before the index
  has its row. The tally is kept until a frame's keywords, the folder,
  or the index changes, and none is made while the section is folded.
- **A box is its own keyword's.** Scotland is unchecked on a frame with
  only `Places/Scotland/Skye`: checking a parent for its child would
  say the frame has a keyword it does not, and a press would then have
  two meanings.
- **A press on a recent keyword does not reorder them**, so the next
  one is where it was. Adding by the field or the tree does.
- **A keyword library is a text file**, `keywords/<name>.txt` beside the
  library: a keyword a line, a tab a level. Lightroom's list is this
  with `[name]` for a keyword not exported and `{name}` for a synonym.
  An import reads the first as a keyword and leaves the second out; our
  own files are read as they are, so a keyword in brackets stays. A
  library is read again before each change is written, for one edited
  outside greycard. Which is open, which parents are open, and the
  recent ones are in `keywords/state.json`; lost, only those are.
- **A rename reaches every frame the index knows.** Those in hand go by
  the culling keys' path; the rest are read and written on a thread, as
  a record of an export is (`rename_on_disk`), watched for a share that
  stops. A frame a folder brings in hand meanwhile is renamed there when
  the thread lands. Every keyword library, the open parents, and the
  recent ones follow. It asks first with the count.
- **A rename is followed by every filter that names the keyword**: the
  bar's, the saved ones, and the smart collections', their chips and
  their `keyword=` and `keyword!=` terms. Left behind they would show
  nothing and not say why. `keyword:` and bare words look for letters
  rather than a keyword, so they stay as typed.
- **The filter's Keyword column is the same tree**, over the frames the
  rest of the filter leaves, drawn with the Date column's rows. A pick
  on a parent already took what is under it; the flat list only gave a
  parent some frame had for itself. The column draws every row, so it
  keeps its 200, the most used first, counted after the closed parents.
  Show frames is a pick there rather than a term typed, which any
  keyword can be: the grammar has no way to write a quote and a space
  in one value (`6" lens`).
- **A rename is no step of culling's undo.** Undo holds the frames in
  hand, and would put back some frames and not the rest.
- **A frame offline is skipped and counted**, and keeps the old keyword.
  Refusing the rename until every drive is back would make it
  impossible for a library with an archive on a shelf. The old keyword
  is still in the tree, and a second rename finishes it.

Left for later: parents that only organize and stay out of exports, and
aliases. Both have marks in Lightroom's list, so the file has room.
