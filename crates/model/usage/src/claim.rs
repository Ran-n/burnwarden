/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 10:24:40.506327
+ Revised: 	2026/12/22 11:55:28.055797
*/

//! Using a limit reset: the one request BurnWarden sends that changes something, and only when the
//! user has asked for it and confirmed. Never retried: a reset can't be given back.

use network::{HttpError, HttpReply};
use serde_json::Value;
use thiserror::Error;

use crate::UsageError;
use crate::client::{AnthropicUsage, PROFILE_PATH};
use crate::parse::{is_grant_id, is_uuid};

const LOG: &str = "burnwarden::resets";

/// Why a reset wasn't used, or why it isn't known whether it was.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ResetError {
    /// Nothing was sent: the sign-in, the account or the connection stopped it first.
    #[error(transparent)]
    NotSent(UsageError),
    /// The service answered and refused; its own reason (`not_next_grant`, …) or its status.
    #[error("the service didn't use the reset: {0}")]
    Refused(String),
    /// The request went out but no clear answer came back: it may have been used.
    #[error("it isn't known whether the reset was used: {0}")]
    Unconfirmed(String),
}

/// Uses a reset (Strategy, so the session and the tests can use a fake); blocks, so it runs off
/// the UI thread.
pub trait UseReset: Send + Sync {
    fn use_reset(&self, grant_id: &str) -> Result<(), ResetError>;
}

/// Where a reset is used, for the organisation that holds the plan (POST): the path every other
/// organisation request of Claude Code's sign-in uses. Not yet seen working (design decision D21).
pub fn reset_path(organization: &str) -> String {
    format!("/api/oauth/organizations/{organization}/reset_rate_limits")
}

/// The other path the request may live at, tried only when the first one doesn't exist (a 404
/// naming no reason: nothing ran, so nothing was spent).
pub fn other_reset_path(organization: &str) -> String {
    format!("/api/organizations/{organization}/reset_rate_limits")
}

/// What an answer says when the service didn't understand BurnWarden's request at all: the
/// request's shape is wrong, which an update fixes.
pub const NOT_UNDERSTOOD: &str = "request_not_understood";

/// The most field names of an answer written to the log, to learn its shape from a first use.
const LOGGED_FIELDS: usize = 20;

/// The request body: the grant, and the request's own id (a fresh one each use, as Claude Code
/// checks it is present; a second use of the same grant is held back by the figures, not by it).
pub fn reset_body(grant_id: &str, request_id: &str) -> Vec<u8> {
    serde_json::json!({ "grant_id": grant_id, "request_id": request_id }).to_string().into_bytes()
}

impl UseReset for AnthropicUsage {
    fn use_reset(&self, grant_id: &str) -> Result<(), ResetError> {
        if !is_grant_id(grant_id) {
            return Err(ResetError::Refused("the grant's id isn't a plain one".to_owned()));
        }
        let organization = self.plan_organization()?;
        let request_id = request_id().map_err(ResetError::NotSent)?;
        tracing::info!(target: LOG, grant = grant_id, "using a limit reset");
        let body = reset_body(grant_id, &request_id);
        let mut reply = self.post(&reset_path(&organization), &body).map_err(ResetError::NotSent)?;
        if is_missing_route(&reply) {
            tracing::info!(target: LOG, "no such path; trying the other one once");
            reply = self.post(&other_reset_path(&organization), &body).map_err(ResetError::NotSent)?;
        }
        log_answer(&reply);
        let outcome = outcome(reply);
        match &outcome {
            Ok(()) => tracing::info!(target: LOG, grant = grant_id, "limit reset used"),
            Err(error) => tracing::warn!(target: LOG, grant = grant_id, %error, "limit reset not confirmed"),
        }
        outcome
    }
}

impl AnthropicUsage {
    /// The plan's organisation, read fresh from the profile.
    fn plan_organization(&self) -> Result<String, ResetError> {
        let bytes = self.get(PROFILE_PATH).map_err(ResetError::NotSent)?;
        let root: Value = serde_json::from_slice(&bytes)
            .map_err(|error| ResetError::NotSent(UsageError::Unreadable(error.to_string())))?;
        let uuid = root["organization"]["uuid"].as_str().filter(|uuid| is_uuid(uuid));
        uuid.map(str::to_owned)
            .ok_or_else(|| ResetError::NotSent(UsageError::Unreadable("the profile names no organisation".to_owned())))
    }
}

/// The reason Anthropic's API gives a path that doesn't exist.
const NOT_FOUND: &str = "not_found_error";

/// A 404 that names no reason, or only "not found": the path doesn't exist, so the request never
/// reached a reset.
fn is_missing_route(reply: &Result<HttpReply, HttpError>) -> bool {
    let Ok(reply) = reply else { return false };
    reply.status == 404 && refusal_reason(&reply.body).is_none_or(|reason| reason == NOT_FOUND)
}

/// The answer's status, reason and shape (its field names, never their values), so a first use
/// shows what the service expects without writing anything it said about the account to the log.
fn log_answer(reply: &Result<HttpReply, HttpError>) {
    if let Ok(reply) = reply {
        let reason = refusal_reason(&reply.body);
        let fields = answer_fields(&reply.body);
        tracing::info!(target: LOG, status = reply.status, ?reason, %fields, "the reset's answer");
    }
}

/// The answer's field names, nested ones as `error.code`; "not JSON" for anything else.
fn answer_fields(body: &[u8]) -> String {
    let Ok(Value::Object(root)) = serde_json::from_slice::<Value>(body) else { return "not JSON".to_owned() };
    let names = root.iter().flat_map(|(name, value)| {
        let nested = value.as_object().map(|inner| inner.keys().map(|key| format!("{name}.{key}")).collect());
        nested.unwrap_or_else(|| vec![name.clone()])
    });
    let names: Vec<String> = names.take(LOGGED_FIELDS).collect();
    names.join(", ")
}

/// Whether a 2xx answer says plainly that it worked: a JSON object with no error and no
/// `success: false`. Anything else (empty, HTML, an error message without a code) is unclear.
fn is_plain_success(body: &[u8]) -> bool {
    match serde_json::from_slice::<Value>(body) {
        Ok(Value::Object(root)) => !root.contains_key("error") && root.get("success") != Some(&Value::Bool(false)),
        _ => false,
    }
}

/// What the answer to a reset request means. A failure before any answer may still have reached
/// the service, so only one that can't have sent anything counts as not sent.
fn outcome(reply: Result<HttpReply, HttpError>) -> Result<(), ResetError> {
    let reply = match reply {
        Ok(reply) => reply,
        Err(error @ (HttpError::HostNotFound | HttpError::NotHttps | HttpError::Tls)) => {
            return Err(ResetError::NotSent(UsageError::Unreachable(error)));
        }
        Err(other) => return Err(ResetError::Unconfirmed(other.to_string())),
    };
    let reason = refusal_reason(&reply.body);
    match (reply.status, reason) {
        (200..=299, None) if is_plain_success(&reply.body) => Ok(()),
        (200..=299, None) => Err(ResetError::Unconfirmed("the answer didn't say".to_owned())),
        (200..=299, Some(reason)) if reason == "reset_unconfirmed" => Err(ResetError::Unconfirmed(reason)),
        (200..=299, Some(reason)) => Err(ResetError::Refused(reason)),
        (401, _) => Err(ResetError::NotSent(UsageError::SignInExpired)),
        (429, _) => Err(ResetError::NotSent(UsageError::RateLimited)),
        (500..=599, reason) => Err(ResetError::Unconfirmed(reason.unwrap_or_else(|| answered(reply.status)))),
        (400 | 404 | 405 | 415 | 422, None) => Err(ResetError::Refused(NOT_UNDERSTOOD.to_owned())),
        (status, reason) => Err(ResetError::Refused(reason.unwrap_or_else(|| answered(status)))),
    }
}

fn answered(status: u16) -> String {
    format!("the service answered {status}")
}

/// The service's reason in an answer, wherever it puts it (`error.code`, `error.type`, `error`,
/// `code`); `None` for an answer that names none. Only a short plain word is kept, since it is shown.
fn refusal_reason(body: &[u8]) -> Option<String> {
    let root: Value = serde_json::from_slice(body).ok()?;
    let error = &root["error"];
    [&error["code"], &error["type"], error, &root["code"]]
        .into_iter()
        .filter_map(Value::as_str)
        .find(|reason| is_grant_id(reason))
        .map(str::to_owned)
}

/// A random version-4 UUID.
fn request_id() -> Result<String, UsageError> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| UsageError::Unreadable("no randomness for the request id".to_owned()))?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32]))
}

#[cfg(test)]
mod tests;
