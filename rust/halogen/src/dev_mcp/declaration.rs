use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::db::col;
use laravel::model::Model;
use schemars::Schema;
use serde::Serialize;
use serde_json::Value;

use crate::entries::InfolistSpec;
use crate::form::field::FieldAbility;
use crate::form::{FieldAccess, FormSpec, Operation};
use crate::model_column::{HasKey, table_rows};
use crate::records::ExposedActions;
use crate::records::schema::without_required;
use crate::resource::{BoxFuture, parse_key};
use crate::table::TableSpec;
use crate::{PolicyAbility, schema};

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Decides {
    Visible,
    Editable,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ComponentAbility {
    component: &'static str,
    name: String,
    decides: Decides,
    method: String,
}

impl ComponentAbility {
    pub(crate) fn field(name: &str, decides: Decides, ability: &FieldAbility) -> Self {
        Self {
            decides,
            ..Self::visible("field", name, ability.method())
        }
    }

    pub(crate) fn column(name: &str, method: &'static str) -> Self {
        Self::visible("column", name, method)
    }

    pub(crate) fn entry(name: &str, method: &'static str) -> Self {
        Self::visible("entry", name, method)
    }

    fn visible(component: &'static str, name: &str, method: &'static str) -> Self {
        Self {
            component,
            name: name.to_owned(),
            decides: Decides::Visible,
            method: method_name(method),
        }
    }

    pub(crate) fn within(self, item: &str) -> Self {
        Self {
            name: format!("{item}.{}", self.name),
            ..self
        }
    }
}

// `forge::policies::PostPolicy::view_fee`, as `type_name` gives it, is `PostPolicy::view_fee`.
fn method_name(type_name: &str) -> String {
    let path = match type_name.find('<') {
        Some(0) | None => type_name,
        Some(generics) => type_name[..generics].trim_end_matches(':'),
    };
    let start = path.rmatch_indices("::").nth(1).map_or(0, |(index, _)| index + 2);
    path[start..].to_owned()
}

/// What a resource's code declares, before any user's policies narrow it, for `halogen:mcp`.
#[derive(Debug, Clone)]
pub struct ResourceDeclaration {
    pub(crate) table: schema::Table,
    pub(crate) abilities: Vec<ComponentAbility>,
    pub(crate) json_schemas: JsonSchemas,
}

/// The JSON Schemas of what a resource takes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonSchemas {
    create: Value,
    update: Value,
    filters: Value,
    actions: BTreeMap<String, Value>,
    bulk_actions: BTreeMap<String, Value>,
}

/// The [`ResourceDeclaration`] of a resource, which the code that `#[halogen::resource]` generates calls with
/// its form, table, infolist and action lists.
pub fn resource_declaration<U: Send + Sync + 'static>(
    form: &FormSpec,
    table: &TableSpec,
    infolist: Option<&InfolistSpec>,
    actions: ExposedActions<'_, U>,
    title: Option<&str>,
) -> ResourceDeclaration {
    let table = table.declared();
    let mut abilities = form.abilities();
    abilities.extend(table.abilities::<U>());
    abilities.extend(infolist.into_iter().flat_map(InfolistSpec::abilities));
    let everyone = FieldAccess::default();
    let records = actions.records.iter().flat_map(|list| list.declared_inputs());
    ResourceDeclaration {
        table: crate::macro_support::resource_table(&table, title),
        abilities,
        json_schemas: JsonSchemas {
            create: form.json_schema(Operation::Create, &everyone).to_value(),
            update: without_required(form.json_schema(Operation::Edit, &everyone).to_value()),
            filters: table.filters_json_schema().to_value(),
            actions: taking_input(records.chain(actions.toolbar.record_less_inputs())),
            bulk_actions: taking_input(actions.toolbar.declared_inputs()),
        },
    }
}

fn taking_input<'a>(inputs: impl Iterator<Item = (&'a str, Schema)>) -> BTreeMap<String, Value> {
    inputs
        .map(|(name, input)| (name.to_owned(), input.to_value()))
        .filter(|(_, input)| {
            let fields = input.get("properties").and_then(Value::as_object);
            fields.is_none_or(|fields| !fields.is_empty())
        })
        .collect()
}

/// Each of `abilities` with the policy method that decides it: `update` decides `view` for a policy without one.
pub fn policy_methods(abilities: &[PolicyAbility]) -> Vec<(&'static str, String)> {
    let mut methods = Vec::with_capacity(abilities.len() + 1);
    let declares_view = abilities.iter().any(|ability| ability.name() == "view");
    for ability in abilities {
        let method = format!("{}::{}", ability.policy(), ability.name());
        if ability.name() == "update" && !declares_view {
            methods.push(("view", method.clone()));
        }
        methods.push((ability.name(), method));
    }
    methods
}

/// The panel's users, found by their key when their type is a model, which the generated code tells by the trait that
/// its call resolves to: [`ModelUsers`] for a model, and [`OtherUsers`] for any other type.
#[derive(Debug)]
pub struct Users<U>(PhantomData<fn() -> U>);

impl<U> Users<U> {
    /// The users of the type `U`.
    #[expect(clippy::new_without_default, reason = "the generated code alone names it")]
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

/// Finds a user of a model's type.
pub trait ModelUsers {
    /// The users' type.
    type User;

    /// The user whose key is `key`, such as `1`.
    fn find<'a>(&self, key: &'a str) -> BoxFuture<'a, Option<Self::User>>;
}

impl<U: Model> ModelUsers for Users<U> {
    type User = U;

    fn find<'a>(&self, key: &'a str) -> BoxFuture<'a, Option<U>> {
        Box::pin(async move {
            let Ok(key) = parse_key::<U::Key>(key) else {
                return Ok(None);
            };
            table_rows::<U>().filter(col(U::KEY_COLUMN).eq(key)).first().await
        })
    }
}

/// Finds no user, for a type that isn't a model.
pub trait OtherUsers {
    /// The users' type.
    type User;

    /// None.
    fn find<'a>(&self, key: &'a str) -> BoxFuture<'a, Option<Self::User>>;
}

impl<U: Send + 'static> OtherUsers for &Users<U> {
    type User = U;

    fn find<'a>(&self, _key: &'a str) -> BoxFuture<'a, Option<U>> {
        Box::pin(async { Ok(None) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_method_is_named_by_its_policy() {
        assert_eq!(
            method_name("forge::policies::post_policy::PostPolicy::view_fee"),
            "PostPolicy::view_fee"
        );
        assert_eq!(
            method_name("plugin::Redirects::edit::<forge::models::User>"),
            "Redirects::edit"
        );
        assert_eq!(method_name("may_edit"), "may_edit");
    }

    #[test]
    fn a_policy_without_view_decides_it_by_update() {
        let abilities = [
            PolicyAbility::new("PostPolicy", "view_any"),
            PolicyAbility::of_record("PostPolicy", "update"),
        ];
        assert_eq!(
            policy_methods(&abilities),
            [
                ("view_any", "PostPolicy::view_any".to_owned()),
                ("view", "PostPolicy::update".to_owned()),
                ("update", "PostPolicy::update".to_owned()),
            ]
        );
    }
}
