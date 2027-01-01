use laravel::http::StatusCode;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::validation::{self, InvalidInput, Message, Rule, RuleError, Rules, ValidationError, ValidationRule};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::field_rules::UUID;
use super::*;
use crate::action::InputField;
use crate::form::expr::FieldStates;
use crate::form::{
    Checkbox, DatePicker, DateTimePicker, Form, IconPicker, Operation, Radio, Select, TagsInput, TextInput, Textarea,
    Toggle, field,
};
use crate::model_column::ModelColumn;
use crate::model_column::fixtures::Post;
use crate::ready::ready;

fn input(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!(),
    }
}

fn no_unique(_: &'static str) -> Rule {
    unreachable!("no field is unique")
}

fn errors(form: &Form<Post>, operation: Operation, value: Value) -> Vec<(String, Vec<String>)> {
    let Err(error) = ready(form.spec.rules(operation, no_unique).validate(&input(value))) else {
        return Vec::new();
    };
    let ValidationError::Invalid(invalid) = error else {
        panic!("validation failed to run: {error:?}");
    };
    invalid.errors().clone().into_iter().collect()
}

fn form() -> Form<Post> {
    Form::new().components((
        TextInput::new(Post::TITLE).required().max_length(10),
        Textarea::new(Post::BODY).min_length(3),
        TextInput::new(Post::SECRET).password().required_on(Operation::Create),
        Toggle::new(Post::PUBLISHED),
    ))
}

#[test]
fn modifiers_contribute_rules_in_order() {
    let form = Form::<Post>::new().components((TextInput::new(Post::TITLE)
        .required()
        .email()
        .length(5)
        .rule(Rule::alpha()),));
    let rules = form.fields().next().unwrap().rules();
    let debug = |rule: &Rule| format!("{rule:?}");
    assert_eq!(
        rules.iter().map(debug).collect::<Vec<_>>(),
        [
            Rule::required(),
            Rule::email(),
            Rule::min_length(5),
            Rule::max_length(5),
            Rule::alpha()
        ]
        .iter()
        .map(debug)
        .collect::<Vec<_>>()
    );
}

#[test]
fn a_resources_rules_compare_values_of_their_columns_type() {
    let rules: Rules = resource::Rules::<Post>::new()
        .field(Post::ID, [resource::Rule::one_of([7])])
        .field(Post::BODY, [resource::Rule::not_one_of([String::from("spam")])])
        .field(Post::TITLE, [Rule::max_length(3).into()])
        .into();
    let check = |value: Value| match ready(rules.validate(&input(value))) {
        Ok(()) => Vec::new(),
        Err(ValidationError::Invalid(invalid)) => invalid.errors().keys().cloned().collect(),
        Err(error) => panic!("validation failed to run: {error:?}"),
    };
    assert_eq!(
        check(json!({ "id": 7, "body": "ham", "title": "Hi" })),
        Vec::<String>::new()
    );
    assert_eq!(
        check(json!({ "id": 8, "body": "spam", "title": "Hello" })),
        ["id", "body", "title"]
    );
}

#[test]
fn required_on_applies_to_one_operation() {
    let form = form();
    let secret = form.fields().nth(2).unwrap();
    assert!(secret.is_required_on(Operation::Create));
    assert!(!secret.is_required_on(Operation::Edit));
    assert!(!secret.is_required());
}

#[test]
fn a_create_validates_every_shown_field_with_labels() {
    let errors = errors(
        &form(),
        Operation::Create,
        json!({ "title": "far too long a title", "body": "ab" }),
    );
    assert_eq!(
        errors,
        [
            (
                "title".to_owned(),
                vec!["The title field must not be greater than 10 characters.".to_owned()]
            ),
            (
                "body".to_owned(),
                vec!["The body field must be at least 3 characters.".to_owned()]
            ),
            ("secret".to_owned(), vec!["The secret field is required.".to_owned()]),
        ]
    );
}

#[test]
fn an_edit_skips_what_it_does_not_require_and_nullable_fields_take_null() {
    assert!(errors(&form(), Operation::Edit, json!({ "title": "Hello", "body": null })).is_empty());
    assert_eq!(errors(&form(), Operation::Edit, json!({ "title": "" }))[0].0, "title");
}

#[test]
fn a_choice_takes_no_blank_text_and_an_empty_one_chooses_nothing() {
    let choices: [Form<Post>; 4] = [
        Form::new().components((Select::new(Post::BODY).options([("a", "A")]),)),
        Form::new().components((Radio::new(Post::BODY).options([("a", "A")]),)),
        Form::new().components((Select::language(Post::BODY),)),
        Form::new().components((IconPicker::new(Post::BODY),)),
    ];
    for form in &choices {
        assert_eq!(
            errors(form, Operation::Edit, json!({ "body": "  " })),
            [("body".to_owned(), vec!["The selected body is invalid.".to_owned()])]
        );
        assert_eq!(
            validated(form, Operation::Edit, json!({ "body": "" })),
            Ok(json!({ "body": null }))
        );
    }

    let named = Form::<Post>::new().components((Select::new(Post::BODY).options([("", "None"), ("a", "A")]),));
    assert_eq!(
        validated(&named, Operation::Edit, json!({ "body": "" })),
        Ok(json!({ "body": "" }))
    );
    let required = Form::<Post>::new().components((Select::new(Post::BODY).options([("a", "A")]).required(),));
    assert_eq!(
        errors(&required, Operation::Edit, json!({ "body": "  " })),
        [("body".to_owned(), vec!["The body field is required.".to_owned()])]
    );
    // A column that isn't an `Option` has no nothing to choose, so the field asks for a choice, but a write that leaves it
    // out keeps what the column has.
    let title = Form::<Post>::new().components((Select::new(Post::TITLE).options([("a", "A")]),));
    let mark =
        |form: &Form<Post>| serde_json::to_value(form.spec.to_schema()).unwrap()["components"][0]["required"].clone();
    assert_eq!(mark(&title), json!(true));
    assert_eq!(errors(&title, Operation::Edit, json!({ "title": "  " })).len(), 1);
    for nothing in [json!(""), Value::Null] {
        let write = title
            .spec
            .validate(Operation::Create, input(json!({ "title": nothing })), None, no_unique);
        let error = ready(write).expect_err("a column that can't be empty");
        assert_eq!(
            error.downcast_ref::<InvalidInput>().expect("an error bag").errors()["title"],
            ["The title field is required."]
        );
    }
    assert_eq!(validated(&title, Operation::Create, json!({})), Ok(json!({})));
    let none = Form::<Post>::new().components((Select::new(Post::TITLE).options([("", "None"), ("a", "A")]),));
    assert_eq!(mark(&none), json!(false));
}

#[test]
fn hidden_fields_are_not_validated() {
    let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).required().hidden_on(Operation::Edit),));
    assert!(errors(&form, Operation::Edit, json!({})).is_empty());
    assert_eq!(errors(&form, Operation::Create, json!({})).len(), 1);
}

fn validated(form: &Form<Post>, operation: Operation, value: Value) -> Result<Value, Vec<String>> {
    match ready(form.spec.validate(operation, input(value), None, no_unique)) {
        Ok(written) => Ok(Value::Object(written)),
        Err(error) => Err(error
            .downcast_ref::<InvalidInput>()
            .expect("an error bag")
            .errors()
            .keys()
            .cloned()
            .collect()),
    }
}

#[test]
fn a_rule_over_another_field_answers_the_shared_cases() {
    #[derive(Deserialize)]
    struct Vectors {
        cases: Vec<Case>,
    }
    #[derive(Deserialize)]
    struct Case {
        name: String,
        rule: String,
        field: Compared,
        other: Compared,
        passes: bool,
    }
    #[derive(Deserialize)]
    struct Compared {
        kind: String,
        value: Option<Value>,
    }
    macro_rules! input {
        ($form:expr, $name:literal, $kind:expr, $rule:expr) => {
            match $kind {
                "number" => input!($form, $name, f64: $rule),
                "decimal" => input!($form, $name, Decimal: $rule),
                _ => input!($form, $name, String: $rule),
            }
        };
        ($form:expr, $name:literal, $value:ty: $rule:expr) => {{
            let input = TextInput::new(InputField::<Post, Option<$value>>::new($name));
            let other = InputField::<Post, Option<String>>::new("other");
            $form.components((match $rule {
                "same" => input.same(other),
                "different" => input.different(other),
                _ => input,
            },))
        }};
    }
    let vectors: Vectors =
        serde_json::from_str(include_str!("../../../../../conformance/vectors/rule-cases.json")).unwrap();
    for case in vectors.cases {
        let form = input!(
            Form::<Post>::new(),
            "field",
            case.field.kind.as_str(),
            case.rule.as_str()
        );
        let form = input!(form, "other", case.other.kind.as_str(), "");
        let sent = [("field", case.field.value), ("other", case.other.value)];
        let sent = sent
            .into_iter()
            .filter_map(|(name, value)| Some((name.to_owned(), value?)));
        let refused = validated(&form, Operation::Create, Value::Object(sent.collect()));
        assert_eq!(refused.is_ok(), case.passes, "{}: {}", case.rule, case.name);
    }
}

#[test]
fn a_field_that_an_expression_hides_is_neither_validated_nor_written() {
    let form = Form::<Post>::new().components((
        Toggle::new(Post::PUBLISHED),
        DateTimePicker::new(Post::PUBLISHED_AT)
            .required()
            .visible_when(field(Post::PUBLISHED).is_true()),
    ));
    for operation in [Operation::Create, Operation::Edit] {
        assert_eq!(
            validated(
                &form,
                operation,
                json!({ "published": false, "published_at": "not a date" })
            ),
            Ok(json!({ "published": false })),
        );
    }
    assert_eq!(
        validated(&form, Operation::Edit, json!({ "published": true })),
        Err(vec!["published_at".to_owned()])
    );
    assert_eq!(
        validated(
            &form,
            Operation::Edit,
            json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" })
        ),
        Ok(json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" })),
    );
    assert_eq!(
        errors(&form, Operation::Edit, json!({})).len(),
        1,
        "the rules alone leave expressions out"
    );
}

#[test]
fn required_when_and_disabled_when_apply_on_the_server() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE),
        Textarea::new(Post::BODY).required_when(field(Post::TITLE).eq("Draft").not()),
        TextInput::new(Post::SECRET)
            .password()
            .required()
            .disabled_when(field(Post::TITLE).is_in(["Draft", "Locked"])),
    ));
    assert_eq!(
        validated(&form, Operation::Edit, json!({ "title": "Hello" })),
        Err(vec!["body".to_owned(), "secret".to_owned()])
    );
    assert_eq!(
        validated(
            &form,
            Operation::Edit,
            json!({ "title": "Draft", "secret": "hunter22" })
        ),
        Ok(json!({ "title": "Draft" })),
        "a disabled field submits nothing"
    );
    assert_eq!(
        validated(&form, Operation::Edit, json!({ "title": "Locked", "body": " " })),
        Err(vec!["body".to_owned()])
    );
}

#[test]
fn a_create_doesnt_default_a_field_that_an_expression_hides() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE),
        Toggle::new(Post::PUBLISHED).hidden_when(field(Post::TITLE).filled()),
    ));
    assert_eq!(
        validated(&form, Operation::Create, json!({ "title": "Hello", "published": true })),
        Ok(json!({ "title": "Hello" }))
    );
    assert_eq!(
        validated(&form, Operation::Create, json!({})),
        Ok(json!({ "published": false }))
    );
}

#[test]
fn a_create_applies_defaults_before_the_expressions() {
    let locked = Form::<Post>::new().components((
        Select::new(Post::BODY)
            .options([("open", "Open"), ("locked", "Locked")])
            .default("locked"),
        TextInput::new(Post::TITLE).disabled_when(field(Post::BODY).eq("locked")),
    ));
    assert_eq!(
        validated(&locked, Operation::Create, json!({ "title": "Sneaked in" })),
        Ok(json!({ "body": "locked" })),
        "the default locks the title, as it does on the create page"
    );
    assert_eq!(
        validated(&locked, Operation::Create, json!({ "body": "open", "title": "Hello" })),
        Ok(json!({ "body": "open", "title": "Hello" }))
    );
    assert_eq!(
        validated(&locked, Operation::Edit, json!({ "title": "Hello" })),
        Ok(json!({ "title": "Hello" })),
        "an edit doesn't default what it leaves out"
    );

    let published = Form::<Post>::new().components((
        Toggle::new(Post::PUBLISHED).default(true),
        DateTimePicker::new(Post::PUBLISHED_AT).required_when(field(Post::PUBLISHED).is_true()),
    ));
    assert_eq!(
        validated(&published, Operation::Create, json!({})),
        Err(vec!["published_at".to_owned()])
    );
    assert_eq!(
        validated(
            &published,
            Operation::Create,
            json!({ "published_at": "2026-12-02T10:00:00Z" })
        ),
        Ok(json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" }))
    );
    assert_eq!(
        validated(&published, Operation::Create, json!({ "published": false })),
        Ok(json!({ "published": false }))
    );
}

#[test]
fn an_edit_applies_the_records_values_before_the_expressions() {
    let form = Form::<Post>::new().components((
        Select::new(Post::BODY)
            .options([("open", "Open"), ("locked", "Locked")])
            .default("open"),
        TextInput::new(Post::TITLE).disabled_when(field(Post::BODY).eq("locked")),
        Toggle::new(Post::PUBLISHED),
        DateTimePicker::new(Post::PUBLISHED_AT).required_when(field(Post::PUBLISHED).is_true()),
    ));
    let edit =
        |value, record| match ready(
            form.spec
                .validate(Operation::Edit, input(value), Some(&input(record)), no_unique),
        ) {
            Ok(written) => Ok(Value::Object(written)),
            Err(error) => Err(error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .keys()
                .cloned()
                .collect::<Vec<_>>()),
        };
    let locked = json!({ "body": "locked", "title": "Kept", "published": false, "published_at": null });
    assert_eq!(
        edit(json!({ "title": "Sneaked in" }), locked.clone()),
        Ok(json!({})),
        "the stored value locks the title, and isn't written back"
    );
    assert_eq!(
        edit(json!({ "body": "open", "title": "Hello" }), locked),
        Ok(json!({ "body": "open", "title": "Hello" })),
        "a submitted value wins over the stored one"
    );
    let published = json!({ "body": "open", "title": "Live", "published": true, "published_at": null });
    assert_eq!(
        edit(json!({ "title": "Live" }), published.clone()),
        Err(vec!["published_at".to_owned()])
    );
    assert_eq!(
        edit(
            json!({ "title": "Live", "published_at": "2026-12-02T10:00:00Z" }),
            published
        ),
        Ok(json!({ "title": "Live", "published_at": "2026-12-02T10:00:00Z" }))
    );
    assert_eq!(
        ready(form.spec.validate(
            Operation::Create,
            Map::new(),
            Some(&input(json!({ "body": "locked" }))),
            no_unique
        ))
        .map(Value::Object)
        .unwrap(),
        json!({ "body": "open", "published": false }),
        "a create starts from the defaults"
    );
}

#[test]
fn a_create_with_expressions_that_never_settle_is_rejected() {
    let form = Form::<Post>::new().components((
        Select::new(Post::BODY).options([("a", "A")]).default("a"),
        TextInput::new(Post::TITLE).hidden_when(field(Post::TITLE).filled()),
    ));
    assert_eq!(
        validated(&form, Operation::Create, json!({ "title": "Hello" })),
        Err(vec!["title".to_owned()])
    );
    assert_eq!(form.spec.check(&[]), Err(SchemaError::ExpressionCycle(vec!["title"])));
}

#[test]
fn a_distinct_field_outside_any_list_keeps_the_form_from_booting() {
    let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).distinct(),));
    let error = form.spec.check(&[]).unwrap_err();
    assert_eq!(error, SchemaError::DistinctOutsideList { field: ["title"] });
    assert!(
        error
            .to_string()
            .starts_with("`title` is `distinct()`, which only a list checks"),
        "{error}"
    );

    let sibling =
        Form::<Post>::new().components((Select::new(Post::BODY).options([("a", "A")]).distinct_sibling_options(),));
    assert_eq!(sibling.spec.check(&[]).unwrap_err().fields(), ["body"]);
    assert_eq!(sibling.spec.check_item_form(), Ok(()), "a list's items may be distinct");
}

#[test]
fn numeric_and_integer_take_a_number_written_as_text() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).numeric(),
        TextInput::new(Post::SECRET).integer(),
    ));
    for (title, secret) in [
        (json!("1.5"), json!("-42")),
        (json!(" 1e3 "), json!("7")),
        (json!("2.5"), json!("+3")),
    ] {
        assert!(messages(&form, Operation::Edit, json!({ "title": title, "secret": secret })).is_empty());
    }
    let invalid = errors(&form, Operation::Edit, json!({ "title": "NaN", "secret": "1.5" }));
    assert_eq!(
        invalid,
        [
            ("title".to_owned(), vec!["The title field must be a number.".to_owned()]),
            (
                "secret".to_owned(),
                vec!["The secret field must be an integer.".to_owned()]
            ),
        ]
    );
}

#[test]
fn regex_and_tel_and_url_check_the_format() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).regex("^[a-z-]+$"),
        TextInput::new(Post::BODY).url(),
        TextInput::new(Post::SECRET).tel(),
    ));
    assert!(
        errors(
            &form,
            Operation::Edit,
            json!({ "title": "a-slug", "body": "https://example.com", "secret": "(555) 010-0000" })
        )
        .is_empty()
    );
    let invalid = errors(
        &form,
        Operation::Edit,
        json!({ "title": "Not a slug", "body": "nope", "secret": "call me" }),
    );
    assert_eq!(
        invalid.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
        ["title", "body", "secret"]
    );
}

#[test]
fn an_invalid_regex_keeps_the_form_from_booting() {
    let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).regex("("),));
    let error = form.spec.check(&[]).unwrap_err();
    assert_eq!(error.fields(), ["title"]);
    assert!(
        error.to_string().starts_with("`title` has an invalid regex `(`: "),
        "{error}"
    );
}

#[test]
fn unique_fields_get_the_resources_rule() {
    let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).required().unique(),));
    assert!(form.fields().next().unwrap().is_unique());
    let mut columns = Vec::new();
    let rules = form.spec.rules(Operation::Edit, |column| {
        columns.push(column);
        Rule::alpha().message("The :attribute has already been taken.")
    });
    assert_eq!(columns, ["title"]);
    assert!(ready(rules.validate(&input(json!({ "title": "free" })))).is_ok());
    let Err(ValidationError::Invalid(invalid)) = ready(rules.validate(&input(json!({ "title": "taken1" })))) else {
        panic!("the stand-in unique rule rejects digits");
    };
    assert_eq!(invalid.errors()["title"], ["The title has already been taken."]);
}

#[test]
fn validating_returns_the_written_input_or_a_422() {
    fn is_send<T: Send>(_: T) {}
    let form = form();
    is_send(form.spec.validate(Operation::Edit, Map::new(), None, |_| Rule::alpha()));
    let written = ready(form.spec.validate(
        Operation::Create,
        input(json!({ "title": "Hello", "secret": "hunter22", "id": 7 })),
        None,
        no_unique,
    ))
    .unwrap();
    assert_eq!(
        Value::Object(written),
        json!({ "title": "Hello", "secret": "hunter22", "published": false })
    );

    let edited = ready(form.spec.validate(
        Operation::Edit,
        input(json!({ "title": "Hello", "secret": "" })),
        None,
        no_unique,
    ))
    .unwrap();
    assert_eq!(Value::Object(edited), json!({ "title": "Hello" }));

    let error = ready(
        form.spec
            .validate(Operation::Create, input(json!({ "title": "" })), None, no_unique),
    )
    .unwrap_err();
    assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
    assert_eq!(
        invalid.errors().keys().map(String::as_str).collect::<Vec<_>>(),
        ["title", "secret"]
    );
}

#[test]
fn a_required_column_must_be_required_on_create() {
    let required = ["title", "secret", "id"];
    assert_eq!(form().spec.check(&required), Ok(()));
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE),
        TextInput::new(Post::SECRET)
            .password()
            .required()
            .hidden_on(Operation::Create),
        TextInput::new(Post::SECRET).password().required_on(Operation::Edit),
        Textarea::new(Post::BODY),
        DateTimePicker::new(Post::CREATED_AT),
        DateTimePicker::new(Post::PUBLISHED_AT),
        Select::new(Post::ID).options([(1, "First")]),
        Toggle::new(Post::PUBLISHED),
    ));
    let error = form.spec.check(&required).unwrap_err();
    assert_eq!(error.fields(), ["title", "secret", "secret", "id"]);
    assert!(
        error
            .to_string()
            .starts_with("a create could leave out `title`, `secret`")
    );
    let defaulted = Form::<Post>::new().components((TextInput::new(Post::TITLE).default("Untitled"),));
    assert_eq!(defaulted.spec.check(&required), Ok(()));
    let conditional = Form::<Post>::new().components((
        TextInput::new(Post::TITLE)
            .required()
            .disabled_when(field(Post::BODY).filled()),
        TextInput::new(Post::SECRET)
            .required()
            .required_when(field(Post::BODY).filled()),
    ));
    assert_eq!(conditional.spec.check(&required).unwrap_err().fields(), ["title"]);
    let cycle = Form::<Post>::new().components((
        TextInput::new(Post::TITLE)
            .required()
            .visible_when(field(Post::BODY).filled()),
        Textarea::new(Post::BODY).disabled_when(field(Post::TITLE).eq("Locked")),
    ));
    let error = cycle.spec.check(&required).unwrap_err();
    assert_eq!(error, SchemaError::ExpressionCycle(vec!["title", "body"]));
    assert_eq!(
        error.to_string(),
        "the expressions that hide or disable `title`, `body` read one another in a cycle (`title` → `body` → \
         `title`), so the form could never settle which fields it submits: a field's `visible_when`, \
         `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own expressions read it"
    );
    let unchecked =
        Form::<Post>::new().components((TextInput::new(Post::TITLE), DateTimePicker::new(Post::CREATED_AT)));
    assert_eq!(
        unchecked.spec.check(&["secret"]),
        Ok(()),
        "a `#[default]` column or a timestamp needn't be required"
    );
}

#[test]
fn client_hints_are_in_the_schema() {
    let schema = serde_json::to_value(
        Form::<Post>::new()
            .components((
                TextInput::new(Post::TITLE)
                    .required()
                    .max_length(255)
                    .min_length(3)
                    .regex("^[a-z]+$"),
                TextInput::new(Post::SECRET).password().required_on(Operation::Create),
                TextInput::new(Post::BODY).numeric(),
                TextInput::new(Post::BODY).integer(),
                TextInput::new(Post::BODY).email(),
                Toggle::new(Post::PUBLISHED).default(true),
            ))
            .to_schema(),
    )
    .unwrap();
    let components = &schema["components"];
    assert_eq!(
        components[0],
        json!({
            "component": "TextInput",
            "name": "title",
            "label": "Title",
            "required": true,
            "maxLength": 255,
            "minLength": 3,
            "pattern": "^[a-z]+$",
        })
    );
    assert_eq!(components[1]["required"], json!(false));
    assert_eq!(components[1]["requiredOn"], json!(["create"]));
    assert_eq!(components[2]["inputMode"], json!("decimal"));
    assert_eq!(components[3]["inputMode"], json!("numeric"));
    assert_eq!(components[4]["type"], json!("email"));
    assert_eq!(components[5]["default"], json!(true));
}

fn messages(form: &Form<Post>, operation: Operation, value: Value) -> Vec<(String, Vec<String>)> {
    match ready(form.spec.validate(operation, input(value), None, no_unique)) {
        Ok(_) => Vec::new(),
        Err(error) => error
            .downcast_ref::<InvalidInput>()
            .expect("an error bag")
            .errors()
            .clone()
            .into_iter()
            .collect(),
    }
}

struct SecretConfirmation;

impl ModelColumn<Post> for SecretConfirmation {
    type Value = String;

    fn name(&self) -> &'static str {
        "secret_confirmation"
    }

    fn is_extra_input(&self) -> bool {
        true
    }
}

#[test]
fn an_extra_input_is_validated_but_never_written_nor_shown_on_the_view_page() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::SECRET).password().confirmed(),
        TextInput::new(SecretConfirmation).password(),
    ));
    let confirmation = form.fields().nth(1).unwrap();
    assert!(confirmation.is_extra_input() && !form.fields().next().unwrap().is_extra_input());
    assert!(confirmation.is_hidden_on(Operation::View) && !confirmation.is_hidden_on(Operation::Edit));
    assert_eq!(form.spec.writable(Operation::Create), ["secret"]);

    assert_eq!(
        messages(
            &form,
            Operation::Create,
            json!({ "secret": "hunter22", "secret_confirmation": "hunter2" })
        ),
        [(
            "secret".to_owned(),
            vec!["The secret field confirmation does not match.".to_owned()]
        )]
    );
    assert_eq!(
        validated(
            &form,
            Operation::Create,
            json!({ "secret": "hunter22", "secret_confirmation": "hunter22" })
        ),
        Ok(json!({ "secret": "hunter22", "secret_confirmation": "hunter22" })),
    );
    let schema = serde_json::to_value(form.to_schema()).unwrap();
    assert_eq!(schema["components"][1]["name"], json!("secret_confirmation"));
    assert_eq!(schema["components"][1]["type"], json!("password"));
}

#[test]
fn text_is_trimmed_and_stripped_before_it_is_validated_but_a_password_is_kept_as_typed() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).required(),
        Textarea::new(Post::BODY).strip_characters(["*"]),
        TextInput::new(Post::SECRET).password(),
    ));
    assert_eq!(
        validated(&form, Operation::Create, json!({ "title": " \t ", "secret": " s " })),
        Err(vec!["title".to_owned()]),
        "a title of whitespace alone is still missing"
    );
    assert_eq!(
        validated(
            &form,
            Operation::Create,
            json!({ "title": " Rust ", "body": " ** ", "secret": " s " })
        ),
        Ok(json!({ "title": "Rust", "body": null, "secret": " s " })),
    );
    let kept =
        Form::<Post>::new().components((TextInput::new(Post::TITLE).without_trim().strip_characters([",", "."]),));
    assert_eq!(
        validated(&kept, Operation::Create, json!({ "title": " 1,000.5 " })),
        Ok(json!({ "title": " 10005 " })),
    );
}

#[test]
fn a_field_dehydrated_when_hidden_keeps_its_value_while_an_expression_hides_it() {
    let form = Form::<Post>::new().components((
        Toggle::new(Post::PUBLISHED),
        DateTimePicker::new(Post::PUBLISHED_AT)
            .required()
            .visible_when(field(Post::PUBLISHED).is_true())
            .dehydrated_when_hidden(),
    ));
    assert_eq!(
        validated(&form, Operation::Edit, json!({ "published": false })),
        Err(vec!["published_at".to_owned()])
    );
    assert_eq!(
        validated(
            &form,
            Operation::Edit,
            json!({ "published": false, "published_at": "2026-12-02T10:00:00Z" })
        ),
        Ok(json!({ "published": false, "published_at": "2026-12-02T10:00:00Z" })),
    );
    let schema = serde_json::to_value(form.to_schema()).unwrap();
    assert_eq!(schema["components"][1]["dehydratedWhenHidden"], json!(true));
}

#[test]
fn the_bounds_of_an_amount_in_minor_units_read_as_amounts() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::VIEWS)
            .minor_units()
            .min_value(1000)
            .max_value(500_000)
            .multiple_of(5)
            .gt(Post::RATING)
            .money("USD")
            .validation_message(RuleKind::MaxValue, "At most :max."),
        TextInput::new(Post::RATING),
    ));
    let said = |views: i64, rating: i64| -> Vec<String> {
        messages(&form, Operation::Create, json!({ "views": views, "rating": rating }))
            .into_iter()
            .flat_map(|(_, messages)| messages)
            .collect()
    };
    assert!(said(2000, 5).is_empty());
    assert_eq!(said(1999, 5), ["The views field must be a multiple of 0.05 USD."]);
    assert_eq!(
        said(995, 1999),
        [
            "The views field must be at least 10.00 USD.",
            "The views field must be greater than 19.99 USD."
        ]
    );
    assert_eq!(said(500_005, 5), ["At most 5000.00 USD."]);
    let described = form.fields().next().unwrap().json_schema().to_value();
    assert_eq!(
        (&described["description"], &described["minimum"]),
        (
            &json!("An amount in the smallest unit of USD: 1999 is 19.99 USD."),
            &json!(1000)
        )
    );

    let unnamed = Form::<Post>::new().components((TextInput::new(Post::VIEWS).minor_units(),));
    let error = unnamed.spec.check(&[]).unwrap_err();
    assert_eq!(error.fields(), ["views"]);
    assert!(error.to_string().contains("without a currency"), "{error}");
}

#[test]
fn an_amount_takes_its_currency_from_another_field() {
    let price = || TextInput::new(Post::VIEWS).money_from(Post::TITLE);
    let with = |input| Form::<Post>::new().components((TextInput::new(Post::TITLE), input));
    let form = with(price().money("USD").minor_units().min_value(0));
    assert!(form.spec.check(&[]).is_ok());
    let said = messages(&form, Operation::Create, json!({ "title": "JPY", "views": -1 }));
    assert_eq!(
        said,
        [(
            "views".to_owned(),
            vec!["The views field must be at least 0.".to_owned()]
        )]
    );
    let described = form.fields().nth(1).unwrap().json_schema().to_value();
    assert_eq!(
        described["description"],
        json!("An amount in the smallest unit of the currency in `title`: 1999 is 19.99 USD.")
    );

    let problem = |form: Form<Post>| form.spec.check(&[]).unwrap_err().to_string();
    let alone = problem(Form::new().components((price(),)));
    assert!(
        alone.contains("from `title`, which no field of the form writes"),
        "{alone}"
    );
    let bounded = problem(with(price().money("USD").minor_units().min_value(1000)));
    assert!(bounded.contains("keep a bound of zero alone"), "{bounded}");
}

#[test]
fn cross_field_rules_compare_with_other_fields() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).same(Post::BODY),
        Textarea::new(Post::BODY)
            .required_if(Post::TITLE, "Draft")
            .prohibited_if(Post::PUBLISHED, true),
        Toggle::new(Post::PUBLISHED),
        TextInput::new(Post::VIEWS).gt(Post::RATING).multiple_of(5),
        TextInput::new(Post::RATING),
        DateTimePicker::new(Post::PUBLISHED_AT).after(Post::CREATED_AT),
        DateTimePicker::new(Post::CREATED_AT),
    ));
    let fields = |value| {
        messages(&form, Operation::Create, value)
            .into_iter()
            .map(|(field, _)| field)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        fields(json!({
            "title": "Draft",
            "published": false,
            "views": 10,
            "rating": 4.5,
            "published_at": "2026-12-01T00:00:00Z",
            "created_at": "2026-12-02T00:00:00Z",
        })),
        ["title", "body", "published_at"]
    );
    assert_eq!(
        fields(json!({ "title": "Post", "body": "Hello", "published": true, "views": 3, "rating": 4.5 })),
        ["title", "body", "views"]
    );
    assert!(
        fields(json!({
            "title": "Hello",
            "body": "Hello",
            "published": false,
            "views": 10,
            "rating": 4.5,
            "published_at": "2026-12-03T00:00:00Z",
            "created_at": "2026-12-02T00:00:00Z",
        }))
        .is_empty()
    );

    let schema = serde_json::to_value(form.to_schema()).unwrap();
    assert_eq!(
        schema["components"][1]["requiredWhen"],
        json!({ "op": "eq", "field": "title", "value": "Draft" })
    );
    assert_eq!(schema["components"][3]["step"], json!(5));
}

#[test]
fn required_if_adds_to_required_when() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE),
        Textarea::new(Post::BODY)
            .required_when(field(Post::TITLE).eq("Draft"))
            .required_if(Post::TITLE, "Review")
            .required_if(Post::TITLE, "Final"),
    ));
    let schema = serde_json::to_value(form.to_schema()).unwrap();
    assert_eq!(schema["components"][1]["requiredWhen"]["op"], json!("or"));
    assert_eq!(
        schema["components"][1]["requiredWhen"]["exprs"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    for title in ["Draft", "Review", "Final"] {
        assert_eq!(
            errors(&form, Operation::Create, json!({ "title": title })).len(),
            0,
            "rules alone"
        );
        assert_eq!(
            validated(&form, Operation::Create, json!({ "title": title })),
            Err(vec!["body".to_owned()])
        );
    }
    assert!(validated(&form, Operation::Create, json!({ "title": "Other" })).is_ok());
}

#[test]
fn required_unless_with_without_and_if_accepted_read_the_other_fields() {
    let form = |body| Form::<Post>::new().components((TextInput::new(Post::TITLE), Toggle::new(Post::PUBLISHED), body));
    let body = || Err(vec!["body".to_owned()]);
    let check = |form: &Form<Post>, title: &str, published: bool| {
        validated(
            form,
            Operation::Create,
            json!({ "title": title, "published": published }),
        )
        .map(|_| ())
    };

    let unless = form(Textarea::new(Post::BODY).required_unless(Post::TITLE, "Draft"));
    assert_eq!(check(&unless, "Launch", false), body());
    assert_eq!(check(&unless, "Draft", false), Ok(()));

    let with = form(Textarea::new(Post::BODY).required_with(Post::TITLE));
    assert_eq!(check(&with, "Launch", false), body());
    assert_eq!(check(&with, "", false), Ok(()));

    let without = form(Textarea::new(Post::BODY).required_without(Post::TITLE));
    assert_eq!(check(&without, "", false), body());
    assert_eq!(check(&without, "Launch", false), Ok(()));

    let accepted = form(Textarea::new(Post::BODY).required_if_accepted(Post::PUBLISHED));
    assert_eq!(check(&accepted, "Launch", true), body());
    assert_eq!(check(&accepted, "Launch", false), Ok(()));

    let schema =
        |form: &Form<Post>| serde_json::to_value(form.to_schema()).unwrap()["components"][2]["requiredWhen"].clone();
    assert_eq!(schema(&with), json!({ "op": "filled", "field": "title" }));
    assert_eq!(
        schema(&without),
        json!({ "op": "not", "expr": { "op": "filled", "field": "title" } })
    );
    assert_eq!(schema(&accepted), json!({ "op": "isTrue", "field": "published" }));
}

#[test]
fn prefix_format_and_comparison_rules_check_as_laravels_do() {
    let fields = |form: &Form<Post>, value| {
        errors(form, Operation::Create, value)
            .into_iter()
            .map(|(field, _)| field)
            .collect::<Vec<_>>()
    };

    let stream = Form::<Post>::new().components((
        TextInput::new(Post::TITLE)
            .starts_with(["https://", "rtmps://"])
            .doesnt_end_with(["/"])
            .not_regex(r"\s"),
        Textarea::new(Post::BODY).ends_with([".md"]).doesnt_start_with(["_"]),
    ));
    assert!(
        fields(
            &stream,
            json!({ "title": "rtmps://live.theforge.test/key", "body": "notes.md" })
        )
        .is_empty()
    );
    assert_eq!(fields(&stream, json!({ "title": "rtmp://live/" })), ["title"]);
    assert_eq!(fields(&stream, json!({ "title": "https://a b" })), ["title"]);
    assert_eq!(fields(&stream, json!({ "body": "_notes.md" })), ["body"]);
    assert_eq!(fields(&stream, json!({ "body": "notes.txt" })), ["body"]);

    let formats = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).ascii().different(Post::BODY),
        Textarea::new(Post::BODY).ulid(),
    ));
    assert!(
        fields(
            &formats,
            json!({ "title": "Forge", "body": "01ARZ3NDEKTSV4RRFFQ69G5FAV" })
        )
        .is_empty()
    );
    assert_eq!(
        fields(&formats, json!({ "title": "Tiếng Việt", "body": "not a ulid" })),
        ["title", "body"]
    );
    assert_eq!(
        fields(
            &formats,
            json!({ "title": "01ARZ3NDEKTSV4RRFFQ69G5FAV", "body": "01ARZ3NDEKTSV4RRFFQ69G5FAV" })
        ),
        ["title"]
    );

    let addresses = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).mac_address(),
        Textarea::new(Post::BODY).ipv4(),
    ));
    assert!(
        fields(
            &addresses,
            json!({ "title": "00:1A:2B:3C:4D:5E", "body": "203.0.113.7" })
        )
        .is_empty()
    );
    assert_eq!(
        errors(
            &addresses,
            Operation::Create,
            json!({ "title": "00:1A", "body": "2001:db8::1" })
        ),
        [
            (
                "title".to_owned(),
                vec!["The title field must be a valid MAC address.".to_owned()]
            ),
            (
                "body".to_owned(),
                vec!["The body field must be a valid IPv4 address.".to_owned()]
            ),
        ]
    );
    let ipv6 = Form::<Post>::new().components((Textarea::new(Post::BODY).ipv6(),));
    assert!(fields(&ipv6, json!({ "body": "2001:db8::1" })).is_empty());
    assert_eq!(
        errors(&ipv6, Operation::Create, json!({ "body": "203.0.113.7" }))[0].1,
        ["The body field must be a valid IPv6 address."]
    );
}

#[test]
fn an_invalid_not_regex_keeps_the_form_from_booting() {
    let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).not_regex("["),));
    assert_eq!(form.spec.check(&[]).unwrap_err().fields(), ["title"]);
}

#[test]
fn exists_in_takes_the_columns_rule_and_its_scope() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::VIEWS).exists_in(Post::ID),
        TextInput::new(Post::TITLE).exists_in_where(Post::ID, |rule| rule.message("No such post.")),
    ));
    assert!(errors(&form, Operation::Create, json!({ "views": 1, "title": "2" })).is_empty());
    assert_eq!(
        errors(&form, Operation::Create, json!({ "views": 3, "title": "4" })),
        [
            ("views".to_owned(), vec!["The selected views is invalid.".to_owned()]),
            ("title".to_owned(), vec!["No such post.".to_owned()]),
        ]
    );
}

#[test]
#[should_panic(expected = "a character count shows under the input: give it to `below_content`")]
fn a_character_count_goes_under_the_input() {
    let _ = TextInput::new(Post::TITLE).after_label(crate::form::Slot::character_count());
}

#[test]
fn a_text_takes_no_number_and_a_number_column_takes_one() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE),
        TextInput::new(Post::SECRET).integer(),
        TextInput::new(Post::VIEWS),
    ));
    assert_eq!(
        messages(
            &form,
            Operation::Create,
            json!({ "title": 2026, "secret": 7, "views": 2026 })
        ),
        ["title", "secret"].map(|name| (name.to_owned(), vec![format!("The {name} field must be a string.")]))
    );
}

#[test]
fn a_value_of_another_type_gives_a_text_one_message() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE)
            .required()
            .email()
            .length(5)
            .regex("^[a-z]+$")
            .rule(Rule::alpha()),
        Textarea::new(Post::BODY).min_length(30).max_length(40),
    ));
    let own = || {
        Rules::new()
            .field("title", [Rule::max_length(3)])
            .field("body", [Rule::max_length(3)])
    };
    for value in [json!(2026), json!(true), json!(["a"]), json!({ "a": 1 })] {
        let input = input(json!({ "title": value, "body": value }));
        let rules = form.spec.extend_rules(
            own(),
            Operation::Create,
            &input,
            &FieldStates::default(),
            |name| Some(no_unique(name)),
            &Wording::english(),
        );
        let Err(ValidationError::Invalid(invalid)) = ready(rules.validate(&input)) else {
            panic!("{input:?} is no text");
        };
        assert_eq!(invalid.errors()["title"], ["The title field must be a string."]);
        assert_eq!(invalid.errors()["body"], ["The body field must be a string."]);
    }

    let tags = Form::<Post>::new().components((TagsInput::new(Post::TAGS).tag_rules([
        Rule::max_length(5),
        Rule::alpha(),
        Rule::lowercase(),
    ]),));
    let value = input(json!({ "tags": ["go", 2026] }));
    let rules = tags.spec.extend_rules(
        Rules::new(),
        Operation::Create,
        &value,
        &FieldStates::default(),
        |name| Some(no_unique(name)),
        &Wording::english(),
    );
    let Err(ValidationError::Invalid(invalid)) = ready(rules.validate(&value)) else {
        panic!("a number is no tag");
    };
    assert_eq!(invalid.errors()["tags.1"].len(), 1, "{invalid:?}");
}

#[test]
fn text_rules_check_the_format_and_give_the_browser_their_patterns() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE)
            .alpha_dash()
            .one_of(["draft-1", "draft-2", "é_3"]),
        TextInput::new(Post::BODY).hex_color(),
    ));
    let schema = serde_json::to_value(form.to_schema()).unwrap();
    assert_eq!(schema["components"][0]["pattern"], json!(r"^[\p{L}\p{M}\p{N}_\-]+$"));
    assert_eq!(
        schema["components"][1]["pattern"],
        json!("^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$")
    );
    assert_eq!(
        errors(&form, Operation::Create, json!({ "title": "é_3", "body": "#f59e0b" })).len(),
        0
    );
    assert_eq!(
        errors(
            &form,
            Operation::Create,
            json!({ "title": "draft 3", "body": "f59e0b" })
        ),
        [
            (
                "title".to_owned(),
                vec![
                    "The title field must only contain letters, numbers, dashes, and underscores.".to_owned(),
                    "The selected title is invalid.".to_owned(),
                ]
            ),
            (
                "body".to_owned(),
                vec!["The body field must be a valid hexadecimal color.".to_owned()]
            ),
        ]
    );
    let json = Form::<Post>::new().components((Textarea::new(Post::BODY).json(),));
    assert_eq!(errors(&json, Operation::Create, json!({ "body": "[1, 2]" })).len(), 0);
    assert_eq!(
        errors(&json, Operation::Create, json!({ "body": "[1, 2" }))[0].1,
        ["The body field must be a valid JSON string."]
    );

    let several = Form::<Post>::new().components((TextInput::new(Post::TITLE)
        .uuid()
        .regex("^[0-9a-f-]+$")
        .not_one_of(["00000000-0000-0000-0000-000000000000"]),));
    let schema = serde_json::to_value(several.to_schema()).unwrap();
    assert_eq!(
        schema["components"][0]["pattern"],
        json!(format!("(?=(?:{UUID})$)(?=(?:^[0-9a-f-]+$)$).*"))
    );
    assert_eq!(
        errors(
            &several,
            Operation::Create,
            json!({ "title": "00000000-0000-0000-0000-000000000000" })
        )[0]
        .1,
        ["The selected title is invalid."]
    );
}

type Day = DateTimePicker<Post, Option<Timestamp>>;

#[test]
fn a_picker_without_a_time_compares_its_day_whatever_the_time_behind_it() {
    // The record keeps 16:05 behind the day that nobody picked anew, and the form writes a picked day as its midnight.
    let passes = |rule: fn(Day) -> Day, day| {
        let form = Form::<Post>::new().components((
            rule(DatePicker::new(Post::PUBLISHED_AT)),
            DatePicker::new(Post::PUBLISHED_UNTIL),
        ));
        let sent = input(json!({ "published_at": day, "published_until": "2026-03-20T16:05:00Z" }));
        let input = form.spec.dehydrate(Operation::Edit, sent, None).unwrap();
        errors(&form, Operation::Edit, Value::Object(input)).is_empty()
    };
    let (before, on, later, after) = ("2026-03-19", "2026-03-20", "2026-03-20T18:00:00Z", "2026-03-21");
    assert!(passes(|field| field.after_or_equal(Post::PUBLISHED_UNTIL), on));
    assert!(!passes(|field| field.after_or_equal(Post::PUBLISHED_UNTIL), before));
    assert!(!passes(|field| field.after(Post::PUBLISHED_UNTIL), later));
    assert!(passes(|field| field.after(Post::PUBLISHED_UNTIL), after));
    assert!(!passes(|field| field.before(Post::PUBLISHED_UNTIL), on));
    assert!(passes(|field| field.before(Post::PUBLISHED_UNTIL), before));
    assert!(passes(|field| field.before_or_equal(Post::PUBLISHED_UNTIL), later));
    assert!(!passes(|field| field.before_or_equal(Post::PUBLISHED_UNTIL), after));
    assert!(passes(|field| field.same(Post::PUBLISHED_UNTIL), on));
    assert!(!passes(|field| field.same(Post::PUBLISHED_UNTIL), after));
    assert!(!passes(|field| field.different(Post::PUBLISHED_UNTIL), on));
    assert!(passes(|field| field.different(Post::PUBLISHED_UNTIL), after));

    let timed = Form::<Post>::new().components((
        DatePicker::new(Post::PUBLISHED_AT).before(Post::PUBLISHED_UNTIL),
        DateTimePicker::new(Post::PUBLISHED_UNTIL),
    ));
    let input = json!({ "published_at": "2026-03-20T18:00:00Z", "published_until": "2026-03-20T16:05:00Z" });
    assert!(
        errors(&timed, Operation::Edit, input).is_empty(),
        "a field that shows its time keeps it"
    );
}

#[test]
fn validation_messages_and_attributes_replace_the_rules_own() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE)
            .required()
            .max_length(5)
            .unique()
            .validation_attribute("headline")
            .validation_message(RuleKind::MaxLength, "Keep the :attribute under :max characters.")
            .validation_message(RuleKind::Unique, "Another post has this :attribute."),
        TextInput::new(Post::VIEWS).validation_message(RuleKind::Integer, "Whole :attribute only."),
        Checkbox::new(Post::PUBLISHED)
            .accepted()
            .validation_message(RuleKind::Accepted, "Publish it."),
    ));
    let errors = |value| {
        let unique = |_| Rule::custom(Taken);
        let Err(ValidationError::Invalid(invalid)) =
            ready(form.spec.rules(Operation::Create, unique).validate(&input(value)))
        else {
            panic!("the input is invalid");
        };
        invalid.errors().clone().into_iter().collect::<Vec<_>>()
    };
    assert_eq!(
        errors(json!({ "views": 1.5, "published": false })),
        [
            ("title".to_owned(), vec!["The headline field is required.".to_owned()]),
            ("views".to_owned(), vec!["Whole views only.".to_owned()]),
            ("published".to_owned(), vec!["Publish it.".to_owned()]),
        ]
    );
    assert_eq!(
        errors(json!({ "title": "Far too long", "published": true }))[0].1,
        [
            "Keep the headline under 5 characters.",
            "Another post has this headline.",
        ]
    );
}

#[test]
fn validation_messages_and_attributes_may_be_the_applications() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).required().validation_attribute("Calendar"),
        Checkbox::new(Post::PUBLISHED)
            .accepted()
            .validation_message(RuleKind::Accepted, "Calendar"),
    ));
    assert_eq!(
        errors(&form, Operation::Create, json!({ "published": false })),
        [
            ("title".to_owned(), vec!["The Calendar field is required.".to_owned()]),
            ("published".to_owned(), vec!["Calendar".to_owned()]),
        ]
    );
}

#[derive(Debug, Clone, Copy)]
struct Taken;

impl ValidationRule for Taken {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        Err(field.reject(Message::new("The :attribute has already been taken.")))
    }
}

#[test]
fn unique_where_changes_the_columns_unique_rule() {
    let form = Form::<Post>::new().components((
        TextInput::new(Post::TITLE).unique_where(|rule| format!("{rule} where team_id = 7")),
        TextInput::new(Post::BODY).unique(),
    ));
    let [title, body] = [0, 1].map(|index| form.fields().nth(index).unwrap());
    assert!(title.is_unique() && body.is_unique());
    assert_eq!(title.modify_unique("unique".to_owned()), "unique where team_id = 7");
    assert_eq!(title.modify_unique(7), 7, "a rule of another type is left as it is");
    assert_eq!(body.modify_unique("unique".to_owned()), "unique");
}

#[test]
fn labels_name_the_field_in_messages() {
    assert_eq!(attribute("Published at"), "published at");
    assert_eq!(attribute("ID"), "ID");
    assert_eq!(attribute("É"), "é");
    assert_eq!(attribute(""), "");
}
