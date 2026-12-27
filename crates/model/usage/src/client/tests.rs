/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.315492
+ Revised: 	2026/12/27 20:21:30.006250
*/

use std::sync::Mutex;

use network::HttpBody;
use sign_in::AccessToken;

use super::*;

/// Answers each request with the next canned result and records what was asked.
struct FakeHttp {
    answers: Mutex<Vec<Result<Vec<u8>, HttpError>>>,
    asked: Mutex<Vec<(String, String)>>,
}

impl FakeHttp {
    fn new(answers: Vec<Result<Vec<u8>, HttpError>>) -> Arc<Self> {
        Arc::new(Self { answers: Mutex::new(answers), asked: Mutex::new(Vec::new()) })
    }

    fn asked(&self) -> Vec<(String, String)> {
        self.asked.lock().unwrap().clone()
    }
}

impl HttpClient for FakeHttp {
    fn get(&self, url: &str, headers: &[(&str, &str)], _: u64) -> Result<Vec<u8>, HttpError> {
        let header = |wanted: &str| headers.iter().find(|(name, _)| *name == wanted).map(|(_, value)| *value);
        assert_eq!(header("x-app"), Some("cli"), "every request names Claude Code's command line");
        let authorization = header("Authorization");
        self.asked.lock().unwrap().push((url.to_owned(), authorization.unwrap_or_default().to_owned()));
        self.answers.lock().unwrap().remove(0)
    }

    /// The promotions' query; a canned error that is a status comes back as that reply.
    fn post(&self, post: &network::HttpPost) -> Result<network::HttpReply, HttpError> {
        let authorization = post.headers.iter().find(|(name, _)| *name == "Authorization").map(|(_, value)| *value);
        self.asked.lock().unwrap().push((post.url.to_owned(), authorization.unwrap_or_default().to_owned()));
        match self.answers.lock().unwrap().remove(0) {
            Ok(body) => Ok(network::HttpReply { status: 200, body }),
            Err(HttpError::Status(status)) => Ok(network::HttpReply { status, body: Vec::new() }),
            Err(error) => Err(error),
        }
    }

    fn open(&self, _: &str, _: &str) -> Result<HttpBody, HttpError> {
        unreachable!("the usage client never streams")
    }
}

/// Hands out the given sign-ins in turn, the last one again once the list runs out.
struct FakeSignIn(Mutex<Vec<Result<SignIn, SignInError>>>);

impl ReadSignIn for FakeSignIn {
    fn read(&self) -> Result<SignIn, SignInError> {
        let mut answers = self.0.lock().unwrap();
        if answers.len() > 1 { answers.remove(0) } else { answers[0].clone() }
    }
}

fn token(text: &str) -> Result<SignIn, SignInError> {
    Ok(SignIn { token: AccessToken::new(text), expires_at: None })
}

fn client(sign_ins: Vec<Result<SignIn, SignInError>>, http: Arc<FakeHttp>) -> AnthropicUsage {
    AnthropicUsage::new("https://api.test", Arc::new(FakeSignIn(Mutex::new(sign_ins))), http)
}

#[test]
fn usage_is_asked_with_the_sign_in() {
    let http = FakeHttp::new(vec![Ok(br#"{"limits":[{"kind":"session","percent":3}]}"#.to_vec())]);
    let report = client(vec![token("one")], http.clone()).usage().unwrap();
    assert_eq!(report.limits.len(), 1);
    assert_eq!(http.asked(), [("https://api.test/api/oauth/usage?cedar_ember=1".to_owned(), "Bearer one".to_owned())]);
}

#[test]
fn a_refused_sign_in_is_read_again_once() {
    let http = FakeHttp::new(vec![
        Err(HttpError::Status(401)),
        Ok(br#"{"account":{}}"#.to_vec()),
        Ok(br#"{"memberships":[]}"#.to_vec()),
    ]);
    client(vec![token("old"), token("renewed")], http.clone()).account().unwrap();
    let used: Vec<String> = http.asked().into_iter().map(|(_, authorization)| authorization).collect();
    assert_eq!(used, ["Bearer old", "Bearer renewed", "Bearer renewed"]);
}

#[test]
fn the_promotions_query_reads_a_refused_sign_in_again_too() {
    let http = FakeHttp::new(vec![Err(HttpError::Status(401)), Ok(b"{}".to_vec())]);
    client(vec![token("old"), token("renewed")], http.clone()).post_reading("/flags", b"{}", 1024).unwrap();
    let used: Vec<String> = http.asked().into_iter().map(|(_, authorization)| authorization).collect();
    assert_eq!(used, ["Bearer old", "Bearer renewed"]);
}

#[test]
fn a_second_refusal_means_the_sign_in_expired() {
    let http = FakeHttp::new(vec![Err(HttpError::Status(403)), Err(HttpError::Status(401))]);
    assert_eq!(client(vec![token("old")], http.clone()).usage(), Err(UsageError::SignInExpired));
    assert_eq!(http.asked().len(), 2);
}

#[test]
fn a_forbidden_sign_in_is_refused_not_expired() {
    let http = FakeHttp::new(vec![Err(HttpError::Status(401)), Err(HttpError::Status(403))]);
    assert_eq!(client(vec![token("old")], http.clone()).usage(), Err(UsageError::SignInRefused));
    assert_eq!(http.asked().len(), 2);
}

#[test]
fn an_expired_sign_in_is_never_sent() {
    let expired = Ok(SignIn { token: AccessToken::new("t"), expires_at: chrono::DateTime::from_timestamp(1, 0) });
    let http = FakeHttp::new(Vec::new());
    assert_eq!(client(vec![expired], http.clone()).usage(), Err(UsageError::SignInExpired));
    assert!(http.asked().is_empty());
}

#[test]
fn a_missing_sign_in_means_signed_out() {
    let http = FakeHttp::new(Vec::new());
    let missing = Err(SignInError::Missing("x".into()));
    assert_eq!(client(vec![missing], http).usage(), Err(UsageError::SignedOut));
}

#[test]
fn an_unreadable_sign_in_file_has_its_own_error() {
    let unreadable = Err(SignInError::Unreadable("not JSON (line 1, column 2)".to_owned()));
    let http = FakeHttp::new(Vec::new());
    assert_eq!(
        client(vec![unreadable], http).usage(),
        Err(UsageError::SignInUnreadable("not JSON (line 1, column 2)".to_owned()))
    );
}

#[test]
fn failures_are_named_for_the_user() {
    let limited = FakeHttp::new(vec![Err(HttpError::Status(429))]);
    assert_eq!(client(vec![token("t")], limited).usage(), Err(UsageError::RateLimited));
    let down = FakeHttp::new(vec![Err(HttpError::Timeout)]);
    assert_eq!(client(vec![token("t")], down).usage(), Err(UsageError::Unreachable(HttpError::Timeout)));
    let garbage = FakeHttp::new(vec![Ok(b"<html>".to_vec())]);
    assert!(matches!(client(vec![token("t")], garbage).usage(), Err(UsageError::Unreadable(_))));
}

#[test]
fn a_refused_request_means_an_update_is_needed_and_a_server_error_means_it_is_down() {
    let moved = FakeHttp::new(vec![Err(HttpError::Status(404))]);
    assert!(matches!(client(vec![token("t")], moved).usage(), Err(UsageError::Unreadable(_))));
    let down = FakeHttp::new(vec![Err(HttpError::Status(503))]);
    assert_eq!(client(vec![token("t")], down).usage(), Err(UsageError::Unreachable(HttpError::Status(503))));
}

#[test]
fn the_account_carries_the_linked_api_organisation_and_its_balance() {
    let http = FakeHttp::new(vec![Ok(PROFILE.to_vec()), Ok(ACCOUNT.to_vec()), Ok(PREPAID.to_vec())]);
    let org = client(vec![token("t")], http.clone()).account().unwrap().api_org.unwrap();
    assert_eq!(org.name, "Ada's Individual Org");
    assert_eq!(org.balance, Some(Money { minor: 10000, currency: "USD".to_owned(), exponent: 2 }));
    let urls: Vec<String> = http.asked().into_iter().map(|(url, _)| url).collect();
    assert_eq!(
        urls,
        [
            "https://api.test/api/oauth/profile",
            "https://api.test/api/oauth/account",
            "https://api.test/api/oauth/organizations/00000000-0000-4000-8000-000000000002/prepaid/credits",
        ]
    );
}

#[test]
fn another_sign_in_is_noticed_until_the_account_is_asked_with_it() {
    let answers = vec![Ok(b"{\"limits\":[]}".to_vec()), Ok(PROFILE.to_vec()), Err(HttpError::Status(500))];
    let again = answers.clone();
    let failed = vec![Ok(b"{\"limits\":[]}".to_vec()), Err(HttpError::Status(500))];
    let http = FakeHttp::new(answers.into_iter().chain(again).chain(failed).collect());
    // Three reads (usage, profile, memberships) as one person, then as another; then a failed one.
    let sign_ins = ["a", "a", "a", "b", "b", "b", "c"].map(token).to_vec();
    let client = client(sign_ins, http);
    for _ in 0..2 {
        client.usage().unwrap();
        assert!(client.has_new_sign_in());
        client.account().unwrap();
        assert!(!client.has_new_sign_in());
    }
    client.usage().unwrap();
    assert!(client.has_new_sign_in());
    client.account().unwrap_err();
    assert!(!client.has_new_sign_in(), "a failed read is retried by the usual rules, not on every refresh");
}

#[test]
fn without_the_balance_the_linked_organisation_still_shows() {
    let http = FakeHttp::new(vec![Ok(PROFILE.to_vec()), Ok(ACCOUNT.to_vec()), Err(HttpError::Status(404))]);
    let org = client(vec![token("t")], http).account().unwrap().api_org.unwrap();
    assert_eq!((org.name.as_str(), org.balance), ("Ada's Individual Org", None));
}

#[test]
fn without_the_memberships_the_account_still_shows() {
    let http = FakeHttp::new(vec![Ok(PROFILE.to_vec()), Err(HttpError::Status(500))]);
    let account = client(vec![token("t")], http).account().unwrap();
    assert_eq!((account.name.as_deref(), account.api_org), (Some("Ada"), None));
}

#[test]
fn the_client_name_is_claude_codes() {
    assert_eq!(claude_code_user_agent("2.1.337"), "claude-cli/2.1.337 (external, cli)");
}

const PROFILE: &[u8] = include_bytes!("../../tests/fixtures/profile.json");
const ACCOUNT: &[u8] = include_bytes!("../../tests/fixtures/account.json");
const PREPAID: &[u8] = include_bytes!("../../tests/fixtures/prepaid.json");

/// Answers a POST with one status and body, and records its address and sign-in.
struct FakePost(u16, &'static str, Mutex<Vec<(String, String)>>);

impl HttpClient for FakePost {
    fn get(&self, _: &str, _: &[(&str, &str)], _: u64) -> Result<Vec<u8>, HttpError> {
        unreachable!("promotions are asked with a POST")
    }

    fn post(&self, request: &network::HttpPost) -> Result<network::HttpReply, HttpError> {
        let sign_in = request.headers.iter().find(|(name, _)| *name == "Authorization").map(|(_, value)| *value);
        self.2.lock().unwrap().push((request.url.to_owned(), sign_in.unwrap_or_default().to_owned()));
        Ok(network::HttpReply { status: self.0, body: self.1.as_bytes().to_vec() })
    }

    fn open(&self, _: &str, _: &str) -> Result<HttpBody, HttpError> {
        unreachable!("the usage client never streams")
    }
}

#[test]
fn promotions_are_asked_with_the_sign_in_and_a_refusal_is_a_usage_error() {
    use crate::ReadPromotions;
    let flags = r#"{"features":{"tengu_rate_limit_promo_notices":{"on":true,"value":[{"text":"2x"}]}}}"#;
    let asked_with = |fake: Arc<FakePost>| {
        AnthropicUsage::new("https://api.test", Arc::new(FakeSignIn(Mutex::new(vec![token("tok")]))), fake)
    };
    let fake = Arc::new(FakePost(200, flags, Mutex::default()));
    assert_eq!(asked_with(fake.clone()).promotions().unwrap()[0].text, "2x");
    let expected = ("https://api.test/api/eval-authed/sdk-zAZezfDKGoZuXXKe".to_owned(), "Bearer tok".to_owned());
    assert_eq!(*fake.2.lock().unwrap(), [expected]);
    let refused = Arc::new(FakePost(401, "", Mutex::default()));
    assert_eq!(asked_with(refused).promotions(), Err(UsageError::SignInExpired));
}
