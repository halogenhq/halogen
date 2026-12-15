// An action's input isn't a model, so the related model is the one of the form's relationship on the column of the same
// name.

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::Resource;
use crate::form::{UploadTarget, attribute};
use crate::schema::{self, ActionItem, Component};

struct RelationshipSelect<'a> {
    name: &'a str,
    title: &'a str,
    label: &'a str,
}

pub(crate) fn unrelated_selects(schema: &schema::Resource) -> Vec<String> {
    let form = relationship_selects(&schema.form.components);
    actions(&schema.table.record_actions)
        .chain(actions(&schema.table.toolbar_actions))
        .flat_map(|action| {
            relationship_selects(action.schema.as_deref().unwrap_or_default())
                .into_iter()
                .filter(|select| {
                    !form
                        .iter()
                        .any(|field| field.name == select.name && field.title == select.title)
                })
                .map(|select| format!("the action `{}`'s `{}`", action.name, select.name))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// What a run checks the relationship selects of its action's modal against: the resource that runs
/// the action, and the related resources by column, as the panel finds them. It also names what the
/// modal's file fields uploaded for, whose tokens the run takes.
pub struct Relationships<'a, U> {
    resource: Option<&'a dyn Resource<U>>,
    related: &'a [(&'a str, &'a dyn Resource<U>)],
    uploads: Option<UploadTarget>,
}

impl<'a, U> std::fmt::Debug for Relationships<'a, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Relationships").finish_non_exhaustive()
    }
}

impl<'a, U: 'static> Relationships<'a, U> {
    /// The relationships of `resource`'s actions, whose related resources `related` lists by column.
    pub fn new(resource: &'a dyn Resource<U>, related: &'a [(&'a str, &'a dyn Resource<U>)]) -> Self {
        Self {
            resource: Some(resource),
            related,
            uploads: None,
        }
    }

    /// The relationships of the run of the resource's action named `action`, whose modal's file
    /// fields take the uploads made for that action, as `publish` or a footer's `publish.schedule-post`.
    pub fn for_action(mut self, action: &str) -> Self {
        self.uploads = self
            .resource
            .map(|resource| UploadTarget::ResourceAction(resource.identity().slug().to_owned(), action.to_owned()));
        self
    }

    pub(crate) fn for_page_action(page: &str, action: &str) -> Self {
        Self {
            uploads: Some(UploadTarget::PageAction(page.to_owned(), action.to_owned())),
            ..Self::none()
        }
    }

    pub(crate) fn upload_target(&self) -> Option<&UploadTarget> {
        self.uploads.as_ref()
    }

    pub(crate) fn none() -> Self {
        Self {
            resource: None,
            related: &[],
            uploads: None,
        }
    }

    // Reads the input after its fields' defaults and `dehydrate_state`, so that neither can choose another record.
    pub(crate) async fn check(
        &self,
        user: &U,
        modal: &[Component],
        values: &Map<String, Value>,
    ) -> laravel::Result<()> {
        let mut errors = InvalidInput::new();
        for select in relationship_selects(modal) {
            let (Some(resource), Some((_, related))) = (
                self.resource,
                self.related.iter().find(|(column, _)| *column == select.name),
            ) else {
                continue;
            };
            let values = match values.get(select.name) {
                None | Some(Value::Null) => continue,
                Some(Value::Array(values)) => values.as_slice(),
                Some(value) => std::slice::from_ref(value),
            };
            let options = resource
                .reads()
                .relationship_options_for(user, select.name, *related, values)
                .await?;
            if !options.iter().all(Option::is_some) {
                errors.add(
                    select.name,
                    format!("The selected {} is invalid.", attribute(select.label)),
                );
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

impl<U: 'static> Relationships<'_, U> {
    pub(crate) async fn labels(
        &self,
        user: &U,
        modal: &[Component],
        values: &Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        let mut labels = Map::new();
        for select in relationship_selects(modal) {
            let (Some(resource), Some((_, related)), Some(value)) = (
                self.resource,
                self.related.iter().find(|(column, _)| *column == select.name),
                values.get(select.name).filter(|value| !value.is_null()),
            ) else {
                continue;
            };
            let keys = match value {
                Value::Array(keys) => keys.as_slice(),
                value => std::slice::from_ref(value),
            };
            let options = resource
                .reads()
                .relationship_options_for(user, select.name, *related, keys)
                .await?
                .into_iter()
                .flatten();
            let label = if value.is_array() {
                Value::Array(options.map(serde_json::to_value).collect::<Result<_, _>>()?)
            } else {
                match options.map(|option| option.label).next() {
                    Some(label) => Value::String(label),
                    None => continue,
                }
            };
            labels.insert(select.name.to_owned(), label);
        }
        Ok(labels)
    }
}

fn actions(items: &[ActionItem]) -> impl Iterator<Item = &schema::Action> {
    fn with_footers<'a>(action: &'a schema::Action, all: &mut Vec<&'a schema::Action>) {
        all.push(action);
        for footer in &action.extra_footer_actions {
            with_footers(footer, all);
        }
    }
    let mut all = Vec::new();
    for action in items.iter().flat_map(ActionItem::actions) {
        with_footers(action, &mut all);
    }
    all.into_iter()
}

fn relationship_selects(components: &[Component]) -> Vec<RelationshipSelect<'_>> {
    let mut selects = Vec::new();
    for component in components {
        collect(&component.component, &component.props, &mut selects);
    }
    selects
}

fn collect<'a>(component: &'a str, props: &'a Map<String, Value>, selects: &mut Vec<RelationshipSelect<'a>>) {
    let title = props
        .get("relationship")
        .and_then(|relationship| relationship.get("titleAttribute"))
        .and_then(Value::as_str);
    if let (true, Some(Value::String(name)), Some(title)) = (component == "Select", props.get("name"), title) {
        let label = props.get("label").and_then(Value::as_str).unwrap_or(name);
        selects.push(RelationshipSelect { name, title, label });
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            collect(component, props, selects);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::{Form, Section, Select, TextInput};
    use crate::model_column::fixtures::Post;

    fn select(name: &str, title: &str) -> Component {
        Component {
            component: "Select".into(),
            props: serde_json::from_value(serde_json::json!({
                "name": name,
                "label": "Author",
                "relationship": { "titleAttribute": title },
            }))
            .unwrap(),
        }
    }

    fn resource(modal: Vec<Component>) -> schema::Resource {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Section::new("People").schema((Select::relationship(Post::ID, Post::TITLE),)),
        ));
        let mut schema = schema::Resource {
            form: form.to_schema(),
            ..schema::Resource::default()
        };
        schema.table.record_actions = vec![
            schema::ActionItem::from(schema::Action {
                name: "publish".into(),
                ..schema::Action::default()
            }),
            schema::ActionItem::Group(schema::ActionGroup {
                group: vec![
                    schema::Action {
                        name: "change-author".into(),
                        schema: Some(modal),
                        ..schema::Action::default()
                    }
                    .into(),
                ],
                ..schema::ActionGroup::default()
            }),
        ];
        schema
    }

    #[test]
    fn a_modal_select_chooses_among_the_forms_records_on_its_column() {
        assert!(unrelated_selects(&resource(vec![select("id", "title")])).is_empty());
        assert_eq!(
            unrelated_selects(&resource(vec![select("id", "slug"), select("user_id", "title")])),
            [
                "the action `change-author`'s `id`",
                "the action `change-author`'s `user_id`"
            ]
        );
    }
}
