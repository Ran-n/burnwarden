/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:58:10.118105
+ Revised: 	2026/12/15 14:27:29.145673
*/

//! A limit as an arc gauge, drawn like the app icon's: a 240° track open at the
//! bottom, filled clockwise from the lower left. Beyond the fill, past a small gap, a faint arc can
//! show where the limit ends at the pace used so far; past the end it turns to the warning colour.

use gpui_kit::{
    AnyElement, App, Bounds, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, Point, Styled, Window, canvas, div,
    point, px,
};

/// Where the arc starts, clockwise from three o'clock on screen: the lower left.
const START_DEGREES: f32 = 150.;
const SWEEP_DEGREES: f32 = 240.;
/// The track's thickness as a share of the gauge's width (about 8 px on the 84 px gauge).
const STROKE_SHARE: f32 = 0.094;
/// How far above the circle's centre the figure sits, as a share of the radius. The arc's drawn
/// middle (a quarter radius up) looks too high: the eye takes the ring as closing around the
/// centre, so the figure goes just above it, clear of the caption between the ends.
const FIGURE_LIFT_SHARE: f32 = 0.08;
/// Pixels of track left bare between the fill's round end and the pace arc's, so the two read apart
/// whatever their colours (an amber fill and an amber run-out arc would otherwise merge).
const PACE_GAP: f32 = 3.;

#[derive(Debug, Clone, Copy)]
pub struct GaugeColors {
    pub track: Hsla,
    pub fill: Hsla,
    /// The faint arc to where the pace ends, when it ends under the cap.
    pub projection: Hsla,
    /// The arc when the pace runs past the cap, in a clean amber of its own: it fills the track from
    /// past the fill's end to the track's end.
    pub overrun: Hsla,
}

/// What a gauge shows: the share used, and where the pace ends when it can be judged (percent,
/// over 100 when it runs out first).
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    pub percent: f64,
    pub projected: Option<f64>,
}

/// What sits inside the gauge: `figure` in the middle of the arc as seen, `caption` in the gap
/// between its ends.
pub struct Inside {
    pub figure: AnyElement,
    pub caption: AnyElement,
}

/// A square gauge `size` wide.
pub fn render(reading: Reading, colors: GaugeColors, size: f32, inside: Inside) -> AnyElement {
    let radius = radius_for(size);
    let lift = radius * FIGURE_LIFT_SHARE;
    // The ends sit `radius · sin 30°` below the centre; the caption is centred on them.
    let ends = size / 2. + radius * START_DEGREES.to_radians().sin();
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .child(
            canvas(|_, _, _| (), move |bounds, (), window, _: &mut App| paint(bounds, reading, colors, window))
                .absolute()
                .size_full(),
        )
        .child(centred(px(size / 2. - lift), inside.figure))
        .child(centred(px(ends), inside.caption))
        .into_any_element()
}

/// `child` centred across the gauge, with its own middle `at` from the top.
fn centred(at: Pixels, child: AnyElement) -> AnyElement {
    // A zero-height row at `at`, whose child is centred on it both ways.
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(at)
        .h(px(0.))
        .flex()
        .items_center()
        .justify_center()
        .child(child)
        .into_any_element()
}

fn stroke_for(size: f32) -> f32 {
    size * STROKE_SHARE
}

fn radius_for(size: f32) -> f32 {
    size / 2. - stroke_for(size) / 2. - 1.
}

/// A percentage as a share of the track, within it.
fn share_of(percent: f64) -> f32 {
    (percent.clamp(0., 100.) / 100.) as f32
}

fn paint(bounds: Bounds<Pixels>, reading: Reading, colors: GaugeColors, window: &mut Window) {
    let size = f32::from(bounds.size.width.min(bounds.size.height));
    let (center, radius, stroke) = (bounds.center(), radius_for(size), stroke_for(size));
    arc(window, Arc { center, radius, stroke, start: 0., sweep: SWEEP_DEGREES }, colors.track);
    let share = share_of(reading.percent);
    if let Some(projected) = reading.projected {
        let color = if projected > 100. { colors.overrun } else { colors.projection };
        if let Some((start, sweep)) = pace_span(reading.percent, projected, size) {
            arc(window, Arc { center, radius, stroke, start, sweep }, color);
        }
    }
    if share > 0. {
        // A sliver stays visible however small the share.
        arc(window, Arc { center, radius, stroke, start: 0., sweep: (SWEEP_DEGREES * share).max(2.) }, colors.fill);
    }
}

/// Whether a gauge `size` wide has room to draw the pace's arc: it must end far enough past the
/// fill to clear the fill's round end, the gap and its own round start.
pub fn pace_arc_drawn(percent: f64, projected: f64, size: f32) -> bool {
    pace_span(percent, projected, size).is_some()
}

/// Where the pace's arc starts and how far it sweeps, in degrees along the track.
fn pace_span(percent: f64, projected: f64, size: f32) -> Option<(f32, f32)> {
    let skip = (stroke_for(size) + PACE_GAP) / radius_for(size);
    let start = SWEEP_DEGREES * share_of(percent) + skip.to_degrees();
    let sweep = SWEEP_DEGREES * share_of(projected) - start;
    (sweep > 0.).then_some((start, sweep))
}

#[derive(Clone, Copy)]
struct Arc {
    center: Point<Pixels>,
    radius: f32,
    stroke: f32,
    /// Degrees past the track's start where this arc begins.
    start: f32,
    sweep: f32,
}

impl Arc {
    fn at(self, degrees: f32) -> Point<Pixels> {
        let angle = degrees.to_radians();
        point(self.center.x + px(self.radius * angle.cos()), self.center.y + px(self.radius * angle.sin()))
    }
}

/// A stroked arc with round ends.
fn arc(window: &mut Window, arc: Arc, color: Hsla) {
    let begin = START_DEGREES + arc.start;
    let (from, to) = (arc.at(begin), arc.at(begin + arc.sweep));
    let mut path = PathBuilder::stroke(px(arc.stroke));
    path.move_to(from);
    path.arc_to(point(px(arc.radius), px(arc.radius)), px(0.), arc.sweep > 180., true, to);
    paint_built(window, path, color);
    dot(window, from, arc.stroke, color);
    dot(window, to, arc.stroke, color);
}

fn dot(window: &mut Window, at: Point<Pixels>, stroke: f32, color: Hsla) {
    let radius = px(stroke / 2.);
    let (left, right) = (point(at.x - radius, at.y), point(at.x + radius, at.y));
    let mut path = PathBuilder::fill();
    path.move_to(left);
    path.arc_to(point(radius, radius), px(0.), false, true, right);
    path.arc_to(point(radius, radius), px(0.), false, true, left);
    path.close();
    paint_built(window, path, color);
}

fn paint_built(window: &mut Window, path: PathBuilder, color: Hsla) {
    match path.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => tracing::error!(target: "claudemeter::meter", ?error, "gauge path not drawn"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pace_arc_needs_room_past_the_fill() {
        assert!(pace_arc_drawn(20., 50., 84.));
        assert!(!pace_arc_drawn(45., 50., 84.), "too close to the fill to clear it");
        assert!(!pace_arc_drawn(95., 200., 84.), "a runaway pace with no track left");
        assert!(!pace_arc_drawn(50., 40., 84.));
    }
}
