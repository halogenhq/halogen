use std::marker::PhantomData;

use laravel::validation::{self, Message, Rule, RuleError, ValidationRule};
use serde_json::Value;

use crate::form::word;
use crate::form::{Field, FormValue, RuleKind, field};
use crate::icon_nodes;
use crate::model_column::{ModelColumn, Text};
use crate::schema::{self, Icon};

/// An icon input: it picks an icon by its drawing, among those of the panel's
/// [icon sets](crate::Panel::icon_set) and lucide's, and stores its name in a text column, such as
/// `newspaper` or `custom:phosphor-icons-house`, which an [`IconColumn`](crate::table::IconColumn)
/// and an [`IconEntry`](crate::entries::IconEntry) draw. It refuses a name that nothing draws. A
/// nullable column's input offers to clear it.
///
/// ```ignore
/// IconPicker::new(Category::icon).only([Icon::Newspaper, Icon::Mic])
/// ```
pub struct IconPicker<M> {
    spec: IconPickerSpec,
    model: PhantomData<fn() -> M>,
}

struct IconPickerSpec {
    field: Field,
}

impl<M> std::fmt::Debug for IconPicker<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("IconPicker")
            .field("only", &self.spec.field.icons())
            .finish_non_exhaustive()
    }
}

impl<M> IconPicker<M> {
    /// An icon picker that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.set_json_schema(<String as FormValue>::json_schema);
        if !<C::Value as Text>::NULLABLE {
            field.set_needs_choice();
        }
        let mut spec = IconPickerSpec { field };
        spec.offer(Vec::new());
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Offers `icons` alone, in this order, and refuses any other. One may be an icon that the
    /// panel's asset module registers.
    pub fn only(mut self, icons: impl IntoIterator<Item = Icon>) -> Self {
        self.spec.offer(icons.into_iter().collect());
        self
    }

    /// Sets the icon the create page starts with, which a create also writes when the input
    /// leaves the field out.
    pub fn default(mut self, icon: Icon) -> Self {
        self.spec.field.set_default(name(icon));
        self
    }

    /// Sets the icon the create page starts with for the user who opens it, which `default` gives.
    /// A create also writes it when the input leaves the field out, as with
    /// [`default`](Self::default).
    pub fn default_with<U>(mut self, default: impl Fn(&U) -> Icon + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
    {
        self.spec.field.set_default_with(default, |icon| Some(name(icon)));
        self
    }
}

fn name(icon: Icon) -> Value {
    serde_json::to_value(icon).unwrap_or_default()
}

impl IconPickerSpec {
    fn offer(&mut self, only: Vec<Icon>) {
        let offered = only.iter().copied().map(name).collect();
        let rule = Rule::custom(Offered(offered));
        self.field.rules_mut().replace(RuleKind::OneOf, rule);
        self.field.set_icons(only);
    }

    fn to_builtin(&self) -> schema::IconPicker {
        schema::IconPicker {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
        }
    }
}

field!(IconPicker, IconPickerSpec);

// The names that the picker offers, or none for every icon that something draws.
#[derive(Debug, Clone)]
struct Offered(Vec<Value>);

impl ValidationRule for Offered {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.filter(|value| !value.is_null()) else {
            return Ok(());
        };
        let is_offered = value.as_str().is_some_and(|name| match &*self.0 {
            [] => icon_nodes::is_drawn(name),
            only => only.iter().any(|icon| icon == name),
        });
        if is_offered {
            return Ok(());
        }
        Err(field.reject(Message::new(word("validation.in").await)))
    }

    // The framework skips any other rule on a text of spaces.
    fn implicit(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde_json::{Map, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn accepts(picker: IconPicker<Post>, value: Value) -> bool {
        let form = Form::<Post>::new().components((picker,));
        let input = Map::from_iter([("body".to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => true,
            Err(ValidationError::Invalid(invalid)) => {
                let errors: Vec<&String> = invalid.errors().values().flatten().collect();
                assert_eq!(errors, ["The selected body is invalid."]);
                false
            }
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn an_icon_picker_refuses_a_name_that_nothing_draws() {
        for drawn in [json!("newspaper"), Value::Null] {
            assert!(accepts(IconPicker::new(Post::BODY), drawn.clone()), "{drawn}");
        }
        for unknown in [json!("no-such-icon"), json!("custom:no-such-set-house"), json!(3)] {
            assert!(!accepts(IconPicker::new(Post::BODY), unknown.clone()), "{unknown}");
        }
    }

    #[test]
    fn an_icon_picker_of_some_icons_refuses_the_others() {
        let picker = || IconPicker::new(Post::BODY).only([Icon::Mic, Icon::custom("forge-anvil")]);
        assert!(accepts(picker(), json!("mic")));
        assert!(accepts(picker(), json!("custom:forge-anvil")));
        assert!(!accepts(picker(), json!("newspaper")));
        assert_eq!(picker().spec.field.rules().len(), 1);
    }

    #[test]
    fn an_icon_picker_gives_the_browser_its_default_and_nullability() {
        let picker = IconPicker::new(Post::BODY).default(Icon::Newspaper);
        assert_eq!(
            serde_json::to_value(picker.spec.to_schema()).unwrap(),
            json!({
                "component": "IconPicker",
                "name": "body",
                "label": "Body",
                "required": false,
                "default": "newspaper",
                "nullable": true,
            })
        );
    }

    #[test]
    fn an_icon_picker_of_some_icons_starts_with_one_of_them() {
        let form =
            |icon| Form::<Post>::new().components((IconPicker::new(Post::BODY).only([Icon::Mic]).default(icon),));
        assert!(form(Icon::Mic).spec.check(&[]).is_ok());
        assert!(form(Icon::Newspaper).spec.check(&[]).is_err());
    }
}
