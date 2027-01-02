// A layout over the one record of a relation holds that record's fields as one field of its form, named after the
// relation, whose value is an object.

use std::any::TypeId;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};

use crate::form::fields::repeater::{Items, ItemsAre, check_item_form};
use crate::form::fields::repeater_relationship::Relation;
use crate::form::word;
use crate::form::{Field, FieldAccess, FormSpec};
use crate::i18n::Label;
use crate::schema;

/// A [`Group`](crate::form::Group) or a [`Fieldset`](crate::form::Fieldset) that edits one related
/// record, which `belongs_to` and `has_one` start and [`schema`](Self::schema) gives its fields:
///
/// ```ignore
/// Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
///     customer.components([TextInput::new(Customer::email).email().required()])
/// })
/// ```
#[must_use = "a related record's layout is a component once `schema` gives it fields"]
pub struct RelatedRecord<L, N> {
    pub(super) layout: L,
    pub(super) name: &'static str,
    pub(super) key: &'static str,
    pub(super) label: Option<Label>,
    pub(super) model: PhantomData<fn() -> N>,
}

impl<L, N> fmt::Debug for RelatedRecord<L, N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RelatedRecord")
            .field("name", &self.name)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

pub(super) struct Related {
    pub(super) field: Field,
    form: Arc<FormSpec>,
    key: &'static str,
}

impl Related {
    #[track_caller]
    pub(super) fn new<N: 'static>(name: &'static str, key: &'static str, label: Option<Label>, form: FormSpec) -> Self {
        let record = format!("`{name}` relation's record");
        check_item_form(&form, &record, ItemsAre::Record);
        assert!(
            form.disabled_when.is_none(),
            "the {record} can't be disabled by its own `disabled_when`, which only a form's own record is: disable the \
             layout with its `disabled_when`"
        );
        let form = Arc::new(form);
        let mut field = Field::new(name, false);
        if let Some(label) = label {
            field.set_label(label);
        }
        field.rules_mut().add_custom(Rule::custom(IsRecord));
        field.set_items(Items::one(Arc::clone(&form), Relation::new(TypeId::of::<N>(), key)));
        Self { field, form, key }
    }

    pub(super) fn relationship(&self) -> schema::LayoutRelationship {
        schema::LayoutRelationship {
            name: self.field.name().to_owned(),
            key: self.key.to_owned(),
            label: self.field.label(),
            disabled_when: self.field.disabled_when().cloned(),
        }
    }

    // `None` when the layout is hidden from the user, or holds no field that they may see.
    pub(super) fn children(&self, access: &FieldAccess) -> Option<Vec<schema::Component>> {
        let name = self.field.name();
        if access.is_hidden(name) {
            return None;
        }
        let mut items = access.items(name).clone();
        if access.is_read_only(name) {
            items.lock_others(&self.form, &[]);
        }
        let children = self.form.to_schema_for(&items).components;
        (!children.is_empty()).then_some(children)
    }
}

#[derive(Debug)]
struct IsRecord;

impl ValidationRule for IsRecord {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let is_record = |value: &InputValue| value.is_object();
        if field.value.filter(|value| !value.is_null()).is_none_or(is_record) {
            Ok(())
        } else {
            Err(field.reject(Message::new(word("validation.invalid").await)))
        }
    }
}

macro_rules! related {
    ($ty:ident, $what:literal, $($new:expr)+) => {
        impl<M: 'static> $ty<dyn $crate::form::FormComponent<M>> {
            #[doc = concat!("A ", $what, " that edits the record that `relation`, a `#[belongs_to]` relation such as")]
            /// `Order::customer`, relates to the form's, in the fields that
            /// [`schema`](crate::form::RelatedRecord::schema) gives it.
            ///
            /// The form takes the layout as one field, named after the relation, so an error of the
            /// record's is at `customer.email`. The edit page starts with the related record. A save
            /// validates its fields and writes them inside its transaction, through the related
            /// model's setters, so that its hooks and events run. When there is no related record, it
            /// creates one before the form's, whose foreign key takes its key and can be `NOT NULL`.
            /// It deletes none.
            ///
            /// The policy of the related model's resource decides, and the panel fails to boot without
            /// that resource. A user who may not `update` the record sees its fields read-only, and
            #[doc = concat!("one who may not `view` it either, or `create` the one that is missing, sees no ", $what, ".")]
            ///
            /// A save whose values carry the key of another related record than the form's record has,
            /// since another save changed it, is a conflict and writes nothing.
            pub fn belongs_to<R, Q, N>(_relation: R) -> $crate::form::RelatedRecord<Self, N>
            where
                R: Fn(&M) -> Q + 'static,
                M: $crate::HasRelation<R, Related = N>,
                N: $crate::macro_support::HasKey,
            {
                Self::related::<R, N>()
            }

            #[doc = concat!("A ", $what, " that edits the record that `relation`, a `#[has_one]` relation such as")]
            /// `User::profile`, relates to the form's, as [`belongs_to`](Self::belongs_to) does. When
            /// there is no related record, a save creates one after the form's record, through the
            /// relation, which fills its foreign key in.
            pub fn has_one<R, Q, N>(_relation: R) -> $crate::form::RelatedRecord<Self, N>
            where
                R: Fn(&M) -> Q + 'static,
                M: $crate::HasRelation<R, Related = N>,
                N: $crate::macro_support::HasKey,
            {
                Self::related::<R, N>()
            }

            fn related<R, N: $crate::macro_support::HasKey>() -> $crate::form::RelatedRecord<Self, N> {
                $crate::form::RelatedRecord {
                    layout: $($new)+,
                    name: $crate::form::relation_name::<R>(),
                    key: N::KEY_COLUMN,
                    label: None,
                    model: ::std::marker::PhantomData,
                }
            }
        }

        impl<M: 'static, N: 'static> $crate::form::RelatedRecord<$ty<dyn $crate::form::FormComponent<M>>, N> {
            /// Names the related record where the panel speaks of it, as in a conflict of two saves and in
            /// a fieldset's legend. Its relation's name does unless set.
            pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
                self.label = Some(label.into());
                self
            }

            /// The layout, with the fields of the related record: `build` receives an empty form of the
            /// related model, whose columns are the layout's.
            ///
            /// # Panics
            ///
            /// When one of the fields is `distinct`, which compares the items of a list, or shows a form
            /// action, which runs on a form's own state, when it is a select with option forms or a
            /// table, or another layout over a related record, which only a form's own components can be,
            /// when a step of a wizard has an
            /// [`after_validation`](crate::form::Step::after_validation), which only a form's own wizard
            /// runs, when the form has a [`disabled_when`](crate::form::Form::disabled_when), or when its
            /// expressions read one another in a cycle, so that the panel fails to boot.
            #[track_caller]
            pub fn schema(
                self,
                build: impl FnOnce($crate::form::Form<N>) -> $crate::form::Form<N>,
            ) -> $ty<dyn $crate::form::FormComponent<M>> {
                let Self {
                    mut layout,
                    name,
                    key,
                    label,
                    ..
                } = self;
                let mut form = $crate::form::Form::new();
                form.spec.columns = layout.spec.frame.columns;
                let form = $crate::form::FormSpec::from(build(form));
                layout.spec.frame.columns = form.columns;
                let related = $crate::form::layouts::related::Related::new::<N>(name, key, label, form);
                layout.spec.frame.name(&related.field);
                layout.spec.related = Some(related);
                layout
            }
        }
    };
}

pub(super) use related;

#[cfg(test)]
mod tests {
    use laravel::validation::{InvalidInput, Rule};
    use serde_json::{Map, Value, json};

    use crate::form::{FieldAccess, Fieldset, Form, FormComponent, Group, Operation, Repeater, TextInput, field};
    use crate::model_column::fixtures::{Comment, Post};
    use crate::ready::ready;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    fn group() -> Group<dyn FormComponent<Post>> {
        Group::belongs_to(Post::comments).schema(|comment: Form<Comment>| {
            comment
                .columns(2)
                .components((TextInput::new(Comment::VOTES).required().max_value(10),))
        })
    }

    fn validated(form: &Form<Post>, operation: Operation, input: Value) -> laravel::Result<Value> {
        let unique = |_: &'static str| -> Rule { unreachable!("no field is unique") };
        ready(form.spec.validate(operation, object(input), None, unique)).map(Value::Object)
    }

    #[test]
    fn the_layout_is_one_field_named_after_its_relation() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE), group()));
        let names: Vec<_> = form.fields().map(crate::form::Field::name).collect();
        assert_eq!(names, ["title", "comments"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let group = &schema["components"][1];
        assert_eq!(
            group["relationship"],
            json!({ "name": "comments", "key": "id", "label": "Comments" })
        );
        assert_eq!(group["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(group["children"][0]["name"], json!("votes"));
        assert!(form.spec.has_many("comments").is_some_and(|related| related.is_one()));
    }

    #[test]
    fn the_label_is_a_fieldsets_legend() {
        let legend = |fieldset: Fieldset<dyn FormComponent<Post>>| {
            let form = Form::<Post>::new().components((fieldset,));
            let schema = serde_json::to_value(form.to_schema()).unwrap();
            let fieldset = &schema["components"][0];
            (fieldset["label"].clone(), fieldset["relationship"]["label"].clone())
        };
        let votes = |comment: Form<Comment>| comment.components((TextInput::new(Comment::VOTES),));
        let named = Fieldset::has_one(Post::comments).label("First comment").schema(votes);
        assert_eq!(legend(named), (json!("First comment"), json!("First comment")));
        let unnamed = Fieldset::has_one(Post::comments).schema(votes);
        assert_eq!(legend(unnamed), (json!("Comments"), json!("Comments")));
    }

    #[test]
    fn an_error_of_the_records_is_under_the_relation() {
        let form = Form::<Post>::new().components((group(),));
        let error_of = |input: Value| {
            let error = validated(&form, Operation::Create, input).unwrap_err();
            let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
            invalid.errors().keys().cloned().collect::<Vec<_>>()
        };
        assert_eq!(error_of(json!({ "comments": { "votes": 11 } })), ["comments.votes"]);
        assert_eq!(error_of(json!({ "comments": {} })), ["comments.votes"]);
        assert_eq!(error_of(json!({ "comments": [{ "votes": 1 }] })), ["comments"]);
        assert_eq!(
            validated(
                &form,
                Operation::Create,
                json!({ "comments": { "votes": 1, "rating": 5 } })
            )
            .unwrap(),
            json!({ "comments": { "votes": 1 } }),
            "a value without a field isn't written"
        );
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "comments": null })).unwrap(),
            json!({}),
            "no record is written where there is none"
        );
    }

    #[test]
    fn the_layouts_conditions_hide_the_whole_record() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            group().visible_when(field(Post::TITLE).filled()),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let group = &schema["components"][1];
        assert_eq!(group["visibleWhen"], json!({ "op": "filled", "field": "title" }));
        assert!(
            group["children"][0].get("visibleWhen").is_none(),
            "the record's fields read its own values"
        );
        assert_eq!(
            validated(
                &form,
                Operation::Create,
                json!({ "title": "", "comments": { "votes": 99 } })
            )
            .unwrap(),
            json!({ "title": "" })
        );
    }

    #[test]
    fn a_disabled_layout_writes_no_record() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            group().disabled_when(field(Post::TITLE).filled()),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let group = &schema["components"][1];
        assert_eq!(
            group["relationship"]["disabledWhen"],
            json!({ "op": "filled", "field": "title" })
        );
        assert!(
            group["children"][0].get("disabledWhen").is_none(),
            "the record's fields read its own values"
        );
        let sent = |title: &str, votes: i32| json!({ "title": title, "comments": { "votes": votes } });
        assert_eq!(
            validated(&form, Operation::Create, sent("A", 99)).unwrap(),
            json!({ "title": "A" })
        );
        assert_eq!(validated(&form, Operation::Create, sent("", 1)).unwrap(), sent("", 1));
    }

    #[test]
    fn a_layout_locks_its_record_for_the_users_that_its_ability_denies() {
        let form = Form::<Post>::new().components((group().editable_for(|admin: &bool| *admin),));
        let admin = ready(form.spec.access(&true)).unwrap();
        assert!(!admin.is_locked("comments"));
        let access = ready(form.spec.access(&false)).unwrap();
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        assert_eq!(schema["components"][0]["children"][0]["readOnly"], json!(true));
    }

    #[test]
    fn a_record_that_the_user_may_not_write_is_read_only_or_left_out() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE), group()));
        let shown = |access: &FieldAccess| {
            let schema = serde_json::to_value(form.spec.to_schema_for(access)).unwrap();
            schema["components"].as_array().unwrap().clone()
        };
        let mut access = FieldAccess::default();
        access.lock("comments");
        assert_eq!(shown(&access)[1]["children"][0]["readOnly"], json!(true));
        access.hide("comments");
        assert_eq!(shown(&access).len(), 1);
        let input = object(json!({ "title": "A", "comments": { "votes": 1 } }));
        let (_, written) = form
            .spec
            .resolve(
                Operation::Edit,
                input,
                None,
                &access,
                &[],
                &crate::form::Wording::english(),
            )
            .unwrap();
        assert_eq!(Value::Object(written), json!({ "title": "A" }));
    }

    #[test]
    #[should_panic(expected = "it holds that record's fields alone")]
    fn a_layout_over_a_record_holds_no_component_of_the_forms_own() {
        let _ = group().schema((TextInput::new(Post::TITLE),));
    }

    #[test]
    #[should_panic(expected = "the `comments` repeater's items can't edit the `replies` relation's record in a layout")]
    fn only_the_forms_own_layouts_edit_a_record() {
        let _ = Repeater::has_many(Post::comments).schema(|comment: Form<Comment>| {
            comment.components((Group::belongs_to(Comment::replies)
                .schema(|post: Form<Post>| post.components((TextInput::new(Post::TITLE),))),))
        });
    }

    #[test]
    #[should_panic(expected = "can't be disabled by its own `disabled_when`")]
    fn the_records_form_is_no_form_of_its_own() {
        let _ = Group::belongs_to(Post::comments).schema(|comment: Form<Comment>| {
            comment
                .components((TextInput::new(Comment::VOTES),))
                .disabled_when(field(Comment::VOTES).filled())
        });
    }
}
