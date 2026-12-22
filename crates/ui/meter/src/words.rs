/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:29.538208
+ Revised: 	2026/12/22 14:29:14.958223
*/

//! What each limit, plan and problem is called on screen.

use chrono::{DateTime, Utc};
use session::ResetUse;
use settings::Language;
use ui::{Text, format_left, format_percent, http_reason, tr, tr_with};
use usage::{Account, Credits, LimitKind, Plan, Promotion, ResetError, UsageError, UsageReport, UsageShare};

/// A surface of the weekly breakdown: product names stay as the service sends them; "other" is
/// translated.
pub fn share_label(language: Language, share: &UsageShare) -> String {
    if share.key == "other" { tr(language, Text::ShareOther).to_owned() } else { share.name.clone() }
}

/// The organisation's name, unless it is only the default one named after the person
/// (`ada@example.com's Organization`), which says nothing the line doesn't already.
pub fn organisation(account: &Account) -> Option<String> {
    let organisation = account.organization.as_deref()?;
    let is_default = [account.email.as_deref(), account.name.as_deref()]
        .into_iter()
        .flatten()
        .any(|owner| organisation.eq_ignore_ascii_case(&format!("{owner}'s Organization")));
    (!is_default).then(|| organisation.to_owned())
}

/// The short name under a gauge, short enough for its width.
pub fn gauge_label(language: Language, kind: &LimitKind) -> String {
    match kind {
        LimitKind::Session => tr(language, Text::GaugeSession).to_owned(),
        LimitKind::Weekly => tr(language, Text::GaugeWeekly).to_owned(),
        LimitKind::WeeklyModel(model) => tr_with(language, Text::GaugeWeeklyModel, &[model]),
        LimitKind::Other(name) => name.replace('_', " "),
    }
}

/// The plan's own name; product names stay as they are.
pub fn plan_name(language: Language, plan: &Plan) -> String {
    match plan {
        Plan::Free => tr(language, Text::PlanNameFree).to_owned(),
        Plan::Pro => "Pro".to_owned(),
        Plan::Max(_) => "Max".to_owned(),
        Plan::Team => "Team".to_owned(),
        Plan::Enterprise => "Enterprise".to_owned(),
        Plan::Other(name) => name.replace('_', " "),
    }
}

/// How many times a plain plan's usage the account has now: the plan's own multiple times a
/// promotion's `boost`; `None` when neither gives one.
pub fn plan_multiple(plan: &Plan, boost: Option<u32>) -> Option<u32> {
    let own = match plan {
        Plan::Max(Some(times)) => Some(*times),
        _ => None,
    };
    match (own, boost) {
        (None, None) => None,
        (own, boost) => Some(own.unwrap_or(1).saturating_mul(boost.unwrap_or(1))),
    }
}

/// A promotion in a short line with the time it has left in every unit: `2× usage · 12d 4h 0m 33s
/// left`. When its end can't be read, or has passed, Anthropic's own (English) headline.
pub fn promotion_line(language: Language, promotion: &Promotion, now: DateTime<Utc>) -> String {
    let left = promotion.ends_at(now).and_then(|end| format_left(language, now, end));
    match (promotion.multiplier(), left) {
        (Some(times), Some(left)) => tr_with(language, Text::PromoLeft, &[&times.to_string(), &left]),
        (None, Some(left)) => tr_with(language, Text::PromoNoMultipleLeft, &[&left]),
        (_, None) => promotion.headline().to_owned(),
    }
}

/// What a usage problem says and what to do about it, in the language.
pub fn problem_text(language: Language, problem: &UsageError) -> String {
    match problem {
        UsageError::SignedOut => tr(language, Text::ProblemSignedOut).to_owned(),
        UsageError::SignInExpired => tr(language, Text::ProblemSignInExpired).to_owned(),
        UsageError::SignInRefused => tr(language, Text::ProblemSignInRefused).to_owned(),
        UsageError::RateLimited => tr(language, Text::ProblemRateLimited).to_owned(),
        UsageError::Unreachable(error) => tr_with(language, Text::ProblemUnreachable, &[&http_reason(language, error)]),
        UsageError::Unreadable(_) => tr(language, Text::ProblemUnreadable).to_owned(),
        UsageError::SignInUnreadable(_) => tr(language, Text::ProblemSignInUnreadable).to_owned(),
    }
}

/// What became of using a reset, in the user's words; `None` while nothing was tried.
pub fn reset_outcome(language: Language, state: &ResetUse) -> Option<String> {
    let text = match state {
        ResetUse::Idle | ResetUse::Confirming(_) => return None,
        ResetUse::Using(_) => tr(language, Text::ResetUsing).to_owned(),
        ResetUse::Checking(_) => tr(language, Text::ResetChecking).to_owned(),
        ResetUse::Used { .. } => tr(language, Text::ResetDone).to_owned(),
        ResetUse::Failed(ResetError::NotSent(problem)) => problem_text(language, problem),
        ResetUse::Failed(ResetError::Unconfirmed(_)) => tr(language, Text::ResetUnconfirmed).to_owned(),
        ResetUse::Failed(ResetError::Refused(reason)) => {
            tr_with(language, Text::ResetRefused, &[tr(language, refusal_reason(reason))])
        }
    };
    Some(text)
}

/// The service's reason for refusing a reset, for the ones with words; the code itself is English
/// in every language, so any other is said plainly and left to the log.
fn refusal_reason(reason: &str) -> Text {
    match reason {
        "not_next_grant" => Text::ReasonResetNotNext,
        usage::NOT_UNDERSTOOD => Text::ReasonResetNotUnderstood,
        "no_grant" | "unknown_grant" | "stale_grant" | "claim_lapsed" => Text::ReasonResetGone,
        other => {
            tracing::info!(target: "burnwarden::meter", reason = other, "a reset refusal with no words yet");
            Text::ReasonResetOther
        }
    }
}

/// Whether credits are on, and if not why, in the user's words where the reason is known.
pub fn credits_state(language: Language, credits: &Credits) -> String {
    if credits.is_enabled {
        return tr(language, Text::CreditsOn).to_owned();
    }
    match credits.disabled_reason.as_deref() {
        Some("out_of_credits") => {
            tr_with(language, Text::CreditsOffReason, &[tr(language, Text::CreditsReasonOutOfCredits)])
        }
        // A reason this version has no words for: the service's code would be English in every
        // language, so it says only "off" and leaves the code to the log.
        Some(other) => {
            tracing::info!(
                target: "burnwarden::meter", reason = other, "credits are off for a reason with no words yet"
            );
            tr(language, Text::CreditsOff).to_owned()
        }
        None => tr(language, Text::CreditsOff).to_owned(),
    }
}

/// The tray tooltip: `BurnWarden — Session 25 % · Week 45 %`, or the name alone before figures arrive.
pub fn tray_summary(language: Language, report: Option<&UsageReport>) -> String {
    let name = tr(language, Text::AppName);
    let Some(report) = report else { return name.to_owned() };
    let figure = |wanted: LimitKind| {
        report
            .limits
            .iter()
            .find(|limit| limit.kind == wanted)
            .map(|limit| format_percent(language, limit.percent))
            .unwrap_or_else(|| "–".to_owned())
    };
    let summary = tr_with(language, Text::TraySummary, &[&figure(LimitKind::Session), &figure(LimitKind::Weekly)]);
    format!("{name} — {summary}")
}

/// `text` with its first letter a capital: a part made to follow another may come first.
pub fn sentence_case(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use usage::{Limit, Money, Severity};

    use super::*;

    const EN: Language = Language::English;

    fn limit(kind: LimitKind, percent: f64) -> Limit {
        Limit { kind, percent, resets_at: None, severity: Severity::Normal }
    }

    #[test]
    fn nothing_is_said_before_a_reset_is_sent() {
        assert_eq!(reset_outcome(EN, &ResetUse::Idle), None);
        assert_eq!(reset_outcome(EN, &ResetUse::Confirming("a".to_owned())), None);
    }

    #[test]
    fn each_outcome_of_a_reset_has_its_words() {
        let used = ResetUse::Used { shown_at_refresh: 1 };
        assert_eq!(reset_outcome(EN, &used).as_deref(), Some("Reset used."));
        let out = ResetUse::Using("a".to_owned());
        assert_eq!(reset_outcome(EN, &out).as_deref(), Some("Using the reset…"));
        let check =
            session::Check { grant_id: "a".to_owned(), left_before: 1, answer: Ok(()), fresh_from: 1, misses: 0 };
        assert_eq!(
            reset_outcome(EN, &ResetUse::Checking(check)).as_deref(),
            Some("Checking whether the reset was used…")
        );
        let wrong = ResetUse::Failed(ResetError::Refused(usage::NOT_UNDERSTOOD.to_owned()));
        assert!(reset_outcome(EN, &wrong).unwrap().contains("didn't understand"));
        let refused = ResetUse::Failed(ResetError::Refused("not_next_grant".to_owned()));
        assert_eq!(
            reset_outcome(Language::Spanish, &refused).as_deref(),
            Some("No se usó el reinicio: el servicio usa sus reinicios en otro orden")
        );
        let unknown = ResetUse::Failed(ResetError::Refused("the service answered 404".to_owned()));
        assert_eq!(reset_outcome(EN, &unknown).as_deref(), Some("The reset wasn't used: the service refused it"));
        let unclear = ResetUse::Failed(ResetError::Unconfirmed("timed out".to_owned()));
        assert!(reset_outcome(EN, &unclear).unwrap().starts_with("It isn't known"));
        let not_sent = ResetUse::Failed(ResetError::NotSent(UsageError::SignInExpired));
        assert_eq!(reset_outcome(EN, &not_sent), Some(problem_text(EN, &UsageError::SignInExpired)));
    }

    #[test]
    fn only_the_other_share_is_translated() {
        let share =
            |key: &str, name: &str| UsageShare { key: key.to_owned(), name: name.to_owned(), percent_of_limit: 1. };
        assert_eq!(share_label(Language::Spanish, &share("other", "Other")), "Otros");
        assert_eq!(share_label(Language::Spanish, &share("claude_code", "Claude Code")), "Claude Code");
        assert_eq!(share_label(EN, &share("", "Cowork")), "Cowork");
    }

    #[test]
    fn a_default_organisation_name_is_left_out() {
        let account = |organization: &str| Account {
            name: Some("Ada".to_owned()),
            email: Some("ada@example.com".to_owned()),
            organization: Some(organization.to_owned()),
            ..Account::default()
        };
        assert_eq!(organisation(&account("ada@example.com's Organization")), None);
        assert_eq!(organisation(&account("Ada's organization")), None);
        assert_eq!(organisation(&account("Breren")).as_deref(), Some("Breren"));
        assert_eq!(organisation(&Account::default()), None);
    }

    #[test]
    fn gauges_have_short_labels() {
        assert_eq!(gauge_label(EN, &LimitKind::Session), "Session");
        assert_eq!(gauge_label(EN, &LimitKind::WeeklyModel("Fable".to_owned())), "Fable week");
        assert_eq!(gauge_label(Language::Spanish, &LimitKind::WeeklyModel("Fable".to_owned())), "Semana Fable");
        assert_eq!(gauge_label(EN, &LimitKind::Other("monthly_tokens".to_owned())), "monthly tokens");
    }

    #[test]
    fn the_plan_shows_its_name_and_multiple() {
        assert_eq!(plan_name(EN, &Plan::Max(Some(5))), "Max");
        assert_eq!(plan_multiple(&Plan::Max(Some(5)), None), Some(5));
        assert_eq!(plan_multiple(&Plan::Max(None), None), None);
        assert_eq!(plan_name(EN, &Plan::Max(None)), "Max");
        assert_eq!(plan_name(Language::Spanish, &Plan::Free), "Gratuito");
        assert_eq!(plan_name(EN, &Plan::Other("edu_plus".to_owned())), "edu plus");
    }

    #[test]
    fn a_promotion_multiplies_the_plans_multiple() {
        assert_eq!(plan_multiple(&Plan::Max(Some(5)), Some(2)), Some(10));
        assert_eq!(plan_multiple(&Plan::Max(Some(20)), Some(2)), Some(40));
        assert_eq!(plan_multiple(&Plan::Pro, Some(2)), Some(2));
        assert_eq!(plan_multiple(&Plan::Pro, None), None);
    }

    #[test]
    fn a_promotion_says_its_multiple_and_the_time_it_has_left() {
        use chrono::TimeZone;
        let notice = |text: &str| Promotion { bar: None, text: text.to_owned() };
        let holiday = notice("Up to 2x usage until Jan 3, 4pm PT · Terms apply: clau.de/2x-terms");
        // 4pm PST on Jan 3 is midnight UTC on Jan 4.
        let now = Utc.with_ymd_and_hms(2026, 12, 22, 19, 29, 27).unwrap();
        assert_eq!(promotion_line(EN, &holiday, now), "2× usage · 12d 4h 30m 33s left");
        assert_eq!(promotion_line(Language::Spanish, &holiday, now), "Uso 2× · 12d 4h 30m 33s");
        let unnamed = notice("Bonus usage until Jan 3, 4pm PT");
        assert_eq!(promotion_line(EN, &unnamed, now), "Usage promotion · 12d 4h 30m 33s left");
        let open_ended = notice("Double usage this week · Terms");
        assert_eq!(promotion_line(EN, &open_ended, now), "Double usage this week");
        let after = Utc.with_ymd_and_hms(2027, 1, 4, 0, 30, 0).unwrap();
        assert_eq!(promotion_line(EN, &holiday, after), "Up to 2x usage until Jan 3, 4pm PT");
    }

    #[test]
    fn credits_say_why_they_are_off() {
        let euros = |minor| Money { minor, currency: "EUR".to_owned(), exponent: 2 };
        let mut credits = Credits {
            is_enabled: false,
            monthly_limit: Some(euros(1700)),
            used: euros(0),
            disabled_reason: Some("out_of_credits".to_owned()),
        };
        assert_eq!(credits_state(EN, &credits), "Off (no credits left)");
        credits.disabled_reason = Some("spend_cap".to_owned());
        // A reason with no words yet says only "off", in every language.
        assert_eq!(credits_state(EN, &credits), tr(EN, Text::CreditsOff));
        assert_eq!(credits_state(Language::Spanish, &credits), tr(Language::Spanish, Text::CreditsOff));
        credits.is_enabled = true;
        assert_eq!(credits_state(EN, &credits), "On: used when you reach a plan limit");
    }

    #[test]
    fn every_problem_tells_what_to_do() {
        for problem in
            [UsageError::SignedOut, UsageError::SignInExpired, UsageError::SignInRefused, UsageError::RateLimited]
        {
            assert!(problem_text(EN, &problem).ends_with('.'), "{problem:?}");
        }
        assert!(problem_text(EN, &UsageError::Unreachable(network::HttpError::Timeout)).contains("timed out"));
    }

    #[test]
    fn the_tray_sums_up_session_and_week() {
        let report = UsageReport {
            limits: vec![limit(LimitKind::Session, 24.7), limit(LimitKind::Weekly, 44.1)],
            ..UsageReport::default()
        };
        assert_eq!(tray_summary(EN, Some(&report)), "BurnWarden — Session 24.7% · Week 44.1%");
        assert_eq!(tray_summary(EN, Some(&UsageReport::default())), "BurnWarden — Session – · Week –");
        assert_eq!(tray_summary(EN, None), "BurnWarden");
    }
}
