use std::marker::PhantomData;

use laravel::db::Builder;
use laravel::model::{Model, Morph};
use laravel::validation::Rule;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::relation::OPTIONS_LIMIT;
use super::select::{Select, SelectSpec};
use crate::form::field::FieldAbility;
use crate::form::{
    Expression, Field, FieldAccess, FormComponent, FormComponentSpec, FormValue, Lock, Operation, RuleKind, Text,
    hide_within, tuples,
};
use crate::i18n::Label;
use crate::model_column::{KeyOf, Marker, ModelColumn, MorphColumn, Searchable};
use crate::resource::RecordOptions;
use crate::schema::{self, ColumnSpan, Columns, Responsive, Visibility};
use crate::table::option_text;

/// The record of a `#[morph_to]` relation, which is one of several models: the user picks its type,
/// then searches that type's records. `kind` is the relation's type column, `key` its key column, and
/// `types` a [`MorphToSelectType`] for each model that the form offers, in order.
///
/// ```ignore
/// MorphToSelect::new(Issue::lead_type, Issue::lead_id, (
///     MorphToSelectType::new(Post::title),
///     MorphToSelectType::new(Meetup::title).label("Event"),
/// ))
/// ```
///
/// Each type's options come from its model's resource in the panel, within that resource's `query`
/// scope, for a user whom it allows to `view_any`, as those of a [`Select::relationship`] do, and the
/// panel fails to boot without one. A write may only choose one of those options, or keep the type and
/// the record that the record holds. The two columns are written together: a relation that may be empty
/// takes both or neither.
pub struct MorphToSelect<M, T, K> {
    spec: MorphToSelectSpec,
    model: Marker<(M, T, K)>,
}

struct MorphToSelectSpec {
    helper_text: Option<Text>,
    hint: Option<Text>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    visibility: Visibility,
    kind: SelectSpec,
    record: SelectSpec,
}

impl<M, T, K> std::fmt::Debug for MorphToSelect<M, T, K> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MorphToSelect")
            .field("kind", &self.spec.kind.field.name())
            .field("record", &self.spec.record.field.name())
            .finish_non_exhaustive()
    }
}

impl<M, T, K> MorphToSelect<M, T, K>
where
    T: MorphColumn + FormValue + Serialize + DeserializeOwned,
    K: FormValue + KeyOf<<T::Morph as Morph>::Key> + Serialize + DeserializeOwned,
{
    /// A select of the record that a `#[morph_to]` relation holds, labelled from the relation, as in
    /// "Lead" for `lead_type`, unless [`label`](Self::label) sets another.
    ///
    /// # Panics
    ///
    /// When two of `types` are of one model, so that the panel fails to boot.
    #[track_caller]
    pub fn new<CT, CK>(kind: CT, key: CK, types: impl IntoMorphToSelectTypes<T::Morph>) -> Self
    where
        CT: ModelColumn<M, Value = T>,
        CK: ModelColumn<M, Value = K>,
    {
        let types = types.into_types();
        let choices: Vec<_> = types
            .iter()
            .map(|of| (of.morph, of.label.clone().unwrap_or_else(|| Label::attribute(of.morph))))
            .collect();
        let kind = Select::<M, T>::new(kind).options(choices);
        let options = MorphOptions {
            kind: kind.spec.field.name(),
            types: types.into_iter().map(|of| (of.morph, of.options)).collect(),
        };
        let (mut kind, mut record) = (kind.spec, Select::<M, K>::new(key).of_morph(options).spec);
        let name = kind.field.name();
        record
            .field
            .set_label(Label::attribute(name.strip_suffix("_type").unwrap_or(name)));
        record.field.set_column_span(2.into());
        if T::NULLABLE && K::NULLABLE {
            let names = [kind.field.name(), record.field.name()];
            for (field, other) in [(&mut kind.field, names[1]), (&mut record.field, names[0])] {
                field.rules_mut().add_keyed(
                    RuleKind::Required,
                    "validation.required_with",
                    Rule::required_with([other]),
                );
            }
        }
        let select = Self {
            spec: MorphToSelectSpec {
                helper_text: None,
                hint: None,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                visibility: Visibility::default(),
                kind,
                record,
            },
            model: PhantomData,
        };
        if T::NULLABLE && K::NULLABLE {
            select
        } else {
            select.required()
        }
    }
}

impl<M, T, K> MorphToSelect<M, T, K> {
    /// Sets the label of the relation, which names its two selects together and the search of its
    /// records.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.record.field.set_label(label.into());
        self
    }

    /// Text shown in the empty search of the records.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.spec.record.field.set_placeholder(placeholder.into());
        self
    }

    /// Shows a text below the two selects, or [`Text::markdown`], which the server renders and
    /// sanitizes.
    pub fn helper_text(mut self, text: impl Into<Text>) -> Self {
        self.spec.helper_text = Some(text.into());
        self
    }

    /// Shows a short note beside the label, or [`Text::markdown`].
    pub fn hint(mut self, hint: impl Into<Text>) -> Self {
        self.spec.hint = Some(hint.into());
        self
    }

    /// Requires a record on both pages.
    pub fn required(self) -> Self {
        self.required_on(Operation::Create).required_on(Operation::Edit)
    }

    /// Requires a record on `operation`'s page only.
    pub fn required_on(self, operation: Operation) -> Self {
        self.each(|field| field.rules_mut().require_on(operation))
    }

    /// Requires a record while `expression` holds, both in the browser and on the server.
    pub fn required_when(self, expression: Expression<M>) -> Self {
        let expression: schema::Expr = expression.into();
        self.each(|field| field.set_required_when(expression.clone()))
    }

    /// Shows the record on every page without letting the user change it: the server neither validates
    /// nor writes it.
    pub fn read_only(self) -> Self {
        self.each(Field::set_read_only)
    }

    /// Shows the selects disabled on `operation`'s page, where they submit nothing and the server
    /// neither validates nor writes them.
    pub fn disabled_on(self, operation: Operation) -> Self {
        self.each(|field| field.disable_on(operation))
    }

    /// Disables the selects while `expression` holds, so that they submit nothing.
    pub fn disabled_when(self, expression: Expression<M>) -> Self {
        let expression: schema::Expr = expression.into();
        self.each(|field| field.set_disabled_when(expression.clone()))
    }

    /// Shows the relation only to the users that `ability` allows, a `#[policy]` method without a
    /// record such as `IssuePolicy::plan`. For any other user, the pages leave it and its record out,
    /// and the server neither validates nor writes it.
    pub fn visible_for<U, Mk>(self, ability: impl crate::IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        let ability = FieldAbility::new(ability);
        self.each(|field| field.set_visible_to(ability.clone()))
    }

    /// Lets only the users that `ability` allows change the relation, as
    /// [`visible_for`](Self::visible_for) lets them see it. Any other user sees its record read-only.
    pub fn editable_for<U, Mk>(self, ability: impl crate::IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        let ability = FieldAbility::new(ability);
        self.each(|field| field.set_editable_by(ability.clone()))
    }

    /// Hides the relation on the create, edit or View page.
    pub fn hidden_on(self, operation: Operation) -> Self {
        self.hide(Visibility {
            hidden_on: vec![operation],
            ..Visibility::default()
        })
    }

    /// Shows the relation only while `expression` holds over the form's live values. While it's hidden,
    /// it submits neither column.
    pub fn visible_when(self, expression: Expression<M>) -> Self {
        self.hide(Visibility {
            visible_when: Some(expression.into()),
            ..Visibility::default()
        })
    }

    /// Hides the relation while `expression` holds, as [`visible_when`](Self::visible_when) shows it.
    pub fn hidden_when(self, expression: Expression<M>) -> Self {
        self.hide(Visibility {
            hidden_when: Some(expression.into()),
            ..Visibility::default()
        })
    }

    /// Sets how many of its grid's columns the relation spans: a number at every container size, or
    /// [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.column_span = span.into();
        self
    }

    /// Spans every column of its grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.spec.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Starts the relation at a column of its grid.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.column_order = order.into();
        self
    }

    fn each(mut self, set: impl Fn(&mut Field)) -> Self {
        set(&mut self.spec.kind.field);
        set(&mut self.spec.record.field);
        self
    }

    fn hide(mut self, layout: Visibility) -> Self {
        self.spec.hide_with(&layout);
        self
    }
}

impl MorphToSelectSpec {
    fn to_builtin(&self, kind: schema::Component, record: schema::Component) -> schema::FusedGroup {
        schema::FusedGroup {
            label: self.record.field.label(),
            helper_text: self.helper_text.as_ref().and_then(Text::plain_text),
            helper_text_html: self.helper_text.as_ref().and_then(Text::html),
            hint: self.hint.as_ref().and_then(Text::plain_text),
            hint_html: self.hint.as_ref().and_then(Text::html),
            // The record takes two thirds of the row.
            columns: Columns::from(3).into_responsive(),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.visibility.clone(),
            children: vec![kind, record],
        }
    }
}

impl<M: 'static, T: 'static, K: 'static> FormComponent<M> for MorphToSelect<M, T, K> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        Box::new(self.spec)
    }
}

impl FormComponentSpec for MorphToSelectSpec {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin(self.kind.to_schema(), self.record.to_schema()).into()
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        let kind = self.kind.to_schema_for(access)?;
        let mut record = self.record.to_schema_for(access)?;
        access.show_type_modals(&self.record.field, &mut record.props);
        Some(self.to_builtin(kind, record).into())
    }

    fn fields(&self) -> Vec<&Field> {
        vec![&self.kind.field, &self.record.field]
    }

    fn hide_with(&mut self, layout: &Visibility) {
        let visibility = &mut self.visibility;
        hide_within(
            &mut visibility.hidden_on,
            &mut visibility.visible_when,
            &mut visibility.hidden_when,
            layout,
        );
        self.kind.field.hide_with(layout);
        self.record.field.hide_with(layout);
    }

    fn lock_with(&mut self, layout: &Lock) {
        self.kind.field.lock_with(layout);
        self.record.field.lock_with(layout);
    }
}

/// A model that a [`MorphToSelect`] offers the records of, which the user picks by its label before
/// they search its records.
pub struct MorphToSelectType<R = ()> {
    morph: &'static str,
    label: Option<Label>,
    options: RecordOptions,
    model: Marker<R>,
}

impl<R> std::fmt::Debug for MorphToSelectType<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MorphToSelectType")
            .field("morph", &self.morph)
            .field("label", &self.label)
            .field("options", &self.options)
            .finish()
    }
}

impl<R: Model> MorphToSelectType<R> {
    /// The records of the model `R`, each labelled by `title`, its text column that the search looks
    /// in, as `MorphToSelectType::new(Post::title)`. The type is labelled from the model's morph name,
    /// as in "Blog post" for `blog_post`, unless [`label`](Self::label) sets another.
    pub fn new<C>(title: C) -> Self
    where
        C: ModelColumn<R>,
        C::Value: Searchable,
    {
        Self {
            morph: R::META.morph,
            label: None,
            options: RecordOptions::new(title.name(), OPTIONS_LIMIT).of_model::<R>(),
            model: PhantomData,
        }
    }

    /// Sets the label that the user picks the type by.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Narrows the records that the type offers, and that a write may choose, as [`Select::scope`] does.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(Builder<R>) -> Builder<R> + Send + Sync + 'static,
    {
        self.options.set_scope(scope);
        self
    }

    /// Narrows the records for the panel's user, as [`Select::query_with`] does.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, modify: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(Builder<R>, &U) -> Builder<R> + Send + Sync + 'static,
    {
        self.options.set_modify_query(modify);
        self
    }

    /// Searches the model's `columns` as the user types, in place of the title column. Call it again to
    /// add columns of another type.
    pub fn searchable_columns<C>(mut self, columns: impl IntoIterator<Item = C>) -> Self
    where
        C: ModelColumn<R>,
        C::Value: Searchable,
    {
        self.options
            .set_search_columns(columns.into_iter().map(|column| column.name()));
        self
    }

    /// Labels each option with `label` of its record, in place of its title.
    pub fn option_label_with<L: Into<String>>(mut self, label: impl Fn(&R) -> L + Send + Sync + 'static) -> Self {
        self.options.set_option_label(move |record: &R| label(record).into());
        self
    }

    /// Describes each option with `describe` of its record, in a line under its label.
    pub fn option_description_with(mut self, describe: impl Fn(&R) -> Option<String> + Send + Sync + 'static) -> Self {
        self.options.set_option_description(describe);
        self
    }

    /// Shows the image at the URL that `image` gives each option's record before its label.
    pub fn option_image_with(mut self, image: impl Fn(&R) -> Option<String> + Send + Sync + 'static) -> Self {
        self.options.set_option_image(image);
        self
    }

    /// Loads at most `limit` options at a time, rather than [`OPTIONS_LIMIT`].
    ///
    /// # Panics
    ///
    /// When `limit` is 0, so that the panel fails to boot.
    #[track_caller]
    pub fn options_limit(mut self, limit: u64) -> Self {
        self.options.set_limit(limit);
        self
    }

    /// Lets the user create a record of the type in a modal while the type is chosen, through its resource's
    /// form, which the resource's policy authorizes and its write path saves, and choose it, as
    /// [`Select::create_option_form`] does for a select of one related model.
    pub fn create_option_form(mut self) -> Self {
        self.options.set_create_option_form();
        self
    }

    /// Lets the user edit the chosen record of the type in a modal, as
    /// [`Select::edit_option_form`] does.
    pub fn edit_option_form(mut self) -> Self {
        self.options.set_edit_option_form();
        self
    }

    /// Lets the user choose a record of the type from its resource's table in a modal, with its search, sort,
    /// filters and tabs, as [`Select::table_select`] does.
    pub fn table_select(mut self) -> Self {
        self.options.set_table_select();
        self
    }
}

impl<R> MorphToSelectType<R> {
    fn erased(self) -> MorphToSelectType {
        MorphToSelectType {
            morph: self.morph,
            label: self.label,
            options: self.options,
            model: PhantomData,
        }
    }
}

/// The types of a [`MorphToSelect`] over the `#[morph]` enum `E`: a tuple of up to 32
/// [`MorphToSelectType`]s, each of a model that the enum lists.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of the models of `{E}`",
    label = "expected a tuple of `MorphToSelectType`s, each of a model that `{E}` lists",
    note = "write the types as a tuple: `(MorphToSelectType::new(Post::title), MorphToSelectType::new(Video::title))`"
)]
pub trait IntoMorphToSelectTypes<E> {
    /// The types, in order.
    fn into_types(self) -> Vec<MorphToSelectType>;
}

macro_rules! tuple_types {
    ($($r:ident),+) => {
        impl<E, $($r),+> IntoMorphToSelectTypes<E> for ($(MorphToSelectType<$r>,)+)
        where
            $(E: From<$r>),+
        {
            fn into_types(self) -> Vec<MorphToSelectType> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($r,)+) = self;
                vec![$($r.erased()),+]
            }
        }
    };
}

tuples!(tuple_types);

/// The records that the key column of a polymorphic relation may hold, by the morph name that its type
/// column holds.
#[derive(Debug, Clone)]
pub(crate) struct MorphOptions {
    pub(crate) kind: &'static str,
    pub(crate) types: Vec<(&'static str, RecordOptions)>,
}

impl MorphOptions {
    pub(crate) fn of(&self, kind: Option<&Value>) -> Option<&RecordOptions> {
        let kind = kind.and_then(Value::as_str)?;
        self.types
            .iter()
            .find_map(|(morph, options)| (*morph == kind).then_some(options))
    }

    /// What `values`, a write's, make of the relation that `record` holds, whose key column is `key`. A
    /// column that they leave out keeps the record's value.
    pub(crate) fn written<'a>(
        &'a self,
        key: &str,
        values: &'a Map<String, Value>,
        record: Option<&'a Map<String, Value>>,
    ) -> Written<'a> {
        if !values.contains_key(key) && !values.contains_key(self.kind) {
            return Written::Kept;
        }
        let stored = |name: &str| record.and_then(|record| record.get(name));
        let held = |name: &str| {
            values
                .get(name)
                .or_else(|| stored(name))
                .filter(|value| !value.is_null())
        };
        let text = |value: Option<&Value>| value.and_then(option_text);
        match (held(self.kind), held(key)) {
            (None, None) => Written::Kept,
            (kind, chosen)
                if record.is_some() && text(kind) == text(stored(self.kind)) && text(chosen) == text(stored(key)) =>
            {
                Written::Kept
            }
            (kind, Some(key)) => self
                .of(kind)
                .map_or(Written::Invalid, |options| Written::Chosen(options, key)),
            (Some(_), None) => Written::Invalid,
        }
    }
}

pub(crate) enum Written<'a> {
    Kept,
    Chosen(&'a RecordOptions, &'a Value),
    Invalid,
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::db::Json;
    use laravel::model::{MorphTo, MorphType, model, morph};
    use laravel::validation::{InvalidInput, ValidationError};
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::action::{Input, InputField};
    use crate::form::fields::repeater::{ItemsAre, check_item_form};
    use crate::form::{Form, Repeater, SelectModals};

    #[model]
    pub struct Article {
        pub id: i64,
        pub title: String,
    }

    #[model]
    pub struct LiveStream {
        pub id: i64,
        pub name: String,
    }

    #[morph]
    pub enum Leadable {
        Article(Article),
        LiveStream(LiveStream),
    }

    #[model]
    pub struct Newsletter {
        pub id: i64,
        pub lead_type: Option<MorphType<Leadable>>,
        pub lead_id: Option<i64>,

        #[morph_to]
        pub lead: MorphTo<Option<Leadable>>,
    }

    #[model]
    pub struct Banner {
        pub id: i64,
        pub target_type: MorphType<Leadable>,
        pub target_id: i64,

        #[morph_to]
        pub target: MorphTo<Leadable>,
    }

    fn lead() -> MorphToSelect<Newsletter, Option<MorphType<Leadable>>, Option<i64>> {
        MorphToSelect::new(
            Newsletter::lead_type,
            Newsletter::lead_id,
            (
                MorphToSelectType::new(Article::title),
                MorphToSelectType::new(LiveStream::name).label("Stream"),
            ),
        )
    }

    fn errors<M: 'static>(form: &Form<M>, input: Value) -> Vec<String> {
        let Value::Object(input) = input else { unreachable!() };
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
    fn a_type_opens_its_modals_while_it_is_chosen_for_a_user_whom_they_are_granted() {
        let select = MorphToSelect::<Newsletter, _, _>::new(
            Newsletter::lead_type,
            Newsletter::lead_id,
            (
                MorphToSelectType::new(Article::title)
                    .table_select()
                    .create_option_form(),
                MorphToSelectType::new(LiveStream::name),
            ),
        );
        let morph = select.spec.record.field.morph().expect("the record select's types");
        let article = Value::String(Article::META.morph.to_owned());
        let options = morph.of(Some(&article)).expect("the article type");
        assert!(options.has_table_select() && options.has_create_option_form() && !options.has_edit_option_form());
        let stream = Value::String(LiveStream::META.morph.to_owned());
        assert!(!morph.of(Some(&stream)).expect("the stream type").opens_modals());

        // The schema shows what the access grants, as it does a select's own modals.
        let mut access = FieldAccess::default();
        assert!(
            select.spec.to_schema_for(&access).unwrap().props["children"][1]
                .get("typeModals")
                .is_none()
        );
        let granted = SelectModals {
            create_option_form: false,
            edit_option_form: false,
            table_select: true,
        };
        access.grant_type_modals("lead_id", Article::META.morph, granted);
        access.grant_type_modals("lead_id", LiveStream::META.morph, SelectModals::default());
        let schema = serde_json::to_value(select.spec.to_schema_for(&access).unwrap()).unwrap();
        assert_eq!(
            schema["children"][1]["typeModals"],
            json!({ (Article::META.morph): { "tableSelect": true } })
        );
        assert_eq!(access.type_modals("lead_id", Article::META.morph), granted);
    }

    #[test]
    fn it_fuses_the_type_with_a_search_of_its_records() {
        let schema = serde_json::to_value(lead().spec.to_schema()).unwrap();
        assert_eq!(
            (&schema["component"], &schema["label"]),
            (&json!("FusedGroup"), &json!("Lead"))
        );
        let [kind, record] = [&schema["children"][0], &schema["children"][1]];
        assert_eq!(kind["name"], "lead_type");
        assert_eq!(
            kind["options"],
            json!([{ "value": "article", "label": "Article" }, { "value": "live_stream", "label": "Stream" }])
        );
        assert_eq!(
            (&record["name"], &record["optionsFrom"], &record["searchResults"]),
            (&json!("lead_id"), &json!("lead_type"), &json!(true))
        );
        assert_eq!(record["relationship"], Value::Null);
        assert_eq!(
            serde_json::to_value(lead().label("Opens with").spec.to_schema()).unwrap()["label"],
            "Opens with"
        );
        let noted = lead()
            .hint("Articles alone")
            .helper_text(Text::markdown("See **the archive**."));
        let noted = serde_json::to_value(noted.spec.to_schema()).unwrap();
        assert_eq!(
            (&noted["hint"], &noted["helperTextHtml"]),
            (&json!("Articles alone"), &json!("See <strong>the archive</strong>."))
        );
        assert!(noted.get("helperText").is_none() && noted["children"][1].get("hint").is_none());
    }

    #[test]
    fn an_empty_relation_takes_both_columns_or_neither() {
        let form = Form::<Newsletter>::new().components((lead(),));
        assert_eq!(
            errors(&form, json!({ "lead_type": null, "lead_id": null })),
            Vec::<String>::new()
        );
        assert_eq!(
            errors(&form, json!({ "lead_type": "article", "lead_id": 3 })),
            Vec::<String>::new()
        );
        assert_eq!(
            errors(&form, json!({ "lead_type": "article", "lead_id": null })),
            ["The lead field is required when lead type is present."]
        );
        assert_eq!(
            errors(&form, json!({ "lead_type": "banner", "lead_id": 3 })),
            ["The selected lead type is invalid."]
        );
    }

    #[test]
    fn a_relation_that_is_never_empty_is_required() {
        let target = MorphToSelect::new(
            Banner::target_type,
            Banner::target_id,
            (MorphToSelectType::new(Article::title),),
        );
        let form = Form::<Banner>::new().components((target,));
        assert_eq!(
            errors(&form, json!({ "target_type": null, "target_id": null })),
            ["The target type field is required.", "The target field is required."]
        );
    }

    #[test]
    fn its_setters_reach_both_columns() {
        let select = lead()
            .required()
            .hidden_on(Operation::Create)
            .disabled_on(Operation::Edit);
        for field in select.spec.fields() {
            assert!(field.is_required(), "{}", field.name());
            assert!(field.is_hidden_on(Operation::Create), "{}", field.name());
            assert!(field.is_disabled_on(Operation::Edit), "{}", field.name());
        }
        let schema = serde_json::to_value(select.spec.to_schema()).unwrap();
        assert_eq!(schema["hiddenOn"], json!(["create"]));
    }

    #[test]
    fn a_write_chooses_a_record_of_the_type_that_it_leaves_the_record_with() {
        let form = Form::<Newsletter>::new().components((lead(),));
        let field = form.spec.fields().find(|field| field.name() == "lead_id").unwrap();
        let morph = field.morph().unwrap();
        let written = |input: Value, record: Option<Value>| {
            let object = |value: Value| value.as_object().unwrap().clone();
            let (input, record) = (object(input), record.map(object));
            match morph.written("lead_id", &input, record.as_ref()) {
                Written::Kept => "kept".to_owned(),
                Written::Chosen(options, key) => format!("{} {key}", options.title()),
                Written::Invalid => "invalid".to_owned(),
            }
        };
        let stored = || Some(json!({ "lead_type": "article", "lead_id": 3 }));
        assert_eq!(
            written(json!({ "lead_type": "live_stream", "lead_id": 3 }), None),
            "name 3"
        );
        assert_eq!(written(json!({ "lead_type": null, "lead_id": null }), stored()), "kept");
        assert_eq!(
            written(json!({ "lead_type": "article", "lead_id": "3" }), stored()),
            "kept"
        );
        assert_eq!(written(json!({ "subject": "Rust" }), stored()), "kept");
        assert_eq!(written(json!({ "lead_id": 4 }), stored()), "title 4");
        // The key that the record holds is another record's of the new type.
        assert_eq!(written(json!({ "lead_type": "live_stream" }), stored()), "name 3");
        assert_eq!(written(json!({ "lead_type": null }), stored()), "invalid");
        assert_eq!(written(json!({ "lead_id": 3 }), None), "invalid");
        assert_eq!(written(json!({ "lead_type": "article" }), None), "invalid");
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Pick {
        #[serde(default)]
        lead_type: Option<MorphType<Leadable>>,
        #[serde(default)]
        lead_id: Option<i64>,
    }

    impl Pick {
        const LEAD_TYPE: InputField<Self, Option<MorphType<Leadable>>> = InputField::new("lead_type");
        const LEAD_ID: InputField<Self, Option<i64>> = InputField::new("lead_id");
    }

    impl Input for Pick {}

    impl FormValue for Pick {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    struct Picks;

    impl ModelColumn<Newsletter> for Picks {
        type Value = Json<Vec<Pick>>;

        fn name(&self) -> &'static str {
            "picks"
        }
    }

    fn picks(stream: MorphToSelectType<LiveStream>) -> Repeater<Newsletter, Pick> {
        Repeater::new(Picks).schema(|item| {
            item.components((MorphToSelect::new(
                Pick::LEAD_TYPE,
                Pick::LEAD_ID,
                (MorphToSelectType::new(Article::title), stream),
            ),))
        })
    }

    #[test]
    fn a_lists_items_hold_one_whose_type_and_key_each_item_checks() {
        let form = Form::<Newsletter>::new().components((picks(MorphToSelectType::new(LiveStream::name)),));
        let lead = Form::<Newsletter>::new().components((lead(),));
        check_item_form(&lead.spec, "`newsletters` repeater's items", ItemsAre::Records);
        let item_errors = |input: Value| {
            let Value::Object(input) = input else { unreachable!() };
            let validated = form.spec.validate(Operation::Edit, input, None, |_| -> Rule {
                unreachable!("no field is unique")
            });
            let mut validation = pin!(validated);
            let Poll::Ready(result) = validation.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
                panic!("validation waited");
            };
            let error = result.expect_err("the input is invalid");
            let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
            invalid.errors().clone().into_iter().collect::<Vec<_>>()
        };
        assert_eq!(
            item_errors(json!({ "picks": [
                { "lead_type": "article", "lead_id": 3 },
                { "lead_type": "live_stream", "lead_id": null },
            ] })),
            [(
                "picks.1.lead_id".to_owned(),
                vec!["The lead field is required when lead type is present.".to_owned()]
            )]
        );
        assert_eq!(
            item_errors(json!({ "picks": [{ "lead_type": "banner", "lead_id": 3 }] })),
            [(
                "picks.0.lead_type".to_owned(),
                vec!["The selected lead type is invalid.".to_owned()]
            )]
        );
        let schema = serde_json::to_value(form.spec.to_schema()).unwrap();
        let record = &schema["components"][0]["children"][0]["children"][1];
        assert_eq!(
            (&record["name"], &record["optionsFrom"], &record["searchResults"]),
            (&json!("lead_id"), &json!("lead_type"), &json!(true))
        );
    }

    #[test]
    #[should_panic(
        expected = "the `lead_id` field of the `picks` repeater's items can't be a select with a table to choose from"
    )]
    fn a_lists_items_open_no_table_of_a_type() {
        let _ = picks(MorphToSelectType::new(LiveStream::name).table_select());
    }

    #[test]
    #[should_panic(expected = "the `lead_id` field of the `newsletter` relation's record can't be a `MorphToSelect`'s")]
    fn a_related_records_layout_holds_none() {
        let form = Form::<Newsletter>::new().components((lead(),));
        check_item_form(&form.spec, "`newsletter` relation's record", ItemsAre::Record);
    }

    #[test]
    #[should_panic(expected = "the `lead_type` select has two options with the value `article`")]
    fn a_model_is_one_of_its_types() {
        let _: MorphToSelect<Newsletter, _, _> = MorphToSelect::new(
            Newsletter::lead_type,
            Newsletter::lead_id,
            (
                MorphToSelectType::new(Article::title),
                MorphToSelectType::new(Article::title),
            ),
        );
    }
}
