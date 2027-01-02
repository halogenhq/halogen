use std::marker::PhantomData;

use laravel::validation::Rule;
use serde_json::{Value, json};

use crate::form::{DefaultWith, Field, FormValue, RuleKind, field, json_schema};
use crate::model_column::{Code, ModelColumn};
use crate::schema::{self, Language};

/// An editor of code, bound to a text column, which it writes the code into as written, or to a
/// `serde_json::Value` column, or an `Option` of either. It numbers its lines and highlights
/// its [`language`](Self::language).
///
/// On a JSON column, the editor shows the column's JSON as indented text, the server rejects text
/// that isn't JSON, and the form writes the JSON that the text holds. On a nullable column, an empty
/// editor writes `null`.
///
/// ```ignore
/// CodeEditor::new(Settings::structured_data).language(Language::Json)
/// ```
pub struct CodeEditor<M> {
    spec: CodeEditorSpec,
    model: PhantomData<fn() -> M>,
}

struct CodeEditorSpec {
    field: Field,
    language: Option<Language>,
    json: bool,
}

impl<M> std::fmt::Debug for CodeEditor<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CodeEditor")
            .field("json", &self.spec.json)
            .finish_non_exhaustive()
    }
}

impl<M> CodeEditor<M> {
    /// A code editor that writes `column`, labelled from the column's name unless `label` sets
    /// another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Code,
    {
        let json = <C::Value as Code>::JSON;
        let mut field = Field::of(&column, <C::Value as Code>::NULLABLE);
        field.rules_mut().text();
        field.set_json_schema(if json {
            || json_schema::schema(json!({ "type": "string", "contentMediaType": "application/json" }))
        } else {
            <String as FormValue>::json_schema
        });
        if json {
            field.rules_mut().add(RuleKind::Json, Rule::json());
            field.add_format(|value| match value {
                Value::Null => Value::Null,
                value => serde_json::to_string_pretty(&value).map_or(Value::Null, Value::String),
            });
            if <C::Value as Code>::NULLABLE {
                field.add_mutate_dehydrated_state(|value: Option<Value>| value.map(parse));
            } else {
                field.add_mutate_dehydrated_state(parse);
            }
        }
        Self {
            spec: CodeEditorSpec {
                field,
                language: None,
                json,
            },
            model: PhantomData,
        }
    }

    /// Sets the code the create page starts with, which a create also writes when the input leaves
    /// the field out.
    pub fn default(mut self, code: impl Into<String>) -> Self {
        self.spec.field.set_default(Value::String(code.into()));
        self
    }

    /// Sets the code the create page starts with for the user who opens it, which `default` gives, as
    /// in `default_with(async |user: &User| Ok(user.snippet.clone()))`. A create also writes it when
    /// the input leaves the field out, as with [`default`](Self::default). An error of `default`
    /// answers the page.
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
            .set_default_with(default, |code| Some(Value::String(code.into())));
        self
    }

    /// Highlights `language`. [`Language::Json`] also requires JSON text, on the server too.
    pub fn language(mut self, language: Language) -> Self {
        if language == Language::Json && !self.spec.json && self.spec.language != Some(Language::Json) {
            self.spec.field.rules_mut().add(RuleKind::Json, Rule::json());
        }
        self.spec.language = Some(language);
        self
    }
}

impl CodeEditorSpec {
    fn to_builtin(&self) -> schema::CodeEditor {
        schema::CodeEditor {
            field: self.field.base(),
            language: self.language,
            nullable: self.field.is_nullable(),
        }
    }
}

field!(CodeEditor, CodeEditorSpec);

fn parse(value: Value) -> Value {
    match value {
        Value::String(text) => serde_json::from_str(&text).unwrap_or(Value::String(text)),
        value => value,
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    fn errors(form: &Form<Post>, name: &str, value: Value) -> Vec<String> {
        let input = serde_json::Map::from_iter([(name.to_owned(), value)]);
        let rules = form
            .spec
            .rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
        let mut validation = pin!(rules.validate(&input));
        let Poll::Ready(result) = validation.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("validation waited");
        };
        match result {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn a_json_editor_on_text_keeps_the_text_and_requires_json() {
        let editor = CodeEditor::new(Post::BODY)
            .language(Language::Json)
            .language(Language::Json);
        let schema = serde_json::to_value(editor.spec.to_schema()).unwrap();
        assert_eq!(schema["component"], json!("CodeEditor"));
        assert_eq!(
            (&schema["language"], &schema["nullable"]),
            (&json!("json"), &json!(true))
        );

        let form = Form::<Post>::new().components((editor,));
        assert_eq!(errors(&form, "body", json!("{\"a\": 1}")), Vec::<String>::new());
        assert_eq!(
            errors(&form, "body", json!("{a: 1}")),
            ["The body field must be a valid JSON string."]
        );
    }

    #[test]
    fn a_json_column_shows_indented_text_and_writes_the_json_it_holds() {
        let editor = CodeEditor::new(Post::SCHEMA);
        let form = Form::<Post>::new().components((editor,));
        assert_eq!(
            errors(&form, "schema", json!("[1, 2")),
            ["The schema field must be a valid JSON string."]
        );

        let field = form.fields().next().unwrap();
        assert_eq!(
            field.format_state(json!({ "a": [1] })),
            json!("{\n  \"a\": [\n    1\n  ]\n}")
        );
        assert_eq!(
            field.mutate_dehydrated_state(json!("{\"a\": 1}")).ok(),
            Some(json!({ "a": 1 }))
        );
        assert_eq!(parse(json!("\"text\"")), json!("text"));
    }
}
