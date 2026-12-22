/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 14:11:02.399793
+ Revised: 	2026/12/22 19:55:58.227158
*/

//! A picture that plays a short animation once when asked (a click), drawn frame by frame from
//! SVG: GPUI's SVG renderer runs no CSS or SMIL animation, so each frame is an SVG of its own,
//! made for the moment, and drawn at the exact device-pixel size it is shown at. At rest, and once
//! the animation ends, the caller shows its still picture.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use gpui_kit::component::ActiveTheme;
use gpui_kit::{AnyElement, App, IntoElement, Pixels, RenderImage, Styled, Window, img};

use crate::vector_picture::{device_side, rasterize};

/// The colours a frame is drawn for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
}

/// Makes the SVG of the frame at `progress` (0 at the start, 1 at the end) for a scheme.
pub type FrameSvg = fn(progress: f32, scheme: Scheme) -> String;

/// How often a new frame is drawn while playing.
const FRAME: Duration = Duration::from_micros(16_667);

/// How many times any picture was asked to play, played or not: the test driver shows it, so a
/// case can tell a click that landed from one that missed.
static PLAYS_ASKED: AtomicU32 = AtomicU32::new(0);

/// How many times any picture was asked to play since the app started.
pub fn plays_asked() -> u32 {
    PLAYS_ASKED.load(Ordering::Relaxed)
}

/// One animation, played on demand; meant to live in a `static`.
pub struct AnimatedPicture {
    name: &'static str,
    duration: Duration,
    frame: FrameSvg,
    playing: Mutex<Option<Playing>>,
}

struct Playing {
    started: Instant,
    shown: Option<Shown>,
}

/// The frame last drawn, and what it was drawn for.
struct Shown {
    key: FrameKey,
    image: Option<Arc<RenderImage>>,
}

#[derive(PartialEq, Eq)]
struct FrameKey {
    step: u128,
    side: u32,
    scheme: Scheme,
}

impl AnimatedPicture {
    /// An animation `duration` long, each frame made by `frame`; `name` only labels log lines.
    pub const fn new(name: &'static str, duration: Duration, frame: FrameSvg) -> Self {
        Self { name, duration, frame, playing: Mutex::new(None) }
    }

    /// Starts it from the beginning, unless it is already playing or the system asks for reduced
    /// motion. The caller refreshes the window so the first frame shows.
    pub fn play(&self, cx: &App) {
        PLAYS_ASKED.fetch_add(1, Ordering::Relaxed);
        if cx.reduce_motion() {
            tracing::debug!(picture = self.name, "reduced motion: the animation is not played");
            return;
        }
        let mut playing = self.lock();
        if playing.is_none() {
            *playing = Some(Playing { started: Instant::now(), shown: None });
        }
    }

    /// The frame for now, `side` logical pixels square in the theme's scheme, while it plays,
    /// asking the window for the next frame; `None` at rest, when the still picture shows.
    pub fn frame(&self, side: Pixels, window: &mut Window, cx: &App) -> Option<AnyElement> {
        let scheme = if cx.theme().is_dark() { Scheme::Dark } else { Scheme::Light };
        let mut guard = self.lock();
        let playing = guard.as_mut()?;
        let elapsed = playing.started.elapsed();
        if elapsed >= self.duration {
            let ended = guard.take().and_then(|playing| playing.shown).and_then(|shown| shown.image);
            self.free(ended, window);
            return None;
        }
        let key = FrameKey {
            step: elapsed.as_nanos() / FRAME.as_nanos(),
            side: device_side(side, window.scale_factor()),
            scheme,
        };
        if playing.shown.as_ref().is_none_or(|shown| shown.key != key) {
            let progress = elapsed.as_secs_f32() / self.duration.as_secs_f32();
            let image = rasterize(&cx.svg_renderer(), (self.frame)(progress, scheme).as_bytes(), key.side)
                .inspect_err(|error| tracing::error!(picture = self.name, %error, "drawing a frame failed"))
                .ok();
            let old = playing.shown.replace(Shown { key, image }).and_then(|shown| shown.image);
            self.free(old, window);
        }
        window.request_animation_frame();
        let image = playing.shown.as_ref().and_then(|shown| shown.image.clone())?;
        Some(img(image).size(side).flex_none().into_any_element())
    }

    /// Frees a frame no longer shown from the GPU atlas.
    fn free(&self, image: Option<Arc<RenderImage>>, window: &mut Window) {
        if let Some(image) = image
            && let Err(error) = window.drop_image(image)
        {
            tracing::warn!(picture = self.name, %error, "freeing an animation frame failed");
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Playing>> {
        // The state holds no invariant a panic could break, so a poisoned lock is still usable.
        self.playing.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
