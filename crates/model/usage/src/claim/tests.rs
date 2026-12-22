/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 10:24:40.669480
+ Revised: 	2026/12/22 11:55:28.312201
*/

use std::sync::{Arc, Mutex};

use network::{HttpBody, HttpClient, HttpPost};
use sign_in::{AccessToken, ReadSignIn, SignIn, SignInError};

use super::*;

const ORG: &str = "9bb579ea-0b38-44b9-ac19-da4be0fbc056";

/// One POST as the fake received it.
struct Posted {
    url: String,
    body: String,
    headers: Vec<(String, String)>,
}

/// Answers the profile GET, then the reset POST with `reply`, and records the POSTs.
struct FakeService {
    profile: Result<Vec<u8>, HttpError>,
    reply: Mutex<Option<Result<HttpReply, HttpError>>>,
    /// Answers for any further POST, in turn.
    later: Mutex<Vec<Result<HttpReply, HttpError>>>,
    posted: Mutex<Vec<Posted>>,
}

impl HttpClient for FakeService {
    fn get(&self, _: &str, _: &[(&str, &str)], _: u64) -> Result<Vec<u8>, HttpError> {
        self.profile.clone()
    }

    fn post(&self, request: &HttpPost) -> Result<HttpReply, HttpError> {
        let headers = request.headers.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
        let body = String::from_utf8_lossy(request.body).into_owned();
        self.posted.lock().unwrap().push(Posted { url: request.url.to_owned(), body, headers });
        let first = self.reply.lock().unwrap().take();
        first.unwrap_or_else(|| self.later.lock().unwrap().remove(0))
    }

    fn open(&self, _: &str, _: &str) -> Result<HttpBody, HttpError> {
        unreachable!("using a reset never streams")
    }
}

struct Signed;

impl ReadSignIn for Signed {
    fn read(&self) -> Result<SignIn, SignInError> {
        Ok(SignIn { token: AccessToken::new("tok"), expires_at: None })
    }
}

fn service(reply: Result<HttpReply, HttpError>) -> Arc<FakeService> {
    let profile = format!(r#"{{"organization":{{"uuid":"{ORG}"}}}}"#).into_bytes();
    Arc::new(FakeService {
        profile: Ok(profile),
        reply: Mutex::new(Some(reply)),
        later: Mutex::new(Vec::new()),
        posted: Mutex::new(Vec::new()),
    })
}

fn reply(status: u16, body: &str) -> Result<HttpReply, HttpError> {
    Ok(HttpReply { status, body: body.as_bytes().to_vec() })
}

fn use_with(fake: &Arc<FakeService>, grant: &str) -> Result<(), ResetError> {
    AnthropicUsage::new("https://api.test", Arc::new(Signed), fake.clone()).use_reset(grant)
}

#[test]
fn the_reset_goes_to_the_plan_organisation_with_the_grant_and_a_fresh_request_id() {
    let fake = service(reply(200, "{}"));
    assert_eq!(use_with(&fake, "full-reset-2612"), Ok(()));
    let posted = fake.posted.lock().unwrap();
    let Posted { url, body, headers } = &posted[0];
    assert_eq!(url, &format!("https://api.test/api/oauth/organizations/{ORG}/reset_rate_limits"));
    let body: Value = serde_json::from_str(body).unwrap();
    assert_eq!(body["grant_id"], "full-reset-2612");
    assert!(is_uuid(body["request_id"].as_str().unwrap()));
    let header = |wanted: &str| headers.iter().find(|(name, _)| name == wanted).map(|(_, value)| value.as_str());
    assert_eq!(header("Authorization"), Some("Bearer tok"));
    assert_eq!(header("x-app"), Some("cli"));
    assert_eq!(header("Content-Type"), Some("application/json"));
}

#[test]
fn each_request_has_its_own_id() {
    assert_ne!(request_id().unwrap(), request_id().unwrap());
    assert_eq!(request_id().unwrap().as_bytes()[14], b'4');
}

#[test]
fn a_refusal_names_the_services_reason_and_is_not_retried() {
    let fake = service(reply(409, r#"{"error":{"type":"error","code":"not_next_grant"}}"#));
    assert_eq!(use_with(&fake, "a"), Err(ResetError::Refused("not_next_grant".to_owned())));
    assert_eq!(fake.posted.lock().unwrap().len(), 1);
}

#[test]
fn a_refusal_without_a_reason_names_the_status() {
    let forbidden = service(reply(403, "{}"));
    assert_eq!(use_with(&forbidden, "a"), Err(ResetError::Refused("the service answered 403".to_owned())));
}

#[test]
fn a_request_the_service_doesnt_understand_says_so() {
    let bad = service(reply(400, "{}"));
    assert_eq!(use_with(&bad, "a"), Err(ResetError::Refused(NOT_UNDERSTOOD.to_owned())));
}

#[test]
fn a_missing_path_is_tried_once_at_the_other_one() {
    let fake = service(reply(404, ""));
    fake.later.lock().unwrap().push(reply(200, "{}"));
    assert_eq!(use_with(&fake, "a"), Ok(()));
    let urls: Vec<String> = fake.posted.lock().unwrap().iter().map(|posted| posted.url.clone()).collect();
    let base = "https://api.test/api";
    let expected = [
        format!("{base}/oauth/organizations/{ORG}/reset_rate_limits"),
        format!("{base}/organizations/{ORG}/reset_rate_limits"),
    ];
    assert_eq!(urls, expected);
}

#[test]
fn a_404_with_a_reason_is_not_tried_elsewhere() {
    let fake = service(reply(404, r#"{"error":{"code":"unknown_grant"}}"#));
    assert_eq!(use_with(&fake, "a"), Err(ResetError::Refused("unknown_grant".to_owned())));
    assert_eq!(fake.posted.lock().unwrap().len(), 1);
}

#[test]
fn two_missing_paths_say_the_request_wasnt_understood() {
    let fake = service(reply(404, ""));
    fake.later.lock().unwrap().push(reply(404, ""));
    assert_eq!(use_with(&fake, "a"), Err(ResetError::Refused(NOT_UNDERSTOOD.to_owned())));
}

#[test]
fn an_error_inside_a_success_is_a_refusal() {
    let fake = service(reply(200, r#"{"error":"no_grant"}"#));
    assert_eq!(use_with(&fake, "a"), Err(ResetError::Refused("no_grant".to_owned())));
}

#[test]
fn an_unclear_answer_is_unconfirmed() {
    let unconfirmed = |result| matches!(result, Err(ResetError::Unconfirmed(_)));
    assert!(unconfirmed(use_with(&service(Err(HttpError::Timeout)), "a")));
    assert!(unconfirmed(use_with(&service(Err(HttpError::ConnectionFailed)), "a")));
    assert!(unconfirmed(use_with(&service(reply(502, "")), "a")));
    assert!(unconfirmed(use_with(&service(reply(200, r#"{"error":{"code":"reset_unconfirmed"}}"#)), "a")));
}

#[test]
fn a_failure_that_cant_have_sent_anything_is_not_sent() {
    let not_sent = use_with(&service(Err(HttpError::HostNotFound)), "a");
    assert_eq!(not_sent, Err(ResetError::NotSent(UsageError::Unreachable(HttpError::HostNotFound))));
    assert_eq!(use_with(&service(reply(401, "")), "a"), Err(ResetError::NotSent(UsageError::SignInExpired)));
    assert_eq!(use_with(&service(reply(429, "")), "a"), Err(ResetError::NotSent(UsageError::RateLimited)));
}

#[test]
fn nothing_is_posted_without_an_organisation_or_with_an_odd_grant() {
    let fake = Arc::new(FakeService {
        profile: Ok(br#"{"organization":{"uuid":"../../x"}}"#.to_vec()),
        reply: Mutex::new(None),
        later: Mutex::new(Vec::new()),
        posted: Mutex::new(Vec::new()),
    });
    assert!(matches!(use_with(&fake, "a"), Err(ResetError::NotSent(UsageError::Unreadable(_)))));
    assert!(matches!(use_with(&service(reply(200, "{}")), "a/../b"), Err(ResetError::Refused(_))));
    assert!(fake.posted.lock().unwrap().is_empty());
}

#[test]
fn a_reason_that_isnt_a_plain_word_is_not_shown() {
    assert_eq!(refusal_reason(br#"{"error":{"code":"<b>bad</b>"}}"#), None);
    assert_eq!(refusal_reason(b"not json"), None);
}

#[test]
fn promotions_are_asked_with_the_sign_in_and_a_refusal_is_a_usage_error() {
    use crate::ReadPromotions;
    let flags = r#"{"features":{"tengu_rate_limit_promo_notices":{"on":true,"value":[{"text":"2x"}]}}}"#;
    let fake = service(reply(200, flags));
    let usage = AnthropicUsage::new("https://api.test", Arc::new(Signed), fake.clone());
    assert_eq!(usage.promotions().unwrap()[0].text, "2x");
    let posted = fake.posted.lock().unwrap();
    assert_eq!(posted[0].url, "https://api.test/api/eval-authed/sdk-zAZezfDKGoZuXXKe");
    assert!(posted[0].headers.iter().any(|(name, value)| name == "Authorization" && value == "Bearer tok"));
    let refused = service(reply(401, ""));
    let usage = AnthropicUsage::new("https://api.test", Arc::new(Signed), refused);
    assert_eq!(usage.promotions(), Err(UsageError::SignInExpired));
}

#[test]
fn a_success_that_doesnt_say_so_plainly_is_unconfirmed() {
    for body in ["", "<html>ok</html>", r#"{"error":{"message":"no"}}"#, r#"{"success":false}"#] {
        let outcome = use_with(&service(reply(200, body)), "a");
        assert!(matches!(outcome, Err(ResetError::Unconfirmed(_))), "{body}: {outcome:?}");
    }
}

#[test]
fn a_not_found_error_is_a_missing_path() {
    let fake = service(reply(404, r#"{"type":"error","error":{"type":"not_found_error","message":"Not found"}}"#));
    fake.later.lock().unwrap().push(reply(200, "{}"));
    assert_eq!(use_with(&fake, "a"), Ok(()));
    assert_eq!(fake.posted.lock().unwrap().len(), 2);
}

#[test]
fn the_log_names_an_answers_fields_never_their_values() {
    assert_eq!(answer_fields(br#"{"error":{"code":"x","message":"secret"},"ok":1}"#), "error.code, error.message, ok");
    assert_eq!(answer_fields(b"<html>"), "not JSON");
}
