//! The relationship selects of action modals. A modal's select, such as
//! `Select::relationship(ChangeAuthorInput::user_id, User::name)`, chooses among the records that
//! the resource's form offers on the column of the same name and title: it searches them through the
//! form's options, and the run checks its value as a save checks the form's, so that the related
//! resource's query scope and policy bound both alike. An action's input isn't a model, so the
//! related model is the one of the form's relationship on that column.

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::Resource;
use crate::form::{UploadTarget, attribute};
use crate::schema::{self, ActionItem, Component};

/// A relationship select of a form or a modal.
struct RelationshipSelect<'a> {
    name: &'a str,
    title: &'a str,
    label: &'a str,
}

/// The relationship selects of `schema`'s action modals that its form has no relationship select of
/// the same column and title for, such as "the action `change-author`'s `user_id`".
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

    /// The relationships of the run of the action named `action` in the header of the page whose slug
    /// is `page`, which has no resource.
    pub(crate) fn for_page_action(page: &str, action: &str) -> Self {
        Self {
            uploads: Some(UploadTarget::PageAction(page.to_owned(), action.to_owned())),
            ..Self::none()
        }
    }

    /// What the modal's file fields uploaded for, when the run takes uploads.
    pub(crate) fn upload_target(&self) -> Option<&UploadTarget> {
        self.uploads.as_ref()
    }

    /// No resource to check against, for the actions of a page, and of unit tests, whose modals have
    /// no relationship select.
    pub(crate) fn none() -> Self {
        Self {
            resource: None,
            related: &[],
            uploads: None,
        }
    }

    /// Checks that each relationship select of `modal` chooses, in `values`, a record that the
    /// form's select on its column may choose: one of the related resource's query scope for `user`.
    /// `values` is the input that the action receives, after its fields' defaults and
    /// `dehydrate_state`, so that neither can choose another record. Any other value is a `422`
    /// with the `exists` rule's message.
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
    /// The labels of the records that the relationship selects of `modal` choose in `values`, by
    /// field, as its relationship's options word them for `user`: a modal that opens filled shows
    /// them before any search. A select whose records the user may not choose has none.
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
            let label = match value.is_array() {
                true => Value::Array(options.map(serde_json::to_value).collect::<Result<_, _>>()?),
                false => match options.map(|option| option.label).next() {
                    Some(label) => Value::String(label),
                    None => continue,
                },
            };
            labels.insert(select.name.to_owned(), label);
        }
        Ok(labels)
    }
}

/// The actions of `items`, in groups or not, with the footer actions that their modals offer.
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

/// The relationship selects of `components`, inside layouts or not.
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
