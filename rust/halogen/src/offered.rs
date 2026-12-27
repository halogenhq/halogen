// What a refusal says that it takes instead, for a program that corrects its call by it.

use serde_json::Value;

// A program reads a longer list in the resource's description.
const MOST_VALUES: usize = 20;

pub(crate) fn names<T: AsRef<str>>(kind: &str, names: impl IntoIterator<Item = T>) -> String {
    let names: Vec<T> = names.into_iter().collect();
    match names.as_slice() {
        [] => format!(" There are no {kind}."),
        names => listed(kind, names),
    }
}

// The fault of a column that isn't among `columns`, those of the list that the reader may read.
pub(crate) fn unread_column(name: &str, columns: &[&str]) -> String {
    let offered = names("columns", columns);
    format!("These records have no column `{name}` that you may read.{offered}")
}

// The values of a filter's JSON Schema, or nothing for a filter that takes others too.
pub(crate) fn values(schema: &Value) -> String {
    let one = schema.get("items").unwrap_or(schema);
    let choices = one.get("oneOf").and_then(Value::as_array);
    let values: Option<Vec<String>> = choices.and_then(|choices| {
        let value = |choice: &Value| {
            Some(match choice.get("const")? {
                Value::String(text) => text.clone(),
                value => value.to_string(),
            })
        };
        choices.iter().map(value).collect()
    });
    match values {
        Some(values) if (1..=MOST_VALUES).contains(&values.len()) => listed("values", &values),
        _ => String::new(),
    }
}

fn listed<T: AsRef<str>>(kind: &str, names: &[T]) -> String {
    let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
    format!(" The {kind} are `{}`.", names.join("`, `"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_refusal_names_what_it_takes() {
        assert_eq!(names("tabs", ["all", "mine"]), " The tabs are `all`, `mine`.");
        assert_eq!(names("lenses", [""; 0]), " There are no lenses.");
        let ternary = json!({ "oneOf": [{ "const": true, "title": "Live" }, { "const": false }] });
        assert_eq!(values(&ternary), " The values are `true`, `false`.");
        let several = json!({ "type": "array", "items": { "oneOf": [{ "const": "draft" }] } });
        assert_eq!(values(&several), " The values are `draft`.");
        let related = json!({ "type": "integer" });
        let many: Vec<Value> = (0..=MOST_VALUES).map(|value| json!({ "const": value })).collect();
        for open in [related, json!({ "oneOf": many })] {
            assert_eq!(values(&open), "");
        }
    }
}
