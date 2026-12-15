/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.110940
+ Revised: 	2026/12/15 20:03:08.731132
*/

//! Nothing personal may reach a captured screen: every state the driver returns is searched,
//! keys and values at any depth, for the account name and the profile folder's name.

use serde_json::Value;

/// The words that would identify the person running the tests.
pub fn personal_words() -> Vec<String> {
    let profile = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    let folder = profile.rsplit(['\\', '/']).next().unwrap_or_default().to_owned();
    let account = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    words_of(&[account, folder])
}

/// Each name lowercased and split as text is (`in_text`), so "Ada Lovelace" is found as "ada".
/// Tokens of one character are left out (counted in characters, not bytes, so a one-letter name
/// in any script is treated alike): one letter would match every initial on screen.
fn words_of(names: &[String]) -> Vec<String> {
    let mut words: Vec<String> = names
        .iter()
        .flat_map(|name| tokens(name).collect::<Vec<_>>())
        .filter(|word| word.chars().count() >= 2)
        .collect();
    words.sort();
    words.dedup();
    words
}

fn tokens(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '_' || c == '-'))
        .filter(|token| !token.is_empty())
        .map(str::to_lowercase)
}

/// The first personal word found, as a whole token (a name inside a longer word doesn't count).
pub fn find_personal(value: &Value, words: &[String]) -> Option<String> {
    match value {
        Value::String(text) => in_text(text, words),
        Value::Array(items) => items.iter().find_map(|item| find_personal(item, words)),
        Value::Object(map) => {
            map.iter().find_map(|(key, value)| in_text(key, words).or_else(|| find_personal(value, words)))
        }
        _ => None,
    }
}

fn in_text(text: &str, words: &[String]) -> Option<String> {
    tokens(text).find(|token| words.contains(token))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn finds_a_name_as_a_path_component_at_any_depth() {
        let words = vec!["alex".to_owned()];
        assert_eq!(find_personal(&json!({"a":[{"b":"C:\\Users\\Alex\\AppData"}]}), &words), Some("alex".to_owned()));
        assert_eq!(find_personal(&json!({"/home/alex": 1}), &words), Some("alex".to_owned()));
        assert_eq!(find_personal(&json!({"a":"Alexander's cards"}), &words), None);
        assert_eq!(find_personal(&json!({"a":"C:\\Users\\Public\\x"}), &words), None);
    }

    #[test]
    fn a_name_of_several_words_is_found_by_each() {
        let words = words_of(&["Ada Lovelace".to_owned(), "ada".to_owned(), "x".to_owned()]);
        assert_eq!(words, ["ada", "lovelace"]);
        assert_eq!(find_personal(&json!({"a":"Hello Ada"}), &words), Some("ada".to_owned()));
    }
}
