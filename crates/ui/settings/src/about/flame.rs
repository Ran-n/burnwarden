/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 14:11:02.320479
+ Revised: 	2026/12/22 14:11:02.320479
*/

//! The app icon's animation, played when it is clicked on the About page: the flame flickers like
//! fire (base and body still, small irregular flicker running up the sides and growing towards the
//! tip, which stretches; a slow lean), and the eye blinks twice, closing to rehydrate itself: lids
//! closing fast and opening slower, then the eye looks freshly wet for a moment. It starts and ends
//! at rest, the same as the still icon.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;
use std::time::Duration;

use ui::Scheme;

/// How long it plays.
pub const DURATION: Duration = Duration::from_millis(3000);
/// Flicker rates are scaled by this: below 1, the flame moves more slowly.
const PACE: f32 = 0.75;
/// Where the flame stands and how tall it is, in the icon's 256-unit square.
const BASE: f32 = 210.;
const HEIGHT: f32 = 174.;
/// The eye's middle.
const EYE: (f32, f32) = (128., 160.);
/// Points along each curve of the outline.
const STEPS: usize = 24;

/// The flame's outline at rest, the icon's own curves: a start, then cubic segments.
const START: (f32, f32) = (128., 36.);
const CURVES: [[(f32, f32); 3]; 6] = [
    [(144., 78.), (186., 98.), (186., 150.)],
    [(186., 184.), (160., 210.), (128., 210.)],
    [(96., 210.), (70., 184.), (70., 150.)],
    [(70., 122.), (86., 104.), (99., 86.)],
    [(101., 106.), (108., 118.), (118., 124.)],
    [(112., 96.), (114., 66.), (128., 36.)],
];

static OUTLINE: LazyLock<Vec<(f32, f32)>> = LazyLock::new(|| {
    let mut points = vec![START];
    let mut from = START;
    for [c1, c2, to] in CURVES {
        points.extend((1..=STEPS).map(|i| cubic([from, c1, c2, to], i as f32 / STEPS as f32)));
        from = to;
    }
    points
});

fn cubic([p0, c1, c2, p3]: [(f32, f32); 4], u: f32) -> (f32, f32) {
    let v = 1. - u;
    let along =
        |a: f32, b: f32, c: f32, d: f32| v * v * v * a + 3. * v * v * u * b + 3. * v * u * u * c + u * u * u * d;
    (along(p0.0, c1.0, c2.0, p3.0), along(p0.1, c1.1, c2.1, p3.1))
}

/// 0 below `from`, 1 above `to`, eased between.
fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Where a point of the flame is at `seconds` of flicker, moved by `strength` (0 at rest).
fn shift((x, y): (f32, f32), seconds: f32, strength: f32) -> (f32, f32) {
    let h = ((BASE - y) / HEIGHT).clamp(0., 1.);
    let wave = |amplitude: f32, along: f32, rate: f32, phase: f32| {
        amplitude * (along * y + TAU * rate * seconds + phase).sin()
    };
    let flicker = wave(7.5, 0.06, 6.1, 0.) + wave(4., 0.13, 10.3, 1.7) + wave(2.2, 0.21, 15.7, 0.4);
    let lean = 7. * (TAU * 1.1 * seconds + 0.5).sin();
    let dx = h.powi(2) * flicker + h.powf(2.5) * lean;
    let pulse = |rate: f32, phase: f32| 0.5 + 0.5 * (TAU * rate * seconds + phase).sin();
    let lift = h.powi(3) * (14. * pulse(7.7, 0.) + 7. * pulse(12.1, 2.));
    (x + dx * strength, y - lift * strength)
}

/// The eyelids, 0 open … 1 shut: two blinks, each closing fast and opening slower.
fn lids(progress: f32) -> f32 {
    let one = |at: f32| {
        let d = (progress - at) / 0.12;
        match d {
            d if !(0. ..=1.).contains(&d) => 0.,
            d if d < 0.35 => smooth(0., 0.35, d),
            d => 1. - smooth(0.45, 1., d),
        }
    };
    one(0.30).max(one(0.56))
}

/// How freshly wet the eye looks after each blink: the shine swells, then settles.
fn sheen(progress: f32) -> f32 {
    let one = |at: f32| {
        let d = (progress - at) / 0.16;
        if (0. ..=1.).contains(&d) { (PI * d).sin().powi(2) } else { 0. }
    };
    one(0.39).max(one(0.65))
}

/// The SVG of the frame at `progress`; the icon is the same in both schemes.
pub fn frame(progress: f32, _: Scheme) -> String {
    let seconds = progress * DURATION.as_secs_f32() * PACE;
    let strength = smooth(0., 0.12, progress) * (1. - smooth(0.8, 1., progress));
    let points: Vec<String> =
        OUTLINE.iter().map(|point| shift(*point, seconds, strength)).map(|(x, y)| format!("{x:.1} {y:.1}")).collect();
    let flame = format!("M {} Z", points.join(" L "));
    let (eye_x, eye_y) = shift(EYE, seconds, strength);
    let pulse = 0.5 + 0.25 * (TAU * 9.1 * seconds).sin() + 0.25 * (TAU * 14.7 * seconds + 1.).sin();
    let glow = (f32::from(0xb3_u8) + 44. * pulse * strength).round() as u8;
    let eye = eye(lids(progress), sheen(progress));
    let (dx, dy) = (eye_x - EYE.0, eye_y - EYE.1);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">
  <defs>
    <radialGradient id="lens" cx="0.5" cy="0.38" r="0.62"><stop offset="0" stop-color="#3a2552"/><stop offset="1" stop-color="#150d20"/></radialGradient>
    <linearGradient id="flame" gradientUnits="userSpaceOnUse" x1="0" y1="36" x2="0" y2="210"><stop offset="0" stop-color="#ff{glow:02x}1f"/><stop offset="1" stop-color="#ee3d17"/></linearGradient>
    <clipPath id="ring"><circle cx="128" cy="128" r="106"/></clipPath>
    <clipPath id="almond"><path d="M 92 160 C 104 140 116 132 128 132 C 140 132 152 140 164 160 C 152 180 140 188 128 188 C 116 188 104 180 92 160 Z"/></clipPath>
  </defs>
  <circle cx="128" cy="128" r="112" fill="url(#lens)" stroke="#ff7a1f" stroke-width="12"/>
  <g clip-path="url(#ring)">
    <path d="{flame}" fill="url(#flame)"/>
    <g transform="translate({dx:.2} {dy:.2})">{eye}</g>
  </g>
</svg>"##
    )
}

/// The eye with its lids `shut` (0 open … 1 shut) and its `wet` shine.
fn eye(shut: f32, wet: f32) -> String {
    // The upper lid's edge comes down past the middle; the lower one rises a little to meet it.
    let (upper, lower) = (100. + 84. * shut, 220. - 36. * shut);
    let glint = 4.5 + 2.5 * wet;
    let shine = if wet > 0.02 {
        format!(
            r##"<circle cx="122" cy="166" r="{:.2}" fill="#ffffff" opacity="{wet:.2}"/><path d="M 102 170 Q 128 {:.1} 154 170" fill="none" stroke="#ffffff" stroke-width="2" stroke-linecap="round" opacity="{:.2}"/>"##,
            1. + 1.6 * wet,
            186. - 2. * wet,
            0.55 * wet
        )
    } else {
        String::new()
    };
    let lash = if shut > 0.02 {
        format!(
            r##"<path d="M 164 160 Q 128 {upper:.1} 92 160" fill="none" stroke="#2a1638" stroke-width="{:.1}" stroke-linecap="round" opacity="{:.2}"/>"##,
            2. + 3. * shut,
            (shut * 3.).min(1.)
        )
    } else {
        String::new()
    };
    format!(
        r##"<g clip-path="url(#almond)"><rect x="88" y="128" width="80" height="64" fill="#fff1c2"/><circle cx="128" cy="160" r="15" fill="#2a1638"/><circle cx="133" cy="155" r="{glint:.2}" fill="#ffffff"/>{shine}<path d="M 84 120 L 172 120 L 172 160 L 164 160 Q 128 {upper:.1} 92 160 L 84 160 Z" fill="url(#flame)"/><path d="M 84 200 L 172 200 L 172 160 L 164 160 Q 128 {lower:.1} 92 160 L 84 160 Z" fill="url(#flame)"/></g>{lash}"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_and_ends_at_rest() {
        assert_eq!(frame(0., Scheme::Light), frame(1., Scheme::Light));
        assert!(frame(0., Scheme::Light).contains(r##"<path d="M 128.0 36.0 L "##));
    }

    #[test]
    fn the_flame_moves_and_the_eye_blinks_in_between() {
        assert_ne!(frame(0.2, Scheme::Light), frame(0., Scheme::Light));
        assert!(lids(0.34) > 0.9, "shut in the first blink");
        assert!(lids(0.6) > 0.9, "shut in the second blink");
        assert_eq!((lids(0.), lids(0.5), lids(1.)), (0., 0., 0.));
        assert!(sheen(0.47) > 0.5 && sheen(0.1) == 0.);
    }

    #[test]
    fn the_base_stays_put_while_the_tip_moves() {
        let base = shift((128., BASE), 0.3, 1.);
        assert!((base.0 - 128.).abs() < 0.01 && (base.1 - BASE).abs() < 0.01);
        let tips: Vec<_> = (0..10).map(|i| shift(START, i as f32 * 0.05, 1.)).collect();
        assert!(tips.iter().any(|tip| (tip.0 - START.0).abs() > 3.), "the tip flickers");
    }
}
