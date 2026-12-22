/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.157580
+ Revised: 	2026/12/22 14:29:14.603027
*/

//! What the driver reports: the app's state, the theme's colour tokens and the window's size.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla};
use serde_json::{Value, json};
use update::Status;
use updates_ui::{Phase, Stage};

use super::Driver;
use super::privacy::{find_personal, personal_words};

/// The state as JSON; refused when anything in it names the person running the tests.
pub fn of(driver: &Driver, cx: &mut App) -> Result<Value, String> {
    let window = match driver.window.read(cx).window() {
        Some(open) => open
            .update(cx, |_, window, _| {
                let (size, scale) = (window.viewport_size(), window.scale_factor());
                json!({ "width": f32::from(size.width), "height": f32::from(size.height), "scale": scale })
            })
            .map_err(|error| error.to_string())?,
        None => Value::Null,
    };
    let tray_area = driver
        .window
        .read(cx)
        .tray_area()
        .map(|area| json!({ "x": area.x, "y": area.y, "width": area.width, "height": area.height }));
    let colors = colors(cx);
    let session = driver.session.read(cx);
    let updater = driver.updater.read(cx);
    let state = json!({
        "ok": true,
        "settings": serde_json::to_value(session.settings()).map_err(|error| error.to_string())?,
        "language": session.language().code(),
        "notice": session.notice().map(|notice| format!("{notice:?}")),
        "meter": meter_state(session.meter()),
        "reset": reset_state(session),
        "promotions": session.promotions().len(),
        "has_tray": session.has_tray(),
        "tray_area": tray_area,
        "update": update_state(updater),
        "colors": colors,
        "window": window,
    });
    impersonal(state, &personal_words())
}

/// `state` when none of `words` is in it. With no word to look for the check would pass anything,
/// so nothing is captured then.
fn impersonal(state: Value, words: &[String]) -> Result<Value, String> {
    if words.is_empty() {
        return Err("the account and profile names are unknown, so nothing personal can be ruled out".to_owned());
    }
    match find_personal(&state, words) {
        Some(word) => {
            Err(format!("personal data in the app's state ({} characters); nothing may be captured", word.len()))
        }
        None => Ok(state),
    }
}

fn meter_state(meter: &session::MeterState) -> Value {
    json!({
        "limits": meter.report.as_ref().map_or(0, |report| report.limits.len()),
        "has_credits": meter.report.as_ref().is_some_and(|report| report.credits.is_some()),
        "has_account": meter.account.is_some(),
        "problem": meter.problem.as_ref().map(|problem| format!("{problem:?}")),
        "shown_problem": meter.shown_problem().map(|problem| format!("{problem:?}")),
        "refreshing": meter.is_refreshing,
        "refreshes": meter.refreshes,
    })
}

fn reset_state(session: &session::Session) -> Value {
    let state = match session.reset_use() {
        session::ResetUse::Idle => "idle".to_owned(),
        session::ResetUse::Confirming(_) => "confirming".to_owned(),
        session::ResetUse::Using(_) => "using".to_owned(),
        session::ResetUse::Checking(_) => "checking".to_owned(),
        session::ResetUse::Used { .. } => "used".to_owned(),
        session::ResetUse::Failed(error) => format!("failed {error:?}"),
    };
    let max_percent = session
        .meter()
        .report
        .as_ref()
        .map(|report| report.limits.iter().map(|limit| limit.percent).fold(0., f64::max));
    json!({
        "offered": session.usable_reset().and_then(|grant| grant.id.clone()),
        "state": state,
        "max_percent": max_percent,
    })
}

fn update_state(updater: &updates_ui::Updater) -> Value {
    let status = match updater.status() {
        None => "not_checked".to_owned(),
        Some(Status::Available(offer)) => format!("available {}", offer.release.version),
        Some(other) => format!("{other:?}"),
    };
    let phase = match updater.phase() {
        Phase::Idle => "idle".to_owned(),
        Phase::Downloading { version, stage: Stage::Fetching, .. } => format!("downloading {version}"),
        Phase::Downloading { version, stage: Stage::Installing, .. } => format!("installing {version}"),
        Phase::Installed { version } => format!("installed {version}"),
    };
    json!({
        "status": status,
        "phase": phase,
        "checking": updater.is_checking(),
        "problem": updater.problem().map(|problem| format!("{problem:?}")),
    })
}

fn hex(color: Hsla) -> String {
    let rgb = color.to_rgb();
    let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", channel(rgb.r), channel(rgb.g), channel(rgb.b))
}

/// The theme tokens tests look for in captures.
fn colors(cx: &App) -> Value {
    let theme = cx.theme();
    json!({
        "background": hex(theme.background),
        "foreground": hex(theme.foreground),
        "primary": hex(theme.primary),
        "accent": hex(theme.accent),
        "danger": hex(theme.danger),
        "border": hex(theme.border),
        "warning": hex(theme.warning),
        "gold_text": hex(ui::gold_text(cx)),
        "muted": hex(theme.muted),
        "muted_foreground": hex(theme.muted_foreground),
        "success": hex(theme.success),
        "group_box": hex(theme.group_box),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_state_is_given_only_when_it_can_be_checked_and_is_clean() {
        let words = ["alex".to_owned()];
        assert!(impersonal(json!({"a":"fine"}), &words).is_ok());
        assert!(impersonal(json!({"a":"C:\\Users\\Alex"}), &words).is_err());
        assert!(impersonal(json!({"a":"fine"}), &[]).is_err(), "no names: nothing can be ruled out");
    }
}
