//! What a store's reads and writes return beside its records: the key that names a record in the
//! resource's URLs, and the outcome of a save that a newer version may have overtaken.

use serde_json::Value;

use crate::table::Row;

/// What a [`RecordStore::update`](super::RecordStore::update) did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stored<R> {
    /// It wrote the data, and holds this record now.
    Saved(R),
    /// It wrote nothing, because another save changed the record since the version that the edit
    /// page was given. It holds this record, whose values and version the edit page then shows as a
    /// conflict.
    Stale(R),
}

/// The key of `record`, the value of its field [`Row::KEY`], as the resource's URLs name it: a string
/// as it is, and a number or a boolean as its JSON text.
pub fn record_key<R: Row>(record: &R) -> laravel::Result<String> {
    let mut fields = serde_json::to_value(record)?;
    match fields.get_mut(R::KEY).map(Value::take) {
        Some(Value::String(key)) => Ok(key),
        Some(key @ (Value::Number(_) | Value::Bool(_))) => Ok(key.to_string()),
        _ => Err(laravel::Error::msg(format!(
            "the row `{}` serializes no key in its field `{}`",
            std::any::type_name::<R>(),
            R::KEY
        ))),
    }
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    use super::*;

    #[derive(Serialize)]
    struct Image {
        path: String,
    }

    impl Row for Image {
        const NAME: &'static str = "Image";
        const KEY: &'static str = "path";
    }

    #[derive(Serialize)]
    struct Entry {
        id: i64,
        #[serde(skip)]
        _title: String,
    }

    impl Row for Entry {
        const NAME: &'static str = "Entry";
        const KEY: &'static str = "id";
    }

    #[derive(Serialize)]
    struct Hidden {
        #[serde(skip)]
        _id: i64,
    }

    impl Row for Hidden {
        const NAME: &'static str = "Hidden";
        const KEY: &'static str = "id";
    }

    #[test]
    fn a_records_key_is_the_text_of_its_key_field() {
        let image = Image {
            path: "media/cover.png".to_owned(),
        };
        assert_eq!(record_key(&image).unwrap(), "media/cover.png");
        let entry = Entry {
            id: 42,
            _title: "Hello".to_owned(),
        };
        assert_eq!(record_key(&entry).unwrap(), "42");
        let error = record_key(&Hidden { _id: 1 }).unwrap_err();
        assert!(error.to_string().ends_with("no key in its field `id`"), "{error}");
    }
}
