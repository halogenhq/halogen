use super::{children_entries, children_fields, children_schema};
use crate::entries::Entry;
use crate::form::{Field, FormComponent, IntoComponents};
use crate::schema::{self, ColumnSpan};

/// A titled group of components, laid out like the form's, that the user can collapse when it is
/// `collapsible`.
///
/// ```ignore
/// Section::new("Publishing")
///     .description("When readers see the post.")
///     .collapsible()
///     .schema((Toggle::new(Post::published), DateTimePicker::new(Post::published_at)))
/// ```
pub struct Section<M> {
    heading: String,
    description: Option<String>,
    collapsible: bool,
    collapsed: bool,
    column_span: Option<ColumnSpan>,
    components: Vec<Box<dyn FormComponent<M>>>,
}

impl<M: 'static> Section<M> {
    pub fn new(heading: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            description: None,
            collapsible: false,
            collapsed: false,
            column_span: None,
            components: Vec::new(),
        }
    }

    /// Adds components after the ones the section already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema<K>(mut self, components: impl IntoComponents<M, K>) -> Self {
        self.components.extend(components.into_components());
        self
    }

    /// Shows `description` below the heading.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Lets the user collapse the section. It starts expanded.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Makes the section collapsible and starts it collapsed. It expands when one of its fields
    /// has an error.
    pub fn collapsed(mut self) -> Self {
        self.collapsible = true;
        self.collapsed = true;
        self
    }

    /// Sets how many of its parent's grid columns the section spans.
    pub fn column_span(mut self, span: u8) -> Self {
        self.column_span = Some(ColumnSpan::Columns(span));
        self
    }

    /// Spans every column of its parent's grid.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Some(ColumnSpan::Full);
        self
    }
}

impl<M: 'static> FormComponent<M> for Section<M> {
    fn to_schema(&self) -> schema::Component {
        schema::Section {
            heading: self.heading.clone(),
            description: self.description.clone(),
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            column_span: self.column_span,
            children: children_schema(&self.components),
        }
        .into()
    }

    fn fields(&self) -> Vec<&Field> {
        children_fields(&self.components)
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        children_entries(&self.components)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, Operation, TextInput, Toggle};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_section_holds_fields_that_the_form_writes() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Section::new("Publishing")
                .description("When readers see the post.")
                .collapsed()
                .schema((
                    Toggle::new(Post::PUBLISHED),
                    TextInput::new(Post::SECRET).hidden_on(Operation::Edit),
                )),
        ));
        assert_eq!(form.writable(Operation::Create), ["title", "published", "secret"]);
        assert_eq!(form.writable(Operation::Edit), ["title", "published"]);

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let section = &schema["components"][1];
        assert_eq!(section["component"], json!("Section"));
        assert_eq!(section["heading"], json!("Publishing"));
        assert_eq!(section["description"], json!("When readers see the post."));
        assert_eq!(
            (&section["collapsible"], &section["collapsed"]),
            (&json!(true), &json!(true))
        );
        assert_eq!(section["children"][0]["name"], json!("published"));
        assert_eq!(section["children"][1]["hiddenOn"], json!(["edit"]));
    }

    #[test]
    fn a_plain_section_leaves_its_options_out() {
        let section = Section::<Post>::new("Details").column_span(1);
        assert_eq!(
            serde_json::to_value(section.to_schema()).unwrap(),
            json!({ "component": "Section", "heading": "Details", "columnSpan": 1, "children": [] })
        );
        assert!(section.fields().is_empty());
    }
}
