use std::fmt::{self, Write as _};

use serde::Serialize;
use serde::ser::{Error as _, Impossible, SerializeMap, SerializeStruct, Serializer};
use serde_json::{Error, Map, Value};

use crate::form::input::to_wire;

/// The attributes of `record` that a page receives, as the wire holds them: those that `names` names, in
/// its order, with the values of `beside`, such as the relation columns', in place of the record's own
/// (D11). No other attribute is encoded, so a column that the page doesn't name can't reach it, and the
/// model's `#[serde(skip)]` and custom serializers still keep secrets out.
///
/// # Errors
///
/// Fails when one of the attributes doesn't serialize, or when the record serializes as something other
/// than its attributes.
pub fn attributes_of<M: Serialize>(
    record: &M,
    names: &[&str],
    beside: Map<String, Value>,
) -> laravel::Result<Map<String, Value>> {
    let values = record.serialize(Attributes::new(names))?;
    Ok(named(names, values, beside))
}

/// The attribute `name` of `record` as the wire holds it, or `null` when the record serializes none.
///
/// # Errors
///
/// As [`attributes_of`] fails.
pub fn attribute_of<M: Serialize>(record: &M, name: &str) -> laravel::Result<Value> {
    let mut values = record.serialize(Attributes::new(&[name]))?;
    Ok(values.pop().flatten().unwrap_or(Value::Null))
}

fn named(names: &[&str], values: Vec<Option<Value>>, mut beside: Map<String, Value>) -> Map<String, Value> {
    names
        .iter()
        .zip(values)
        .filter_map(|(&name, value)| Some((name.to_owned(), beside.remove(name).or(value)?)))
        .collect()
}

// Keeps the value of each attribute that `names` names at the name's place, and encodes no other. A model
// with relations serializes as a map, whose entries give their keys before their values, and any other as a
// struct.
struct Attributes<'n> {
    names: &'n [&'n str],
    values: Vec<Option<Value>>,
    key: String,
    entry: Option<usize>,
}

impl<'n> Attributes<'n> {
    fn new(names: &'n [&'n str]) -> Self {
        Self {
            names,
            values: vec![None; names.len()],
            key: String::new(),
            entry: None,
        }
    }

    fn place(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|named| *named == name)
    }

    fn keep<T: Serialize + ?Sized>(&mut self, place: Option<usize>, value: &T) -> Result<(), Error> {
        if let Some(place) = place {
            self.values[place] = Some(to_wire(serde_json::to_value(value)?));
        }
        Ok(())
    }
}

impl SerializeStruct for Attributes<'_> {
    type Ok = Vec<Option<Value>>;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
        let place = self.place(name);
        self.keep(place, value)
    }

    fn end(self) -> Result<Self::Ok, Error> {
        Ok(self.values)
    }
}

impl SerializeMap for Attributes<'_> {
    type Ok = Vec<Option<Value>>;
    type Error = Error;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        self.key.clear();
        write!(self.key, "{}", Key(key)).map_err(Error::custom)?;
        self.entry = self.place(&self.key);
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.keep(self.entry, value)
    }

    fn end(self) -> Result<Self::Ok, Error> {
        Ok(self.values)
    }
}

// Writes a key through serde's own serializer of a `Formatter`, into a buffer that the entries share.
struct Key<'k, T: ?Sized>(&'k T);

impl<T: Serialize + ?Sized> fmt::Display for Key<'_, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.serialize(formatter)
    }
}

fn not_attributes() -> Error {
    Error::custom("a record serializes as something other than an object of its attributes")
}

macro_rules! refuses {
    ($($method:ident($($argument:ty),*) -> $output:ty;)*) => {
        $(
            fn $method(self $(, _: $argument)*) -> Result<$output, Error> {
                Err(not_attributes())
            }
        )*
    };
}

impl Serializer for Attributes<'_> {
    type Ok = Vec<Option<Value>>;
    type Error = Error;
    type SerializeSeq = Impossible<Self::Ok, Error>;
    type SerializeTuple = Impossible<Self::Ok, Error>;
    type SerializeTupleStruct = Impossible<Self::Ok, Error>;
    type SerializeTupleVariant = Impossible<Self::Ok, Error>;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Impossible<Self::Ok, Error>;

    fn serialize_map(self, _: Option<usize>) -> Result<Self, Error> {
        Ok(self)
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Self::Ok, Error> {
        value.serialize(self)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, value: &T) -> Result<Self::Ok, Error> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<Self::Ok, Error> {
        Err(not_attributes())
    }

    refuses! {
        serialize_bool(bool) -> Self::Ok;
        serialize_i8(i8) -> Self::Ok;
        serialize_i16(i16) -> Self::Ok;
        serialize_i32(i32) -> Self::Ok;
        serialize_i64(i64) -> Self::Ok;
        serialize_u8(u8) -> Self::Ok;
        serialize_u16(u16) -> Self::Ok;
        serialize_u32(u32) -> Self::Ok;
        serialize_u64(u64) -> Self::Ok;
        serialize_f32(f32) -> Self::Ok;
        serialize_f64(f64) -> Self::Ok;
        serialize_char(char) -> Self::Ok;
        serialize_str(&str) -> Self::Ok;
        serialize_bytes(&[u8]) -> Self::Ok;
        serialize_none() -> Self::Ok;
        serialize_unit() -> Self::Ok;
        serialize_unit_struct(&'static str) -> Self::Ok;
        serialize_unit_variant(&'static str, u32, &'static str) -> Self::Ok;
        serialize_seq(Option<usize>) -> Self::SerializeSeq;
        serialize_tuple(usize) -> Self::SerializeTuple;
        serialize_tuple_struct(&'static str, usize) -> Self::SerializeTupleStruct;
        serialize_tuple_variant(&'static str, u32, &'static str, usize) -> Self::SerializeTupleVariant;
        serialize_struct_variant(&'static str, u32, &'static str, usize) -> Self::SerializeStructVariant;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // A value with a serializer of its own, as a status that the wire names by its letter.
    struct Grade(u8);

    impl Serialize for Grade {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            serializer.serialize_char(char::from(b'A' + self.0))
        }
    }

    // A value that no page may encode, which a hidden column holds.
    struct Secret;

    impl Serialize for Secret {
        fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom("a hidden column was encoded"))
        }
    }

    #[derive(Serialize)]
    struct Post {
        id: i64,
        title: &'static str,
        subtitle: Option<&'static str>,
        grade: Grade,
        views: u64,
        counts: Vec<i64>,
        secret: Secret,
    }

    // As `#[model]` writes a model with relations: the fields of a flattened map.
    #[derive(Serialize)]
    struct Article {
        id: i64,
        title: &'static str,
        #[serde(flatten)]
        replies: Map<String, Value>,
        #[serde(flatten)]
        secret: Hidden,
    }

    #[derive(Serialize)]
    struct Hidden {
        secret: Secret,
    }

    fn post() -> Post {
        Post {
            id: 1,
            title: "Hello",
            subtitle: None,
            grade: Grade(1),
            views: u64::MAX,
            counts: vec![1, i64::MIN],
            secret: Secret,
        }
    }

    fn shown<M: Serialize>(record: &M, names: &[&str]) -> Value {
        Value::Object(attributes_of(record, names, Map::new()).unwrap())
    }

    #[test]
    fn a_record_gives_the_attributes_that_a_page_names_as_the_wire_holds_them() {
        assert_eq!(
            shown(&post(), &["id", "title", "subtitle", "grade", "views", "counts"]),
            json!({
                "id": 1,
                "title": "Hello",
                "subtitle": null,
                "grade": "B",
                "views": "18446744073709551615",
                "counts": [1, "-9223372036854775808"],
            })
        );
    }

    #[test]
    fn a_record_gives_its_attributes_in_the_order_of_the_names() {
        let attributes = attributes_of(&post(), &["title", "missing", "id", "title"], Map::new()).unwrap();
        assert_eq!(
            attributes.keys().map(String::as_str).collect::<Vec<_>>(),
            ["title", "id"]
        );
    }

    #[test]
    fn a_hidden_column_is_never_encoded() {
        assert!(attributes_of(&post(), &["id", "secret"], Map::new()).is_err());
        assert_eq!(shown(&post(), &["id"]), json!({ "id": 1 }));
        assert_eq!(attribute_of(&post(), "views").unwrap(), json!("18446744073709551615"));
        assert_eq!(attribute_of(&post(), "missing").unwrap(), Value::Null);
    }

    #[test]
    fn a_model_with_relations_gives_its_attributes_and_the_values_beside_them() {
        let article = Article {
            id: 1,
            title: "Hello",
            replies: Map::from_iter([
                ("replies".to_owned(), json!([{ "id": 7 }])),
                ("replies_count".to_owned(), json!(1)),
            ]),
            secret: Hidden { secret: Secret },
        };
        let beside = Map::from_iter([
            ("replies_count".to_owned(), json!(3)),
            ("user__name".to_owned(), json!("Ann")),
            ("user__email".to_owned(), json!("ann@example.com")),
        ]);
        assert_eq!(
            Value::Object(attributes_of(&article, &["id", "user__name", "replies_count"], beside).unwrap()),
            json!({ "id": 1, "user__name": "Ann", "replies_count": 3 })
        );
        assert_eq!(
            shown(&article, &["title", "replies_count"]),
            json!({ "title": "Hello", "replies_count": 1 })
        );
    }

    #[test]
    fn a_record_serializes_as_an_object() {
        for error in [
            attributes_of(&"a record", &["id"], Map::new()),
            attributes_of(&["id"], &["id"], Map::new()),
        ] {
            let error = error.unwrap_err().to_string();
            assert!(error.contains("something other than an object"), "{error}");
        }
        assert_eq!(
            shown(&Some(json!({ "id": 1, "title": "Hello" })), &["id"]),
            json!({ "id": 1 })
        );
    }
}
