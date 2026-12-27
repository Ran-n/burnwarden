/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.360282
+ Revised: 	2026/12/27 20:21:29.944405
*/

//! The usage service as Claude Code's `/usage` asks it, with Claude Code's own sign-in.

use std::sync::{Arc, Mutex, PoisonError};

use network::{HttpClient, HttpError, HttpPost};
use sign_in::{AccessToken, ReadSignIn, SignIn, SignInError};

use crate::{
    Account, LinkedOrg, Money, UsageError, UsageReport, UsageSource, parse_linked_org, parse_prepaid_balance,
    parse_profile, parse_usage,
};

pub const API_BASE: &str = "https://api.anthropic.com";
/// `cedar_ember=1` adds the limit resets to the usage answer.
pub const USAGE_PATH: &str = "/api/oauth/usage?cedar_ember=1";
pub const PROFILE_PATH: &str = "/api/oauth/profile";
/// The account's memberships, among them the linked API organisation.
pub const ACCOUNT_PATH: &str = "/api/oauth/account";
/// Used when Claude Code's own version can't be read.
pub const CLAUDE_CODE_FALLBACK_VERSION: &str = "2.1.337";
/// The `x-app` value Claude Code's command line sends.
const APP_HEADER: &str = "cli";
/// The header value Claude Code sends to these endpoints.
pub const BETA_HEADER: &str = "oauth-2025-04-20";
/// Answers are a few kilobytes; anything past this is refused.
const ANSWER_LIMIT: u64 = 1024 * 1024;

/// A reading POST: where, what, and the most the answer may be.
struct Post<'a> {
    path: &'a str,
    body: &'a [u8],
    limit: u64,
}

/// [`UsageSource`] over HTTPS (Adapter over the HTTP client and the sign-in file).
pub struct AnthropicUsage {
    base: String,
    sign_in: Arc<dyn ReadSignIn>,
    http: Arc<dyn HttpClient>,
    used: Mutex<UsedSignIns>,
}

/// The sign-ins last sent, to notice another one. Kept in memory only.
#[derive(Default)]
struct UsedSignIns {
    last: Option<AccessToken>,
    /// The one the account was last asked with, whether or not it answered.
    for_account: Option<AccessToken>,
}

impl AnthropicUsage {
    /// `base` is [`API_BASE`] except in tests, which point it at a local server.
    pub fn new(base: impl Into<String>, sign_in: Arc<dyn ReadSignIn>, http: Arc<dyn HttpClient>) -> Self {
        Self { base: base.into(), sign_in, http, used: Mutex::default() }
    }

    /// The sign-ins last sent; plain values, so a panic elsewhere leaves them usable.
    fn used(&self) -> std::sync::MutexGuard<'_, UsedSignIns> {
        self.used.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// GETs `path` with the sign-in.
    pub(crate) fn get(&self, path: &str) -> Result<Vec<u8>, UsageError> {
        self.signed(|sign_in| self.get_once(path, sign_in))
    }

    /// Asks once with the sign-in. A refused sign-in reads the file once more (Claude Code may
    /// have renewed it meanwhile) and tries again; a second refusal means it has expired.
    fn signed(&self, ask: impl Fn(&SignIn) -> Result<Vec<u8>, HttpError>) -> Result<Vec<u8>, UsageError> {
        match ask(&self.current_sign_in()?) {
            Err(HttpError::Status(401 | 403)) => {
                tracing::info!(target: "burnwarden::usage", "sign-in refused; reading it again");
                ask(&self.current_sign_in()?).map_err(usage_error_from_http)
            }
            answer => answer.map_err(usage_error_from_http),
        }
    }

    fn get_once(&self, path: &str, sign_in: &SignIn) -> Result<Vec<u8>, HttpError> {
        let authorization = format!("Bearer {}", sign_in.token.reveal());
        let headers = [
            ("Authorization", authorization.as_str()),
            ("anthropic-beta", BETA_HEADER),
            ("x-app", APP_HEADER),
            ("Accept", "application/json"),
        ];
        self.http.get(&format!("{}{path}", self.base), &headers, ANSWER_LIMIT)
    }

    /// POSTs JSON that only reads (a query sent as a body) with the sign-in, read like a GET's
    /// answer: a refusal is a [`UsageError`], and a refused sign-in is read again once.
    pub(crate) fn post_reading(&self, path: &str, body: &[u8], limit: u64) -> Result<Vec<u8>, UsageError> {
        self.signed(|sign_in| self.post_once(&Post { path, body, limit }, sign_in))
    }

    fn post_once(&self, post: &Post<'_>, sign_in: &SignIn) -> Result<Vec<u8>, HttpError> {
        let authorization = format!("Bearer {}", sign_in.token.reveal());
        let headers = [
            ("Authorization", authorization.as_str()),
            ("anthropic-beta", BETA_HEADER),
            ("x-app", APP_HEADER),
            ("Accept", "application/json"),
            ("Content-Type", "application/json"),
        ];
        let url = format!("{}{}", self.base, post.path);
        let reply = self.http.post(&HttpPost { url: &url, headers: &headers, body: post.body, limit: post.limit })?;
        if reply.is_success() { Ok(reply.body) } else { Err(HttpError::Status(reply.status)) }
    }

    /// The sign-in from the file; an expired one isn't sent at all.
    fn current_sign_in(&self) -> Result<SignIn, UsageError> {
        let sign_in = self.sign_in.read().map_err(|error| {
            // A missing file's message carries its full path (the user's name), so it isn't logged.
            let reason = match &error {
                SignInError::Missing(_) => "the sign-in file isn't there".to_owned(),
                other => other.to_string(),
            };
            tracing::warn!(target: "burnwarden::usage", %reason, "no usable sign-in");
            match error {
                SignInError::Missing(_) | SignInError::NoToken => UsageError::SignedOut,
                SignInError::Unreadable(detail) => UsageError::SignInUnreadable(detail),
            }
        })?;
        if sign_in.has_expired(chrono::Utc::now()) {
            return Err(UsageError::SignInExpired);
        }
        self.used().last = Some(sign_in.token.clone());
        Ok(sign_in)
    }
}

/// The client name Claude Code's command line sends. The service lists the limit resets only to
/// Claude Code, so the usage requests go out under this name (the user's choice, 2026-12-09).
pub fn claude_code_user_agent(version: &str) -> String {
    format!("claude-cli/{version} (external, cli)")
}

/// The user-facing reason for a failed request: a refused sign-in, a rate limit, a request the
/// service no longer accepts, or the service being unreachable.
fn usage_error_from_http(error: HttpError) -> UsageError {
    match error {
        HttpError::Status(401) => UsageError::SignInExpired,
        HttpError::Status(403) => UsageError::SignInRefused,
        HttpError::Status(429) => UsageError::RateLimited,
        // Another refusal (404, 400, …) means the service changed what it accepts: an update is
        // the fix, not the connection. A 5xx is the service being down, like no connection.
        HttpError::Status(code @ 400..=499) => UsageError::Unreadable(format!("the service answered {code}")),
        other => UsageError::Unreachable(other),
    }
}

impl AnthropicUsage {
    /// The linked API organisation with its balance, and whether a part of them couldn't be read
    /// (logged; the account still shows).
    fn linked_org(&self) -> (Option<LinkedOrg>, bool) {
        let org = match self.get(ACCOUNT_PATH).and_then(|bytes| parse_linked_org(&bytes)) {
            Ok(org) => org,
            Err(error) => {
                tracing::warn!(target: "burnwarden::usage", %error, "linked API organisation not read");
                return (None, true);
            }
        };
        let Some(org) = org else { return (None, false) };
        let (balance, is_partial) = self.balance(&org);
        (Some(LinkedOrg { balance, ..org }), is_partial)
    }

    /// The organisation's prepaid API credit balance, and whether reading it failed (logged).
    fn balance(&self, org: &LinkedOrg) -> (Option<Money>, bool) {
        let Some(uuid) = org.uuid.as_deref() else { return (None, false) };
        match self.get(&prepaid_path(uuid)).and_then(|bytes| parse_prepaid_balance(&bytes)) {
            Ok(balance) => (balance, false),
            Err(error) => {
                tracing::warn!(target: "burnwarden::usage", %error, "API credit balance not read");
                (None, true)
            }
        }
    }
}

/// Where an organisation's prepaid API credits are read (GET only).
pub fn prepaid_path(uuid: &str) -> String {
    format!("/api/oauth/organizations/{uuid}/prepaid/credits")
}

impl UsageSource for AnthropicUsage {
    fn usage(&self) -> Result<UsageReport, UsageError> {
        parse_usage(&self.get(USAGE_PATH)?)
    }

    /// The profile, plus the linked API organisation and its balance; without those the account
    /// still shows.
    fn account(&self) -> Result<Account, UsageError> {
        let profile = self.get(PROFILE_PATH);
        {
            let mut used = self.used();
            used.for_account = used.last.clone();
        }
        let account = parse_profile(&profile?)?;
        let (api_org, is_partial) = self.linked_org();
        Ok(Account { api_org, is_partial, ..account })
    }

    fn has_new_sign_in(&self) -> bool {
        let used = self.used();
        used.last != used.for_account
    }
}

#[cfg(test)]
mod tests;
