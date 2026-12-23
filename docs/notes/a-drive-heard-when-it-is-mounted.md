# A drive heard when it is mounted

Issue 877: a root on an external SSD, away at launch, stayed offline
after the drive was plugged in, until it was clicked. Nothing told the
window a drive had come: an offline root was looked at again by the
network folders' timer (§188), 10 minutes by default, or by a read of a
view over it, which is what the click made.

**Now**, on a Mac, `roots/volumes.rs` hears NSWorkspace's `didMount` and
`didUnmount`. A mount has the offline roots looked at off the window's
thread, and one that answers comes back as a read of a view brings it
back: watched again, and walked. An unmount takes the roots on that
volume offline at once. A look that lands after another volume has come
or gone is dropped, since it may have seen a drive that has gone.

**Only the offline roots are looked at.** A look at them all would wake
sleeping disks at every mount (Time Machine makes them too), and take
one slower than 3 s to wake for offline.

**Not `willUnmount`.** An unmount can be refused after it, and nothing
says so then: the root would stay offline with its drive there.

**The timer stays.** A share that stalls and recovers is mounted
throughout, and no word comes for it.

**Not done.** Linux and Windows hear nothing yet; a poll on
`/proc/self/mountinfo` and `WM_DEVICECHANGE` would be the ways in. A
drive mounted in the moment the launch's own look at the roots is out
waits for the timer, as does a root that takes over 3 s to answer.
