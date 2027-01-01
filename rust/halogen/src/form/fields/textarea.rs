use std::marker::PhantomData;

use crate::form::rules::text_rules;
use crate::form::{DefaultWith, Field, FormValue, derived, field, trimmed};
use crate::model_column::{ModelColumn, Text};
use crate::schema;

/// A multi-line text input, bound to a text column.
pub struct Textarea<M> {
    spec: TextareaSpec,
    model: PhantomData<fn() -> M>,
}

struct TextareaSpec {
    field: Field,
    rows: Option<u32>,
    autosize: bool,
    cols: Option<u32>,
    without_grammarly: bool,
}

impl<M> std::fmt::Debug for Textarea<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Textarea")
            .field("rows", &self.spec.rows)
            .field("autosize", &self.spec.autosize)
            .field("cols", &self.spec.cols)
            .field("without_grammarly", &self.spec.without_grammarly)
            .finish_non_exhaustive()
    }
}

impl<M> Textarea<M> {
    /// A textarea that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.rules_mut().text();
        field.set_json_schema(<String as FormValue>::json_schema);
        field.set_trims();
        if <C::Value as Text>::LOCALE_MAP {
            field.set_locale_map();
        }
        Self {
            spec: TextareaSpec {
                field,
                rows: None,
                autosize: false,
                cols: None,
                without_grammarly: false,
            },
            model: PhantomData,
        }
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.spec.field.set_default(value.into().into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.signature.clone()))`. A create also writes
    /// it when the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, S>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = S> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        S: Into<String>,
    {
        self.spec
            .field
            .set_default_with(default, |value| Some(value.into().into()));
        self
    }

    /// Shows `rows` lines of text. With [`autosize`](Self::autosize), it is the height the input
    /// starts at.
    pub fn rows(mut self, rows: u32) -> Self {
        self.spec.rows = Some(rows);
        self
    }

    /// Grows the input with its text, so that it never scrolls.
    pub fn autosize(mut self) -> Self {
        self.spec.autosize = true;
        self
    }

    /// Makes the input `cols` characters wide, rather than as wide as its column.
    pub fn cols(mut self, cols: u32) -> Self {
        self.spec.cols = Some(cols);
        self
    }

    /// Asks Grammarly's browser extension to leave the input alone, as for code or a log, whose
    /// text it would mark up.
    pub fn without_grammarly(mut self) -> Self {
        self.spec.without_grammarly = true;
        self
    }
}

impl TextareaSpec {
    fn to_builtin(&self) -> schema::Textarea {
        let rules = self.field.field_rules();
        schema::Textarea {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            rows: self.rows,
            autosize: self.autosize,
            cols: self.cols,
            without_grammarly: self.without_grammarly,
        }
    }
}

field!(Textarea, TextareaSpec);
derived!(Textarea);
trimmed!(Textarea);
text_rules!(Textarea);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponentSpec;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_textarea_sends_its_length_hints_and_whether_the_column_is_nullable() {
        let body = Textarea::new(Post::BODY)
            .min_length(3)
            .max_length(5_000)
            .placeholder("Say something");
        assert_eq!(
            serde_json::to_value(body.spec.to_schema()).unwrap(),
            json!({
                "component": "Textarea",
                "name": "body",
                "label": "Body",
                "required": false,
                "placeholder": "Say something",
                "nullable": true,
                "maxLength": 5_000,
                "minLength": 3,
            })
        );

        let title = Textarea::new(Post::TITLE).default("Untitled");
        assert!(!title.spec.field.is_nullable());
        assert_eq!(title.spec.field.default_value(), Some(&json!("Untitled")));
    }

    #[test]
    fn a_textarea_sends_its_rows_and_whether_it_grows() {
        let body = serde_json::to_value(Textarea::new(Post::BODY).rows(6).autosize().spec.to_schema()).unwrap();
        assert_eq!((&body["rows"], &body["autosize"]), (&json!(6), &json!(true)));
        let plain = serde_json::to_value(Textarea::new(Post::BODY).spec.to_schema()).unwrap();
        assert_eq!((plain.get("rows"), plain.get("autosize")), (None, None));
        assert_eq!((plain.get("cols"), plain.get("withoutGrammarly")), (None, None));
    }

    #[test]
    fn a_textarea_sends_its_width_and_whether_grammarly_reads_it() {
        let log =
            serde_json::to_value(Textarea::new(Post::BODY).cols(60).without_grammarly().spec.to_schema()).unwrap();
        assert_eq!((&log["cols"], &log["withoutGrammarly"]), (&json!(60), &json!(true)));
    }
}
