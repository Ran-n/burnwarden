/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:49:28.386205
+ Revised: 	2026/12/15 09:38:16.054853
*/

//! Lenient settings fields: a value this version doesn't understand costs only its own field.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

/// Deserializes one settings field. A value this version doesn't know (an enum name a newer
/// version wrote, say) becomes the field's default with a warning, instead of failing the whole
/// file and resetting every setting. Used with `#[serde(deserialize_with = ...)]`.
pub fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_else(|error| {
        tracing::warn!(target: "claudemeter::settings", %error, "an unknown setting value was replaced by its default");
        T::default()
    }))
}

/// Deserializes a settings group field by field: a field this version can't read keeps the
/// group's default for that field (with a warning), and every other field keeps its value. Used
/// with `#[serde(deserialize_with = ...)]` on the groups (meter, updates, system).
pub fn each_field_or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Serialize + Default,
{
    let given = serde_json::Value::deserialize(deserializer)?;
    if let Ok(group) = serde_json::from_value::<T>(given.clone()) {
        return Ok(group);
    }
    let serde_json::Value::Object(fields) = given else {
        tracing::warn!(target: "claudemeter::settings", "a settings group that isn't an object was replaced by its defaults");
        return Ok(T::default());
    };
    let mut kept = serde_json::to_value(T::default()).unwrap_or(serde_json::Value::Null);
    for (name, value) in fields {
        let Some(object) = kept.as_object_mut() else { break };
        let previous = object.insert(name.clone(), value);
        if serde_json::from_value::<T>(kept.clone()).is_err() {
            tracing::warn!(target: "claudemeter::settings", field = name, "a setting this version can't read was replaced by its default");
            restore(&mut kept, &name, previous);
        }
    }
    // Every field that couldn't be read was put back, so this reads; if it ever doesn't, say so.
    Ok(serde_json::from_value(kept).unwrap_or_else(|error| {
        tracing::warn!(target: "claudemeter::settings", %error, "a settings group was replaced by its defaults");
        T::default()
    }))
}

/// Puts back the field's earlier value, or removes it when it had none.
fn restore(group: &mut serde_json::Value, name: &str, previous: Option<serde_json::Value>) {
    let Some(object) = group.as_object_mut() else { return };
    match previous {
        Some(value) => object.insert(name.to_owned(), value),
        None => object.remove(name),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Colour {
        #[default]
        Red,
        Blue,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    struct Holder {
        #[serde(deserialize_with = "or_default")]
        colour: Colour,
    }

    #[test]
    fn a_known_value_is_read() {
        let holder: Holder = serde_json::from_str(r#"{"colour":"blue"}"#).unwrap();
        assert_eq!(holder.colour, Colour::Blue);
    }

    #[test]
    fn an_unknown_value_becomes_the_default() {
        let holder: Holder = serde_json::from_str(r#"{"colour":"green"}"#).unwrap();
        assert_eq!(holder.colour, Colour::Red);
    }

    #[test]
    fn a_value_of_the_wrong_shape_becomes_the_default() {
        let holder: Holder = serde_json::from_str(r#"{"colour":42}"#).unwrap();
        assert_eq!(holder.colour, Colour::Red);
    }
}
