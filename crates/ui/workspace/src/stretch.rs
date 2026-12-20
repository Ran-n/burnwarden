/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 01:00:20.583115
+ Revised: 	2026/12/20 01:09:49.505307
*/

//! Makes room for the bars at the top: the window grows by their height when they show and shrinks
//! back when they go, so nothing under them is ever cut off and the size the person chose is kept.
//! A window with no room below moves up by what is missing, and back down afterwards; one as tall as
//! its screen stays so.

use std::time::Duration;

use desktop::WindowSpan;
use gpui_kit::{App, Global, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

const LOG: &str = "burnwarden::workspace";
/// How often a window being dragged is looked at again: the drag would undo a resize made meanwhile.
const DRAG_POLL: Duration = Duration::from_millis(100);

/// What the bars added to the window.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Stretch {
    /// Logical pixels of height asked for last, so a window that can't be resized is asked once.
    wanted: f32,
    /// Logical pixels of height the window has been given.
    grown: f32,
    lift: Lift,
}

impl Global for Stretch {}

/// How far the window was moved up, in physical pixels, and the top that gave it: moved since by
/// the person, it isn't moved back.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Lift {
    by: i32,
    top: i32,
}

/// The height the bars add to the window now, in logical pixels: not part of the size to remember.
pub fn grown_by(cx: &App) -> f32 {
    cx.try_global::<Stretch>().map_or(0., |stretch| stretch.grown)
}

/// How far the bars moved the window up, in logical pixels: not part of the place to remember. 0
/// once the person has moved it.
pub fn lifted_by(window: &Window, cx: &App) -> f32 {
    let Some(lift) = cx.try_global::<Stretch>().map(|stretch| stretch.lift).filter(|lift| lift.by > 0) else {
        return 0.;
    };
    let top = native_handle(window).and_then(|hwnd| desktop::window_span(hwnd).ok()).map(|span| span.top);
    if top == Some(lift.top) { lift.by as f32 / window.scale_factor() } else { 0. }
}

fn native_handle(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => Some(handle.hwnd.get()),
        _ => None,
    }
}

/// Gives the window `wanted` logical pixels of height over its own. A maximized window has all the
/// room there is; it is fitted once it is back to a size of its own.
pub fn fit(wanted: f32, window: &Window, cx: &mut App) {
    let stretch = *cx.default_global::<Stretch>();
    if window.is_maximized() || window.is_fullscreen() || (stretch.wanted - wanted).abs() < 0.5 {
        return;
    }
    let Some(hwnd) = native_handle(window) else { return };
    let scale = window.scale_factor();
    cx.global_mut::<Stretch>().wanted = wanted;
    // From a task of its own: the resize reaches GPUI's window procedure at once, which must not
    // happen mid-update.
    cx.spawn(async move |cx| {
        while desktop::is_being_dragged(hwnd) {
            cx.background_executor().timer(DRAG_POLL).await;
        }
        let stretch = cx.update(|cx| *cx.global::<Stretch>());
        // A newer wish made during a drag has its own task.
        if stretch.wanted != wanted {
            return;
        }
        match resize(hwnd, scale, stretch) {
            Ok(resized) => cx.update(|cx| cx.set_global(resized)),
            Err(error) => tracing::error!(target: LOG, %error, "the window couldn't make room for its bars"),
        }
    })
    .detach();
}

/// Resizes the window to what `stretch` wants; `stretch` with what it was really given.
fn resize(hwnd: isize, scale: f32, stretch: Stretch) -> std::io::Result<Stretch> {
    let physical = |height: f32| (height * scale).round() as i32;
    let by = physical(stretch.wanted) - physical(stretch.grown);
    let before = desktop::window_span(hwnd)?;
    let (span, lift) = stretched(before, by, stretch.lift);
    desktop::set_window_span(hwnd, span.top, span.height)?;
    let given = span.height - before.height;
    let grown = if given == by { stretch.wanted } else { stretch.grown + given as f32 / scale };
    Ok(Stretch { grown, lift, ..stretch })
}

/// `span` taller (or lower, for a negative `by`), kept on its screen.
fn stretched(span: WindowSpan, by: i32, lift: Lift) -> (WindowSpan, Lift) {
    let lifted = if lift.top == span.top { lift.by } else { 0 };
    let above = (span.top - span.screen_top).max(0);
    let below = (span.screen_bottom - span.top - span.height).max(0);
    // No more than the screen has room for; what is missing below is taken above.
    let by = by.min(above + below);
    let up = if by > 0 { (by - below).max(0) } else { -lifted.min(-by) };
    let top = span.top - up;
    (WindowSpan { top, height: span.height + by, ..span }, Lift { by: lifted + up, top })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPAN: WindowSpan = WindowSpan { top: 100, height: 300, screen_top: 0, screen_bottom: 1000 };

    #[test]
    fn with_room_below_only_the_height_changes() {
        let (grown, lift) = stretched(SPAN, 40, Lift::default());
        assert_eq!(grown, WindowSpan { height: 340, ..SPAN });
        assert_eq!(stretched(grown, -40, lift).0, SPAN);
    }

    #[test]
    fn at_the_bottom_it_moves_up_and_back() {
        let low = WindowSpan { top: 690, ..SPAN };
        let (grown, lift) = stretched(low, 40, Lift::default());
        assert_eq!((grown.top, grown.height), (660, 340));
        assert_eq!(stretched(grown, -40, lift).0, low);
    }

    #[test]
    fn a_window_moved_meanwhile_stays_where_it_was_put() {
        let (grown, lift) = stretched(WindowSpan { top: 690, ..SPAN }, 40, Lift::default());
        let moved = WindowSpan { top: 200, ..grown };
        assert_eq!(stretched(moved, -40, lift).0, WindowSpan { top: 200, height: 300, ..SPAN });
    }

    #[test]
    fn it_never_outgrows_the_screen_nor_pulls_back_a_hanging_window() {
        let tall = WindowSpan { top: 10, height: 985, ..SPAN };
        assert_eq!(stretched(tall, 40, Lift::default()).0, WindowSpan { top: 0, height: 1000, ..SPAN });
        let full = WindowSpan { top: 0, height: 1000, ..SPAN };
        assert_eq!(stretched(full, 40, Lift::default()).0, full);
        let hanging = WindowSpan { top: 900, ..SPAN };
        assert_eq!(stretched(hanging, 40, Lift::default()).0.top, 860);
    }
}
