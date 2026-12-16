use std::marker::PhantomData;

use super::content;
use crate::schema::{self, ColumnSpan, Responsive, Visibility};

/// The user's AI access among a page's components, as the profile places it: the personal access
/// tokens with which AI clients act as them, with New token and Revoke, and the AI clients that they
/// connected. The page sends their state, which a panel without
/// [`access_tokens`](crate::Panel::access_tokens) has none of, so there it shows nothing. It writes
/// nothing.
///
/// ```ignore
/// form.components((
///     Section::new("Account").schema((TextInput::new(Profile::name), TextInput::new(Profile::email))),
///     AiAccess::new(),
/// ))
/// ```
pub struct AiAccess<M> {
    spec: AiAccessSpec,
    model: PhantomData<fn() -> M>,
}

struct AiAccessSpec {
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    visibility: Visibility,
}

impl<M> std::fmt::Debug for AiAccess<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("AiAccess").finish_non_exhaustive()
    }
}

impl<M> AiAccess<M> {
    /// The user's AI access, where the component stands among the page's.
    pub fn new() -> Self {
        Self {
            spec: AiAccessSpec {
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                visibility: Visibility::default(),
            },
            model: PhantomData,
        }
    }
}

impl AiAccessSpec {
    fn to_builtin(&self) -> schema::AiAccess {
        schema::AiAccess {
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.visibility.clone(),
        }
    }
}

impl<M> Default for AiAccess<M> {
    fn default() -> Self {
        Self::new()
    }
}

content!(AiAccess, AiAccessSpec, "section");

pub(crate) fn places_ai_access(form: &schema::Form) -> bool {
    fn holds(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(object) => {
                object.get("component").and_then(|name| name.as_str()) == Some("AiAccess") || object.values().any(holds)
            }
            serde_json::Value::Array(items) => items.iter().any(holds),
            _ => false,
        }
    }
    form.components
        .iter()
        .any(|component| component.component == "AiAccess" || component.props.values().any(holds))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation, Section};
    use crate::model_column::fixtures::Post;

    #[test]
    fn the_ai_access_writes_nothing_and_shows_where_the_form_places_it() {
        let access = AiAccess::<Post>::new().hidden_on(Operation::Create);
        assert!(access.spec.fields().is_empty());
        assert_eq!(
            serde_json::to_value(access.spec.to_schema()).unwrap(),
            json!({ "component": "AiAccess", "hiddenOn": ["create"] })
        );
        let nested = Form::<Post>::new().components((Section::new("AI").schema((AiAccess::new(),)),));
        assert!(places_ai_access(&nested.to_schema()));
        assert!(!places_ai_access(&Form::<Post>::new().to_schema()));
    }
}
