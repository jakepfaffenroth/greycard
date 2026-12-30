# Favorite sections across Edit, Effects and Film

An edit often goes back and forth between the light, the film stock
and the grain. Right-click a heading to add the section to Favorites
or remove it. A tip names the command. A star that appeared on hover
was easy to hit while opening a section. In Favorites that took the
section away, leaving no way to put it back without changing tabs.

## Favorites is a custom tab

Favorites is a custom tab (custom-tabs.md) that every user has, with
the id `favorites`. It is made at first load, empty and hidden: it
waits in the strip's group of hidden tabs. Nobody who never adds a
section sees a new tab.

The menu of a section's heading puts the section at the end of the
tab, or takes it out. Adding one while the tab is hidden also shows
it, so a section is never lost. Taking out the last one leaves the tab
where it is. Only the user hides it: from the strip's menu, from Settings'
Tabs page, or by dragging it into the hidden group. It cannot be
renamed or removed. Its name is the translated word, not one typed.

Everything else is a custom tab's. Its sections can be chosen and
ordered on Settings' Tabs page, from the strip's menu, or by
dragging headings. It can have its own key on Settings' Keys page.

A first version kept Favorites as a list of its own, with a tab that
came and went with its first and last section. That made two ways to
store a tab and two ways to show one. It also took the choice away
from the user: the heading decided whether the tab was on the strip.
As a custom tab, Favorites is stored, ordered, hidden and drawn like
the others, and only the user takes it off the strip.

A list made under the first version (`favorite_sections` in the
settings) is read once into the tab, the first time the layout loads
without it. With something in that list the tab starts on show.

## A selection, not a permutation

The order of favorites is a selection. The built-in section orders
are permutations: on load they fill in missing names so a new section
is never lost. Doing that here would add everything the user left
out. A custom tab's list already works this way: duplicates and
unknown names are dropped, nothing is filled in, and Reset section
order leaves it alone.

## Same controls, whole frame

One stack renders the tab. The bindings, folds, resets and undo
history belong to the original controls. Adding a section never writes
a frame edit, changes processing order or adds anything to a sidecar.
Favorites always edits the whole frame. A mask's Grain shares a name
with the picture's but not its target; the mask controls are never
choices, and Masks' headings have no such menu. Crop and Retouch also own
modes on the picture, not just sections, and keep their own tabs.
The menu is on Edit, Effects, Film and custom-tab sections.

A hidden Favorites never shows as a faded tab that holds edits. Its
sections are shown on their own tabs, so it would only repeat them.
For the same reason a section does not count as on show because a
hidden Favorites holds it.

## What has to be present

The button for a dropper must be present while it is armed. Removing
its section from the tab on show takes the dropper down, just as
leaving the tab does. Curve histograms and look previews likewise
depend on the section being present, not just the tab being open.
