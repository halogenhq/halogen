//! The create and edit form of a resource, built from fields bound to typed model columns.

mod expr;
mod field;
mod fields;
mod input;
mod layouts;
mod rules;

pub use expr::{Condition, FieldRef, field};
pub use field::Field;
pub(crate) use field::field;
pub use fields::checkbox::Checkbox;
pub use fields::date_picker::{CalendarDate, DatePicker};
pub use fields::date_time_picker::DateTimePicker;
pub use fields::hidden::Hidden;
pub use fields::radio::Radio;
pub use fields::relation::{OPTIONS_LIMIT, option_of};
pub use fields::select::Select;
pub use fields::text_input::{Masked, TextInput, TextInputDefault, Unmasked};
pub use fields::textarea::Textarea;
pub use fields::toggle::Toggle;
pub use input::{FormInput, FormValue, List};
pub use layouts::grid::Grid;
pub use layouts::section::Section;
pub use rules::SchemaError;

use serde_json::{Map, Value};

use crate::entries::Entry;
use crate::schema;
pub use crate::schema::{Breakpoints, ColumnSpan, Operation};

/// A component of a `Form<M>`: a field, an entry, or a layout that holds them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a component of a `Form<{M}>`",
    label = "this component isn't bound to a column of `{M}`",
    note = "a form's fields take its own model's columns, as in `TextInput::new(Post::title)` in a `Form<Post>`"
)]
pub trait FormComponent<M>: Send + Sync + 'static {
    fn to_schema(&self) -> schema::Component;

    /// The fields the component writes: the field itself, or a layout's fields.
    fn fields(&self) -> Vec<&Field>;

    /// The entries the component shows: the entry itself, or a layout's entries.
    fn entries(&self) -> Vec<&dyn Entry<M>> {
        Vec::new()
    }
}

impl<M: 'static> FormComponent<M> for Box<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        (**self).to_schema()
    }

    fn fields(&self) -> Vec<&Field> {
        (**self).fields()
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        (**self).entries()
    }
}

/// The create and edit form of the model `M`.
///
/// ```ignore
/// Form::new().components((
///     TextInput::new(User::name).required(),
///     TextInput::new(User::password).password().required().hidden_on(Operation::Edit),
/// ))
/// ```
pub struct Form<M> {
    columns: Breakpoints<u8>,
    components: Vec<Box<dyn FormComponent<M>>>,
}

impl<M: 'static> Form<M> {
    pub fn new() -> Self {
        Self {
            columns: 2.into(),
            components: Vec::new(),
        }
    }

    /// Adds components after the ones the form already has. Pass a tuple to mix component types, or
    /// an array or `Vec` of one type.
    pub fn components<K>(mut self, components: impl IntoComponents<dyn FormComponent<M>, K>) -> Self {
        self.components.extend(components.into_components());
        self
    }

    /// Sets the columns that the form lays its components out in: two from the `sm` breakpoint up
    /// unless set, and one below the first breakpoint that sets them. Each component spans all of
    /// them unless it sets its `column_span`.
    ///
    /// ```ignore
    /// form.columns(Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() })
    /// ```
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.columns = layouts::at_least_one(columns.into());
        self
    }

    /// Every field of the form, in order, including those inside layouts.
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.components.iter().flat_map(|component| component.fields())
    }

    /// The values that the entries shown on `operation`'s page show of `record`, by name, which the
    /// page receives in the record. `attributes` is the record as its model serializes it.
    pub fn entry_states(
        &self,
        operation: Operation,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> Map<String, Value> {
        self.components
            .iter()
            .flat_map(|component| component.entries())
            .filter(|entry| !entry.is_hidden_on(operation))
            .map(|entry| (entry.name().to_owned(), entry.state(record, attributes)))
            .collect()
    }

    /// The columns that `operation` may write: the fields that aren't hidden on its page.
    pub fn writable(&self, operation: Operation) -> Vec<&'static str> {
        self.fields()
            .filter(|field| !field.is_hidden_on(operation))
            .map(Field::name)
            .collect()
    }

    /// The input that `operation` writes, as [`resolve`](Self::resolve) keeps it.
    #[cfg(test)]
    pub(crate) fn dehydrate(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
    ) -> laravel::Result<Map<String, Value>> {
        Ok(self.resolve(operation, input, record)?.1)
    }

    pub fn to_schema(&self) -> schema::Form {
        schema::Form {
            columns: self.columns,
            components: self.components.iter().map(|component| component.to_schema()).collect(),
        }
    }
}

impl<M: 'static> Default for Form<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// Components that [`Form::components`] and a layout's `schema` accept as boxed `C`s, such as
/// `dyn FormComponent<M>`: a tuple of components, or an array, `Vec` or iterator of one component
/// type. `K` tells the two apart; Rust infers it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of form components for this model",
    label = "expected a tuple, array or `Vec` of fields bound to this form's model",
    note = "write the components as a tuple to mix types: `(TextInput::new(Post::title), Toggle::new(Post::published))`"
)]
pub trait IntoComponents<C: ?Sized, K> {
    fn into_components(self) -> Vec<Box<C>>;
}

/// Markers that tell the two shapes of a component list apart.
pub(crate) mod list {
    #[derive(Debug)]
    pub enum Iter {}
    #[derive(Debug)]
    pub enum Tuple {}
}

impl<M: 'static, I: IntoIterator<Item = C>, C: FormComponent<M>> IntoComponents<dyn FormComponent<M>, (list::Iter, C)>
    for I
{
    fn into_components(self) -> Vec<Box<dyn FormComponent<M>>> {
        self.into_iter()
            .map(|component| Box::new(component) as Box<dyn FormComponent<M>>)
            .collect()
    }
}

macro_rules! tuple_components {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: FormComponent<M>),+> IntoComponents<dyn FormComponent<M>, (list::Tuple, $($c),+)>
            for ($($c,)+)
        {
            fn into_components(self) -> Vec<Box<dyn FormComponent<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }
    };
}

/// Calls `$m!` for every tuple arity from 1 to 16.
macro_rules! tuples {
    ($m:ident) => {
        $m!(A);
        $m!(A, B);
        $m!(A, B, C);
        $m!(A, B, C, D);
        $m!(A, B, C, D, E);
        $m!(A, B, C, D, E, F);
        $m!(A, B, C, D, E, F, G);
        $m!(A, B, C, D, E, F, G, H);
        $m!(A, B, C, D, E, F, G, H, I);
        $m!(A, B, C, D, E, F, G, H, I, J);
        $m!(A, B, C, D, E, F, G, H, I, J, K);
        $m!(A, B, C, D, E, F, G, H, I, J, K, L);
        $m!(A, B, C, D, E, F, G, H, I, J, K, L, N);
        $m!(A, B, C, D, E, F, G, H, I, J, K, L, N, O);
        $m!(A, B, C, D, E, F, G, H, I, J, K, L, N, O, P);
        $m!(A, B, C, D, E, F, G, H, I, J, K, L, N, O, P, Q);
    };
}

pub(crate) use tuples;

tuples!(tuple_components);

#[cfg(test)]
mod tests {
    use laravel::validation::Rule;
    use serde_json::{Value, json};

    use super::*;
    use crate::model_column::fixtures::Post;

    fn form() -> Form<Post> {
        Form::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .placeholder("Hello")
                .helper_text("Shown in lists")
                .rule(Rule::max_length(255)),
            Textarea::new(Post::BODY).label("Content").column_span_full(),
            TextInput::new(Post::SECRET).password().hidden_on(Operation::Edit),
            Toggle::new(Post::PUBLISHED).column_span(1),
            DateTimePicker::new(Post::PUBLISHED_AT),
            Select::relationship(Post::ID, Post::TITLE),
        ))
    }

    #[test]
    fn fields_serialize_to_open_components() {
        let schema = serde_json::to_value(form().to_schema()).unwrap();
        assert_eq!(
            schema["components"][0],
            json!({
                "component": "TextInput",
                "name": "title",
                "label": "Title",
                "required": true,
                "placeholder": "Hello",
                "helperText": "Shown in lists",
            })
        );
        assert_eq!(schema["components"][1]["label"], json!("Content"));
        assert_eq!(schema["components"][1]["columnSpan"], json!({ "default": "full" }));
        assert_eq!(schema["components"][1]["nullable"], json!(true));
        assert_eq!(schema["components"][2]["type"], json!("password"));
        assert_eq!(schema["components"][2]["hiddenOn"], json!(["edit"]));
        assert_eq!(schema["components"][3]["component"], json!("Toggle"));
        assert_eq!(schema["components"][3]["columnSpan"], json!({ "sm": 1 }));
        assert_eq!(schema["components"][4]["label"], json!("Published at"));
        assert_eq!(
            schema["components"][5]["relationship"],
            json!({ "titleAttribute": "title" })
        );
    }

    #[test]
    fn hidden_fields_are_not_writable() {
        let form = form();
        let all = ["title", "body", "secret", "published", "published_at", "id"];
        assert_eq!(form.writable(Operation::Create), all);
        assert!(!form.writable(Operation::Edit).contains(&"secret"));
        assert_eq!(form.fields().count(), all.len());
    }

    #[test]
    fn dehydrating_keeps_what_the_operation_writes() {
        let input = |secret: Value| {
            let json = json!({ "title": "", "body": null, "secret": secret, "published": false, "author": "x" });
            match json {
                Value::Object(map) => map,
                _ => unreachable!(),
            }
        };
        let form = form();
        assert_eq!(
            Value::Object(
                form.dehydrate(Operation::Create, input(json!("hunter22")), None)
                    .unwrap()
            ),
            json!({ "title": "", "body": null, "secret": "hunter22", "published": false })
        );
        for blank in [json!(""), json!("  "), Value::Null] {
            assert!(
                !form
                    .dehydrate(Operation::Create, input(blank), None)
                    .unwrap()
                    .contains_key("secret")
            );
        }
        assert!(
            !form
                .dehydrate(Operation::Edit, input(json!("hunter22")), None)
                .unwrap()
                .contains_key("secret")
        );
    }

    #[test]
    fn required_comes_first_in_the_rules() {
        let form = form();
        let title = form.fields().next().unwrap();
        assert!(title.is_required());
        let rules = title.rules();
        assert_eq!(rules.len(), 2);
        assert_eq!(format!("{:?}", rules[0]), format!("{:?}", Rule::required()));
        assert!(form.fields().nth(1).unwrap().rules().is_empty());
    }

    #[test]
    fn components_can_be_listed_as_an_array_or_a_vec() {
        let form = Form::<Post>::new()
            .components([Toggle::new(Post::PUBLISHED)])
            .components(vec![
                Box::new(TextInput::new(Post::TITLE)) as Box<dyn FormComponent<Post>>
            ]);
        assert_eq!(form.writable(Operation::Edit), ["published", "title"]);
    }

    #[test]
    fn a_form_has_two_columns_from_sm_unless_set() {
        let columns = |form: Form<Post>| serde_json::to_value(form.to_schema()).unwrap()["columns"].clone();
        assert_eq!(columns(Form::new()), json!({ "sm": 2 }));
        let responsive = Form::new().columns(Breakpoints {
            default: Some(0),
            lg: Some(3),
            ..Breakpoints::default()
        });
        assert_eq!(columns(responsive), json!({ "default": 1, "lg": 3 }));
    }
}
