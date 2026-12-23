//! Volumes mounted and unmounted while the editor runs, and the roots
//! on them (issue 877). On a Mac, by NSWorkspace's notifications;
//! elsewhere nothing is heard yet, and a root comes back by the timer
//! or a read of its view.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::landing::take_offline;
use super::{ROOT_WAIT, offline_of, refresh_view};
use crate::panel::browser::rebuild_browser;
use crate::worker::Worker;
use crate::{App, Shared};

/// Hear of volumes from now on.
pub(crate) fn listen(app: &App) {
    let app = slint::ComponentHandle::as_weak(app);
    heard(move |unmounted| {
        let weak = app.clone();
        on_window(app.clone(), move |state, app, worker| {
            let (token, away) = told(state, app, worker, unmounted.as_deref());
            if away.is_empty() {
                return;
            }
            let look = move || {
                let still = offline_of(&away, ROOT_WAIT);
                let back = away.into_iter().filter(|r| !still.contains(r)).collect();
                on_window(weak, move |state, app, worker| {
                    looked(state, app, worker, token, &back);
                });
            };
            let thread = std::thread::Builder::new().name("greycard volume look".into());
            if let Err(e) = thread.spawn(look) {
                tracing::warn!("library: no thread to look at the roots on: {e}");
            }
        });
    });
}

/// `f` from the event loop's queue, so never inside whatever holds the
/// state now.
fn on_window(
    app: slint::Weak<App>,
    f: impl FnOnce(&Rc<Shared>, &App, &Rc<Worker>) + Send + 'static,
) {
    let _ = slint::invoke_from_event_loop(move || {
        if let (Some(app), Some(state), Some(worker)) = (
            app.upgrade(),
            crate::STATE.with(|s| s.borrow().clone()),
            crate::WORKER.with(|w| w.borrow().clone()),
        ) {
            f(&state, &app, &worker);
        }
    });
}

/// A volume mounted, or the one at `unmounted` gone and its roots
/// offline with it. The other roots offline, for the caller to look at
/// off the window's thread and hand to [`looked`] with the number.
pub(super) fn told(
    state: &Rc<Shared>,
    app: &App,
    worker: &Rc<Worker>,
    unmounted: Option<&Path>,
) -> (u64, Vec<PathBuf>) {
    let (token, gone, offline) = {
        let lib = &mut state.borrow_mut().views.library;
        lib.volume_token += 1;
        let on_it = |r: &&PathBuf| unmounted.is_some_and(|at| r.starts_with(at));
        let gone: HashSet<PathBuf> = lib.roots.list().iter().filter(on_it).cloned().collect();
        (lib.volume_token, gone, lib.offline.clone())
    };
    let away = offline.difference(&gone).cloned().collect();
    take(state, app, worker, &offline | &gone);
    (token, away)
}

/// The look [`told`] asked for, done: `back` are the roots that answer.
/// Dropped when a volume has come or gone since, whose own look
/// takes its place: this one may have seen a drive that has gone.
pub(super) fn looked(
    state: &Rc<Shared>,
    app: &App,
    worker: &Rc<Worker>,
    token: u64,
    back: &HashSet<PathBuf>,
) {
    let offline = {
        let lib = &state.borrow().views.library;
        if lib.volume_token != token {
            return;
        }
        &lib.offline - back
    };
    take(state, app, worker, offline);
}

fn take(state: &Rc<Shared>, app: &App, worker: &Rc<Worker>, offline: HashSet<PathBuf>) {
    {
        let mut st = state.borrow_mut();
        if !take_offline(&mut st, app, worker, offline) {
            return;
        }
        rebuild_browser(&mut st, app);
    }
    // A read already out may have looked before the drive came or went:
    // read once more after it.
    refresh_view(state, app, worker);
}

/// Call `told` on the main thread at every volume mounted, with none,
/// and unmounted, with where it was. `willUnmount` is not heard: an
/// unmount can be refused after it, and nothing says so then.
#[cfg(target_os = "macos")]
fn heard(told: impl Fn(Option<PathBuf>) + Clone + 'static) {
    use objc2_app_kit::{
        NSWorkspace, NSWorkspaceDidMountNotification, NSWorkspaceDidUnmountNotification,
        NSWorkspaceVolumeURLKey,
    };
    use objc2_foundation::{NSNotification, NSURL};

    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    let mounted = {
        let told = told.clone();
        block2::RcBlock::new(move |_: std::ptr::NonNull<NSNotification>| told(None))
    };
    let unmounted = block2::RcBlock::new(move |note: std::ptr::NonNull<NSNotification>| {
        // SAFETY: the center hands over a live notification, and the key
        // is a constant AppKit defines.
        let (note, key) = unsafe { (note.as_ref(), NSWorkspaceVolumeURLKey) };
        let url = note.userInfo().and_then(|i| i.objectForKey(key));
        if let Some(at) = url
            .and_then(|u| u.downcast::<NSURL>().ok())
            .and_then(|u| u.to_file_path())
        {
            told(Some(at));
        }
    });
    // SAFETY: the names are constants AppKit defines. The workspace posts
    // on the main thread and with no queue a block runs where it is
    // posted. The center keeps both blocks for the run.
    unsafe {
        for (name, block) in [
            (NSWorkspaceDidMountNotification, &mounted),
            (NSWorkspaceDidUnmountNotification, &unmounted),
        ] {
            center.addObserverForName_object_queue_usingBlock(Some(name), None, None, block);
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn heard(_told: impl Fn(Option<PathBuf>) + Clone + 'static) {}
