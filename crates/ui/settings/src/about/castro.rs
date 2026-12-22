/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 14:11:02.360987
+ Revised: 	2026/12/22 14:11:02.360987
*/

//! Breren's logo forming, played when it is clicked on the About page: the hillfort's huts settle
//! first (the centre, then the rest out of order), then the ramparts trace in from the inside out.
//! The same timing as Breren's own animated logo (`breren-logo-animated.svg`, CSS keyframes, which
//! GPUI can't play), ending exactly as the still logo.

use std::sync::LazyLock;
use std::time::Duration;

use ui::Scheme;

/// How long it plays: the outer rampart ends at 4.3 s.
pub const DURATION: Duration = Duration::from_millis(4300);

/// A rampart: its path, stroke width, whether its ends are round, and when it draws (seconds).
struct Rampart {
    path: &'static str,
    width: u32,
    is_round: bool,
    delay: f32,
}

const DRAW_SECONDS: f32 = 1.1;
const POP_SECONDS: f32 = 0.45;

const RAMPARTS: [Rampart; 3] = [
    Rampart {
        path: "M 225.3 185.4 Q 256.0 176.2 288.3 183.8 Q 320.5 191.5 325.9 223.7 Q 331.2 256.0 325.1 287.5 Q 318.9 318.9 287.5 328.5 Q 256.0 338.1 222.9 330.1 Q 189.9 322.1 186.5 289.1 Q 183.0 256.0 188.9 225.3 Q 194.8 194.8 225.3 185.4 Z",
        width: 19,
        is_round: false,
        delay: 1.4,
    },
    Rampart {
        path: "M 212.5 128.8 Q 256.0 121.5 300.2 127.9 Q 344.5 134.2 361.0 175.4 Q 377.4 216.6 386.1 258.9 Q 394.7 301.1 365.6 333.9 Q 336.4 366.7 296.2 387.7 Q 256.0 408.8 219.2 383.1 Q 182.2 357.5 150.9 329.0 Q 119.4 300.3 124.8 257.7 Q 130.3 215.2 149.5 175.6 Q 168.9 136.1 212.5 128.8 Z",
        width: 26,
        is_round: false,
        delay: 2.3,
    },
    Rampart {
        path: "M 191.0 68.5 Q 256.0 59.9 321.7 67.6 Q 387.3 75.2 412.8 136.1 Q 438.2 196.8 449.0 259.5 Q 459.8 322.2 417.5 371.3 Q 375.2 420.2 315.6 452.1 Q 256.0 484.0 200.4 446.5 Q 144.7 409.1 97.4 366.0 Q 50.0 322.9 55.5 257.7 Q 60.8 192.6 93.4 134.8",
        width: 32,
        is_round: true,
        delay: 3.2,
    },
];

/// The huts: centre, radius, and when each settles (seconds).
const HUTS: [(f32, f32, f32, f32); 6] = [
    (256.0, 216.7, 15.6, 0.4),
    (291.5, 244.4, 12.0, 0.7),
    (280.2, 289.3, 13.2, 0.25),
    (235.2, 284.7, 10.8, 0.85),
    (215.2, 242.7, 14.4, 0.55),
    (256.0, 256.0, 18.0, 0.1),
];

/// The still logo's colours: outer, middle, inner rampart, then the huts.
fn colours(scheme: Scheme) -> [&'static str; 4] {
    match scheme {
        Scheme::Light => ["#33302e", "#4a4542", "#635d59", "#6b4423"],
        Scheme::Dark => ["#b0a696", "#a39d95", "#928878", "#c9944f"],
    }
}

/// Each rampart's length, measured once from its curves.
static LENGTHS: LazyLock<[f32; 3]> = LazyLock::new(|| RAMPARTS.map(|rampart| path_length(rampart.path)));

/// The length of a path of `M` then `Q` segments (and an optional `Z` back to the start).
fn path_length(path: &str) -> f32 {
    let numbers: Vec<f32> = path.split_whitespace().filter_map(|word| word.parse().ok()).collect();
    let (start, mut from) = ((numbers[0], numbers[1]), (numbers[0], numbers[1]));
    let mut length = 0.;
    let (segments, _) = numbers[2..].as_chunks::<4>();
    for &[control_x, control_y, to_x, to_y] in segments {
        let (control, to) = ((control_x, control_y), (to_x, to_y));
        let point = |u: f32| {
            let v = 1. - u;
            (
                v * v * from.0 + 2. * v * u * control.0 + u * u * to.0,
                v * v * from.1 + 2. * v * u * control.1 + u * u * to.1,
            )
        };
        length += (1..=64).map(|i| distance(point((i - 1) as f32 / 64.), point(i as f32 / 64.))).sum::<f32>();
        from = to;
    }
    if path.ends_with('Z') { length + distance(from, start) } else { length }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// CSS `cubic-bezier(x1, y1, x2, y2)` at time `t` (0…1).
fn cubic_bezier((x1, y1, x2, y2): (f32, f32, f32, f32), t: f32) -> f32 {
    let curve = |a: f32, b: f32, s: f32| 3. * (1. - s) * (1. - s) * s * a + 3. * (1. - s) * s * s * b + s * s * s;
    // x(s) rises steadily from 0 to 1, so halving finds the s whose x is t.
    let (mut low, mut high) = (0_f32, 1_f32);
    for _ in 0..32 {
        let middle = (low + high) / 2.;
        if curve(x1, x2, middle) < t { low = middle } else { high = middle }
    }
    curve(y1, y2, (low + high) / 2.)
}

/// How far an animation `seconds` long that starts at `delay` has gone at `now`, 0…1, eased.
fn eased(now: f32, delay: f32, seconds: f32, easing: (f32, f32, f32, f32)) -> f32 {
    let t = ((now - delay) / seconds).clamp(0., 1.);
    if t <= 0. || t >= 1. { t } else { cubic_bezier(easing, t) }
}

/// The SVG of the frame at `progress`, in the scheme's colours.
pub fn frame(progress: f32, scheme: Scheme) -> String {
    let now = progress * DURATION.as_secs_f32();
    let [outer, middle, inner, hut_colour] = colours(scheme);
    let ramparts: String = RAMPARTS
        .iter()
        .zip(LENGTHS.iter())
        .zip([inner, middle, outer])
        .map(|((rampart, length), stroke)| traced(rampart, *length, stroke, now))
        .collect();
    let huts: String = HUTS.iter().map(|hut| settled(*hut, hut_colour, now)).collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">{ramparts}{huts}</svg>"#
    )
}

/// A rampart as far as it is traced at `now`; nothing before it starts, the plain still path once done.
fn traced(rampart: &Rampart, length: f32, stroke: &str, now: f32) -> String {
    let drawn = eased(now, rampart.delay, DRAW_SECONDS, (0.65, 0., 0.35, 1.));
    if drawn <= 0. {
        return String::new();
    }
    let cap = if rampart.is_round { r#" stroke-linecap="round""# } else { "" };
    let dash = if drawn >= 1. {
        String::new()
    } else {
        format!(r#" stroke-dasharray="{length:.1} {length:.1}" stroke-dashoffset="{:.1}""#, length * (1. - drawn))
    };
    format!(r#"<path d="{}" fill="none" stroke="{stroke}" stroke-width="{}"{cap}{dash}/>"#, rampart.path, rampart.width)
}

/// A hut as grown at `now`: it pops up a little past its size, then settles.
fn settled((x, y, radius, delay): (f32, f32, f32, f32), colour: &str, now: f32) -> String {
    let grown = eased(now, delay, POP_SECONDS, (0.34, 1.56, 0.64, 1.));
    let opacity = grown.clamp(0., 1.);
    if opacity <= 0. {
        return String::new();
    }
    format!(r#"<circle cx="{x}" cy="{y}" r="{:.2}" fill="{colour}" opacity="{opacity:.2}"/>"#, radius * grown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_empty_and_ends_whole() {
        assert!(!frame(0., Scheme::Light).contains("<path") && !frame(0., Scheme::Light).contains("<circle"));
        let end = frame(1., Scheme::Light);
        assert_eq!((end.matches("<path").count(), end.matches("<circle").count()), (3, 6));
        assert!(!end.contains("dasharray") && !end.contains("opacity=\"0"));
    }

    #[test]
    fn huts_settle_before_the_ramparts_trace_inside_out() {
        let at = |seconds: f32| frame(seconds / DURATION.as_secs_f32(), Scheme::Light);
        assert!(at(1.2).contains("<circle") && !at(1.2).contains("<path"));
        assert_eq!(at(2.).matches("<path").count(), 1, "the inner rampart first");
        assert_eq!(at(3.).matches("<path").count(), 2);
        assert!(at(3.9).contains("dasharray"), "the outer one still tracing");
    }

    #[test]
    fn the_dark_scheme_uses_the_dark_logos_colours() {
        assert!(frame(1., Scheme::Dark).contains("#b0a696") && !frame(1., Scheme::Dark).contains("#33302e"));
    }

    #[test]
    fn lengths_and_easing_are_measured_right() {
        // A straight quadratic from (0,0) to (10,0), closed back: 20.
        assert!((path_length("M 0 0 Q 5 0 10 0 Z") - 20.).abs() < 0.01);
        let linear = (0.25, 0.25, 0.75, 0.75);
        assert!((cubic_bezier(linear, 0.3) - 0.3).abs() < 0.001);
        assert!(cubic_bezier((0.34, 1.56, 0.64, 1.), 0.6) > 1., "the pop overshoots");
    }
}
