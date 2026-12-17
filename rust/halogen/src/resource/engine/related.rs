// The records that a form's layouts edit, each the one record of a `#[belongs_to]` or a `#[has_one]` relation.

use std::any::type_name;

use laravel::validation::{InvalidInput, Rule, Rules, ValidationError};
use serde_json::Value;

use super::children::{ChildFact, load_children, write_item};
use super::model::ModelFacts;
use super::writer::Writer;
use super::writes::EditForm;
use crate::RecordAbility;
use crate::events::FieldChange;
use crate::form::input::FormInput;
use crate::form::{Children, Field, FieldAccess, FormSpec, HasMany, ItemKeys, RuleKind, SchemaError};
use crate::http::precognition::Precognition;
use crate::resource::ErasedRecord;
use crate::table::option_text;

/// What keeps a user from writing the record that a layout edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Withheld {
    /// They may view the record and not update it.
    ReadOnly,
    /// They may not view the record, or there is none and they may not create one.
    Hidden,
}

fn layouts<'a>(edit: &EditForm<'a>) -> impl Iterator<Item = (&'static ChildFact, &'a HasMany)> {
    let form = edit.form;
    edit.writes
        .children
        .iter()
        .filter(|fact| fact.is_one())
        .filter_map(move |fact| Some((fact, form.has_many(fact.name())?)))
}

impl EditForm<'_> {
    /// The layouts whose related record of `record`, or of a create without one, the policy of its
    /// model's resource keeps the writer from writing. A create is refused where the record can't do
    /// without a related record that the user may not create.
    pub(crate) async fn withheld(
        &self,
        writer: &dyn Writer,
        record: Option<&ErasedRecord<'_>>,
    ) -> laravel::Result<Vec<(&'static str, Withheld)>> {
        let mut withheld = Vec::new();
        for (fact, field) in layouts(self) {
            let held = match record {
                Some(record) => fact.load_one(record, field, false).await?,
                None => None,
            };
            let mut policy = writer.child_policy(fact.path())?;
            let Some((held, _)) = held else {
                if policy.can_create().await? {
                    continue;
                }
                if record.is_none() && !self.writes.creates_itself && fact.is_required_by(self.model) {
                    return Err(laravel::abort(403));
                }
                withheld.push((fact.name(), Withheld::Hidden));
                continue;
            };
            if policy.allows(&held, RecordAbility::Update).await? {
                continue;
            }
            let seen = policy.allows(&held, RecordAbility::View).await?;
            withheld.push((fact.name(), if seen { Withheld::ReadOnly } else { Withheld::Hidden }));
        }
        Ok(withheld)
    }
}

impl FieldAccess {
    pub(crate) fn withhold(&mut self, withheld: &[(&'static str, Withheld)]) {
        for (field, how) in withheld {
            match how {
                Withheld::ReadOnly => self.lock(field),
                Withheld::Hidden => self.hide(field),
            }
        }
    }
}

// Whether `input` holds the values of another related record than the one that `stored`, the record's JSON with its
// items, has: another save gave the record that one since the user opened it.
pub(crate) fn names_another(edit: &EditForm<'_>, form: &FormInput, keys: &ItemKeys, stored: &Value) -> bool {
    layouts(edit).any(|(fact, field)| {
        let carried = keys.list(fact.name()).first().and_then(ItemKeys::key);
        form.writes(fact.name())
            && carried.is_some()
            && carried != stored[fact.name()].get(field.key()).and_then(option_text).as_deref()
    })
}

// Checks the unique fields of the related records that `input` writes against their own tables, each without the one
// that `record` has.
pub(crate) async fn check_unique(
    edit: &EditForm<'_>,
    input: &FormInput,
    record: Option<&ErasedRecord<'_>>,
) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    for (fact, field) in layouts(edit) {
        let Some(Value::Object(values)) = input.value(fact.name()) else {
            continue;
        };
        let layout = edit.form.fields().find(|layout| layout.name() == fact.name());
        let kinds = layout
            .and_then(Field::items)
            .map(|items| items.kinds())
            .unwrap_or_default();
        let checked = kinds
            .iter()
            .flat_map(|kind| kind.form.fields())
            .filter(|unique| unique.is_unique() && values.contains_key(unique.name()));
        let checked: Vec<&Field> = checked.collect();
        let held = match record {
            Some(record) if !checked.is_empty() => fact.load_one(record, field, false).await?,
            _ => None,
        };
        let held = held.as_ref().map(|(held, _)| held);
        let mut rules = Rules::new();
        for unique in checked {
            let rule: Rule = match unique.unique_in_rule(held.map(ErasedRecord::as_any)) {
                Some(rule) => rule,
                None => unique.modify_unique(fact.unique_rule(unique.name(), held)?).into(),
            };
            let checks = unique.field_rules();
            rules = rules
                .field(unique.name(), [checks.with_message(RuleKind::Unique, rule)])
                .label(unique.name(), checks.attribute(&unique.label()));
            if unique.is_nullable() {
                rules = rules.nullable(unique.name());
            }
        }
        match rules.validate(values).await {
            Ok(()) => {}
            Err(ValidationError::Invalid(invalid)) => {
                for (key, messages) in invalid.errors() {
                    for message in messages {
                        errors.add(format!("{}.{key}", fact.name()), message);
                    }
                }
            }
            Err(ValidationError::Failed(error)) => return Err(error),
        }
    }
    Precognition::asked(
        input.check(),
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) },
    )
}

// Writes the records of the `#[belongs_to]` relations that the form's layouts edit before `record`, which an update
// has, and hands `form` each one that it creates, whose key the record's foreign key takes. `children` keeps the items
// that follow the record.
pub(crate) async fn write_preceding(
    edit: &EditForm<'_>,
    writer: &dyn Writer,
    record: Option<&ErasedRecord<'_>>,
    children: &mut [Option<Children>],
    form: &mut FormInput,
    checked: Option<&ItemKeys>,
) -> laravel::Result<Vec<FieldChange>> {
    let mut changes = Vec::new();
    for (fact, items) in edit.writes.children.iter().zip(children) {
        if !fact.precedes() {
            continue;
        }
        let (Some(items), Some(field)) = (items.take(), edit.form.has_many(fact.name())) else {
            continue;
        };
        let (stored, old) = match record {
            Some(record) => (
                fact.load_one(record, field, false).await?,
                load_children(fact, record, field, false).await?,
            ),
            None => (None, Value::Null),
        };
        let creates = stored.is_none();
        let Some(write) = items.pair_one(stored, field.key()) else {
            continue;
        };
        let checked = checked.map(|checked| checked.list(fact.name()));
        let mut policy = writer.child_policy(fact.path())?;
        let (related, wrote) = write_item(writer, fact, None, write, field, &mut *policy, checked).await?;
        if wrote {
            changes.push(FieldChange {
                field: fact.name().to_owned(),
                old,
                new: fact.item(&related, field).await?,
            });
        }
        if creates {
            let foreign = edit.model.foreign_key(fact.name()).map(|foreign| foreign.name);
            form.relate(fact.name(), foreign.zip(Some(fact.key_of(&related, field)?)), related);
        }
    }
    Ok(changes)
}

/// Why the layouts of `form` can't edit their related records, for `owner`'s boot check.
pub fn related_problems(
    owner: &str,
    form: &FormSpec,
    model: &ModelFacts,
    children: &[ChildFact],
    required: &[&str],
    is_simple: bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    for fact in children.iter().filter(|fact| fact.is_one()) {
        let name = fact.name();
        let layouts: Vec<_> = form.fields().filter(|field| field.name() == name).collect();
        let Some(layout) = layouts.first() else {
            continue;
        };
        if is_simple {
            problems.push(format!(
                "{owner}'s form edits the `{name}` relation's record, but the one modal of a simple resource can't \
                 follow each record's policy: give the resource its own create and edit pages, or edit the record in \
                 its own resource"
            ));
        }
        if layouts.len() > 1 {
            problems.push(format!(
                "{owner}'s form edits the `{name}` relation's record in two layouts: put its fields in one"
            ));
        }
        let foreign = model.foreign_key(name).filter(|_| fact.precedes());
        if let Some(foreign) = &foreign {
            if form.fields().any(|field| field.name() == foreign.name) {
                problems.push(format!(
                    "{owner}'s form edits the `{name}` relation's record and writes its foreign key `{}` too, which \
                     would relate another record: keep the layout or the field",
                    foreign.name
                ));
            } else if required.contains(&foreign.name) && layout.can_be_left_out() {
                problems.push(format!("{owner}: {}", SchemaError::RequiredColumns(vec![foreign.name])));
            }
        }
        for kind in layout.items().map(|items| items.kinds()).unwrap_or_default() {
            if let Err(error) = kind.form.check_record(&fact.required()) {
                problems.push(format!("{owner}'s `{name}` relation's record: {error}"));
            }
            for field in kind.form.fields() {
                let is_checked = field.has_unique_in() || fact.has_unique_rule(field.name());
                if field.is_unique() && !is_checked {
                    problems.push(format!(
                        "{owner} can't check that `{name}.{}` is unique: `Rule::unique` can't look up its column's type",
                        field.name()
                    ));
                }
            }
        }
    }
    problems
}

pub(super) fn missing_rule<N>(column: &str) -> laravel::Error {
    laravel::Error::msg(format!(
        "`{}::{column}` has no `unique` rule, which the panel checks as it boots",
        type_name::<N>()
    ))
}

#[cfg(test)]
mod tests {
    use laravel::validation::DatabaseRules;

    use super::super::children::tenant_create;
    use super::super::fixtures::{Article, Author, articles};
    use super::*;
    use crate::form::{Form, Group, Operation, TextInput, field};

    fn author() -> ChildFact {
        ChildFact::belongs_to(
            "author",
            Article::author,
            Author::query,
            |query, item| {
                Box::pin(async move {
                    let mut create = tenant_create(query)?;
                    if let Some(name) = item.take::<String>("name") {
                        create = create.name(name);
                    }
                    item.finish()?;
                    create.await
                })
            },
            |author, item| {
                Box::pin(async move {
                    if let Some(name) = item.take::<String>("name") {
                        author.update().name(name).await?;
                    }
                    item.finish()
                })
            },
            |author| Box::pin(author.delete()),
            |column| (column == "name").then(|| Rule::unique(Author::name)),
        )
    }

    fn named() -> Group<dyn crate::form::FormComponent<Article>> {
        Group::belongs_to(Article::author)
            .schema(|author: Form<Author>| author.components((TextInput::new(Author::name).required().unique(),)))
    }

    fn problems(form: Form<Article>, is_simple: bool) -> Vec<String> {
        let required = ["author_id", "votes"];
        related_problems("Articles", &form.into(), &articles(), &[author()], &required, is_simple)
    }

    #[test]
    fn a_form_edits_the_record_that_its_own_belongs_to() {
        let form = || Form::new().components((TextInput::new(Article::votes).required(), named()));
        assert!(problems(form(), false).is_empty());
        let [problem] = &*problems(form(), true) else {
            panic!("a simple resource's form passes");
        };
        assert!(
            problem.contains("give the resource its own create and edit pages"),
            "{problem}"
        );
    }

    #[test]
    fn a_layout_is_the_one_place_that_relates_its_record() {
        let [problem] = &*problems(Form::new().components((named(), named())), false) else {
            panic!("two layouts pass");
        };
        assert!(problem.contains("in two layouts: put its fields in one"), "{problem}");
        let form = Form::new().components((TextInput::new(Article::author_id), named()));
        let [problem] = &*problems(form, false) else {
            panic!("a field of the foreign key passes");
        };
        assert!(problem.contains("writes its foreign key `author_id` too"), "{problem}");
    }

    #[test]
    fn a_create_cant_leave_out_what_the_columns_require() {
        let left_out = [
            named().hidden_on(Operation::Create),
            named().visible_when(field(Article::votes).gt(1_i64)),
        ];
        for layout in left_out {
            let [problem] = &*problems(Form::new().components((layout,)), false) else {
                panic!("a layout that a create may leave out passes");
            };
            assert!(problem.contains("a create could leave out `author_id`"), "{problem}");
        }
        let unnamed = Group::belongs_to(Article::author)
            .schema(|author: Form<Author>| author.components((TextInput::new(Author::name),)));
        let [problem] = &*problems(Form::new().components((unnamed,)), false) else {
            panic!("an author without a name passes");
        };
        assert!(
            problem.contains("`author` relation's record: a create could leave out `name`"),
            "{problem}"
        );
    }
}
