use std::error::Error;
use std::fmt;

use crate::form::expr::expression_cycle;
use crate::form::field::NewTags;
use crate::form::{Field, FormSpec, Items, OUTER, Operation};

impl FormSpec {
    /// Checks that the form can be submitted, when the panel boots:
    ///
    /// - The expressions that hide or disable its fields don't read one another in a cycle, as in
    ///   `TextInput::new(Post::title).disabled_when(field(Post::title).filled())`: they could never
    ///   settle which fields the form submits.
    /// - Each field's `regex` pattern compiles.
    /// - A choice field names a source of options, what it gives them, such as a description or an
    ///   icon, is for one of them, and toggle buttons that hide their labels give each option an icon
    ///   and a tooltip.
    /// - A create can't leave out a column in `required`, the columns that the model requires a
    ///   create to set, such as those its `META` marks `required`: not an `Option`, not `#[default]`,
    ///   and neither the key nor a timestamp. Each field of such a column must be required on create,
    ///   or have a `default` or `default_with`, so that the create page asks for a value that the INSERT would otherwise
    ///   fail without, unless another field of the column, such as a
    ///   [`Hidden::fill_on_create`](crate::form::Hidden::fill_on_create), gives it one. A field hidden, disabled or read-only on create isn't written there, and
    ///   neither is one that an expression or a policy method can hide or lock, so its `default` only
    ///   states that a `creating` hook gives the column a value.
    /// - Each field that an item reads with [`outer_field`](crate::form::outer_field) is one of the form
    ///   around it, and not the list that holds the item.
    /// - No field is [`distinct`](crate::form::TextInput::distinct), which only a list checks across
    ///   its items.
    /// - A [`SaveButton`](crate::form::SaveButton) has a name of its own, and sets fields that a save
    ///   writes: no password, file, list of items or translatable field.
    /// - A [`translatable`](crate::form::TextInput::translatable) field writes a JSON column, a text
    ///   field writes a JSON column only when translatable, and no translatable field is unique.
    pub fn check(&self, required: &[&str]) -> Result<(), SchemaError> {
        if let Some(field) = self.fields().find(|field| field.is_distinct()) {
            return Err(SchemaError::DistinctOutsideList { field: [field.name()] });
        }
        self.check_fields(required)?;
        self.check_outer_fields(&mut Vec::new())
    }

    // `around` holds each form around this one, from the outermost, with its field that holds the items. An item's form
    // is built before those around it, so only a form of its own can check them all.
    fn check_outer_fields<'a>(&'a self, around: &mut Vec<(&'a FormSpec, &'static str)>) -> Result<(), SchemaError> {
        for (field, name) in self.names_read() {
            let outer = name.trim_start_matches(OUTER);
            let forms = (name.len() - outer.len()) / OUTER.len();
            if forms == 0 {
                continue;
            }
            let problem = match around.len().checked_sub(forms).map(|level| around[level]) {
                None => "no form is that far around it",
                Some((_, list)) if list == outer => "that field holds the item itself",
                Some((form, _)) if form.fields().all(|field| field.name() != outer) => {
                    "the form around it has no such field"
                }
                Some(_) => continue,
            };
            let list = around.last().map_or("", |(_, list)| list);
            return Err(SchemaError::OuterField {
                field: [field.unwrap_or(list)],
                name: name.to_owned(),
                problem,
            });
        }
        for field in self.fields() {
            for kind in field.items().into_iter().flat_map(Items::kinds) {
                around.push((self, field.name()));
                kind.form.check_outer_fields(around)?;
                around.pop();
            }
        }
        Ok(())
    }

    // As `check`, of the related record that a layout edits, whose fields no `distinct` compares.
    pub(crate) fn check_record(&self, required: &[&str]) -> Result<(), SchemaError> {
        self.check_fields(required)
    }

    pub(crate) fn check_item_form(&self) -> Result<(), SchemaError> {
        self.check_fields(&[])
    }

    /// The columns of `required` that this form writes on a create and `shorter`, a form that creates
    /// in its place, doesn't.
    pub(crate) fn left_out_of(&self, shorter: &FormSpec, required: &[&str]) -> Vec<&'static str> {
        let mut missing: Vec<&'static str> = Vec::new();
        for field in self.fields().filter(|field| field.is_writable_on(Operation::Create)) {
            let name = field.name();
            if required.contains(&name)
                && !missing.contains(&name)
                && !shorter.fields().any(|field| field.name() == name)
            {
                missing.push(name);
            }
        }
        missing
    }

    fn check_fields(&self, required: &[&str]) -> Result<(), SchemaError> {
        let fields: Vec<&Field> = self.fields().collect();
        if let Some(cycle) = expression_cycle(&fields) {
            return Err(SchemaError::ExpressionCycle(cycle));
        }
        for field in &fields {
            if let Some(problem) = field.option_problem() {
                return Err(problem.clone());
            }
            if let Some(value) = field.default_value().and_then(|default| field.unoffered(default)) {
                return Err(SchemaError::UnofferedDefault {
                    field: [field.name()],
                    value,
                });
            }
            if let Some((pattern, error)) = field.field_rules().invalid_pattern() {
                return Err(SchemaError::InvalidRegex {
                    field: [field.name()],
                    pattern: pattern.clone(),
                    error: error.clone(),
                });
            }
            if field.field_rules().is_in_minor_units() && field.field_rules().currency_hint().is_none() {
                return Err(SchemaError::MinorUnitsWithoutCurrency { field: [field.name()] });
            }
            if let Some(currency) = field.field_rules().currency_from() {
                if !currency.starts_with(OUTER) && !fields.iter().any(|other| other.name() == currency) {
                    return Err(SchemaError::MissingCurrency {
                        field: [field.name()],
                        currency: currency.to_owned(),
                    });
                }
                if field.field_rules().is_in_minor_units() && field.field_rules().has_bound_of_a_currency() {
                    return Err(SchemaError::BoundInAnyCurrency { field: [field.name()] });
                }
            }
            if field.is_translatable() && !field.writes_locale_map() {
                return Err(SchemaError::UntranslatableColumn { field: [field.name()] });
            }
            if field.writes_locale_map() && !field.is_translatable() {
                return Err(SchemaError::UntranslatedColumn { field: [field.name()] });
            }
            if field.is_translatable() && field.is_unique() {
                return Err(SchemaError::UniqueTranslations { field: [field.name()] });
            }
            if field.search_options().is_some_and(|options| !options.is_labelled()) {
                return Err(SchemaError::UnlabelledSearchResults([field.name()]));
            }
            if let Some(tags) = field.suggested_tags()
                && !matches!(tags.new_tags, NewTags::Added)
                && tags.tags.is_empty()
                && field.search_options().is_none()
            {
                return Err(SchemaError::NoOptions {
                    field: [field.name()],
                    sources: "`suggestions` or a related value that searches",
                });
            }
            if let Some(names) = field.upload().and_then(|upload| upload.names_field())
                && !fields.iter().any(|other| other.name() == names)
            {
                return Err(SchemaError::MissingFileNames {
                    field: [field.name()],
                    names,
                });
            }
        }
        self.check_save_buttons()?;
        // A column that one of its fields gives a value without the user, such as a
        // `Hidden::fill_on_create` beside a select that the create page hides, needs no other.
        let given: Vec<&str> = fields
            .iter()
            .filter(|field| field.has_default())
            .map(|field| field.name())
            .collect();
        let fields: Vec<_> = fields
            .into_iter()
            .filter(|field| required.contains(&field.name()) && !given.contains(&field.name()))
            .filter(|field| field.can_be_left_out() || !field.is_required_on(Operation::Create))
            .map(Field::name)
            .collect();
        if fields.is_empty() {
            Ok(())
        } else {
            Err(SchemaError::RequiredColumns(fields))
        }
    }
}

/// Why a resource can't use its form, which the panel reports as it boots.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaError {
    /// A create could submit the form without these fields, whose columns have to have a value.
    RequiredColumns(Vec<&'static str>),
    /// The expressions that hide or disable these fields read one another in a cycle: each field's
    /// read the next one's value, and the last one's the first's.
    ExpressionCycle(Vec<&'static str>),
    /// The field's `regex` pattern doesn't compile.
    InvalidRegex {
        /// The field.
        field: [&'static str; 1],
        /// The pattern.
        pattern: String,
        /// Why it doesn't compile.
        error: String,
    },
    /// The field reads an amount in the minor unit of a currency that it doesn't name.
    MinorUnitsWithoutCurrency {
        /// The field.
        field: [&'static str; 1],
    },
    /// The field reads the currency of its amount from a field that the form doesn't have.
    MissingCurrency {
        /// The field.
        field: [&'static str; 1],
        /// The name that it reads.
        currency: String,
    },
    /// The field bounds an amount in minor units whose currency another field holds, so the bound is
    /// another amount in each currency.
    BoundInAnyCurrency {
        /// The field.
        field: [&'static str; 1],
    },
    /// The select finds its options as the user types, and labels no chosen value, which the edit
    /// page and a save need.
    UnlabelledSearchResults([&'static str; 1]),
    /// The file field keeps its files' names in a column that no field of the form writes.
    MissingFileNames {
        /// The file field.
        field: [&'static str; 1],
        /// The column of the names.
        names: &'static str,
    },
    /// The field, or a component of its items, reads a field of the form around with
    /// [`outer_field`](crate::form::outer_field), which isn't there to read.
    OuterField {
        /// The field.
        field: [&'static str; 1],
        /// The name that it reads, with a `../` for each form out.
        name: String,
        /// Why it can't, as "no form is that far around it".
        problem: &'static str,
    },
    /// The field is distinct, which only a list's items can be.
    DistinctOutsideList {
        /// The field.
        field: [&'static str; 1],
    },
    /// The field is translatable, and its column holds one value rather than a JSON object of
    /// content locales.
    UntranslatableColumn {
        /// The field.
        field: [&'static str; 1],
    },
    /// The field writes text to a JSON column, which holds a value for each content locale, and
    /// isn't translatable.
    UntranslatedColumn {
        /// The field.
        field: [&'static str; 1],
    },
    /// The field is translatable and unique, which no rule checks across a column's locales.
    UniqueTranslations {
        /// The field.
        field: [&'static str; 1],
    },
    /// The field gives a description, an icon, a color or a tooltip to a value that none of its
    /// options holds.
    UnmatchedOption {
        /// The field.
        field: [&'static str; 1],
        /// What it gives, as "a description".
        detail: &'static str,
        /// The value.
        value: String,
    },
    /// The select offers a code that its standard doesn't have, such as `vn` for a country.
    UnknownCode {
        /// The field.
        field: [&'static str; 1],
        /// The code.
        code: String,
        /// What the code should be, as "an ISO 3166-1 country code".
        standard: &'static str,
    },
    /// The phone input's default country is none of those that `only` names.
    UnofferedCountry {
        /// The field.
        field: [&'static str; 1],
        /// The country.
        country: String,
    },
    /// The phone input's `only` names no country, so that it takes no number.
    NoCountries {
        /// The field.
        field: [&'static str; 1],
    },
    /// The choice field starts with a value that the user can't choose, so that a create which leaves
    /// the field as it is would fail.
    UnofferedDefault {
        /// The field.
        field: [&'static str; 1],
        /// The value.
        value: String,
    },
    /// The toggle buttons hide their labels, and the option has no icon or no tooltip to show
    /// instead.
    HiddenButtonLabel {
        /// The field.
        field: [&'static str; 1],
        /// The option's value.
        value: String,
    },
    /// The slider's lowest value isn't below its highest.
    EmptySlider {
        /// The field.
        field: [&'static str; 1],
        /// Its lowest value.
        min: String,
        /// Its highest value.
        max: String,
    },
    /// The choice field names no source of options, so no value of it can be saved.
    NoOptions {
        /// The field.
        field: [&'static str; 1],
        /// The setters that give it options, as "`options` or `enum_options`".
        sources: &'static str,
    },
    /// A save button of the form can't save what it says.
    SaveButton {
        /// The button's name.
        button: String,
        /// What is wrong with it.
        problem: String,
    },
}

impl SchemaError {
    /// The fields at fault.
    pub fn fields(&self) -> &[&'static str] {
        match self {
            Self::RequiredColumns(fields) | Self::ExpressionCycle(fields) => fields,
            Self::SaveButton { .. } => &[],
            Self::InvalidRegex { field, .. }
            | Self::MissingFileNames { field, .. }
            | Self::MinorUnitsWithoutCurrency { field }
            | Self::MissingCurrency { field, .. }
            | Self::BoundInAnyCurrency { field }
            | Self::UnlabelledSearchResults(field)
            | Self::OuterField { field, .. }
            | Self::DistinctOutsideList { field }
            | Self::UntranslatableColumn { field }
            | Self::UntranslatedColumn { field }
            | Self::UniqueTranslations { field }
            | Self::UnmatchedOption { field, .. }
            | Self::UnknownCode { field, .. }
            | Self::UnofferedCountry { field, .. }
            | Self::NoCountries { field }
            | Self::UnofferedDefault { field, .. }
            | Self::HiddenButtonLabel { field, .. }
            | Self::EmptySlider { field, .. }
            | Self::NoOptions { field, .. } => field,
        }
    }
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = |fields: &[&str], separator| {
            fields
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(separator)
        };
        match self {
            Self::SaveButton { button, problem } => write!(f, "the save button `{button}` {problem}"),
            Self::RequiredColumns(fields) => write!(
                f,
                "a create could leave out {}, whose column the model requires: show the field on create, with no \
                 expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, \
                 give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or \
                 `#[default]`",
                names(fields, ", ")
            ),
            Self::ExpressionCycle(fields) => write!(
                f,
                "the expressions that hide or disable {} read one another in a cycle ({} → `{}`), so the form could \
                 never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` \
                 can't read the field itself, nor a field whose own expressions read it",
                names(fields, ", "),
                names(fields, " → "),
                fields[0]
            ),
            Self::InvalidRegex { field, pattern, error } => {
                write!(f, "`{}` has an invalid regex `{pattern}`: {error}", field[0])
            }
            Self::MinorUnitsWithoutCurrency { field } => write!(
                f,
                "`{}` has `minor_units()` without a currency, whose digits the amount needs: call `money(..)` too",
                field[0]
            ),
            Self::MissingCurrency { field, currency } => write!(
                f,
                "`{}` takes the currency of its amount from `{currency}`, which no field of the form writes: add a \
                 field of that column, or read one of the form around an item with `outer_field`",
                field[0]
            ),
            Self::BoundInAnyCurrency { field } => write!(
                f,
                "`{}` bounds an amount in minor units whose currency another field holds, and 1000 is 10.00 in US \
                 dollars and 1,000 in yen: keep a bound of zero alone, and check any other in a rule",
                field[0]
            ),
            Self::UnlabelledSearchResults(field) => write!(
                f,
                "`{}` finds its options with `search_results_with` and labels none of its values: add \
                 `option_label_with(..)`, which labels the record's values and checks a save's",
                field[0]
            ),
            Self::MissingFileNames { field, names } => write!(
                f,
                "`{}` keeps its files' names in `{names}`, which no field of the form writes: add \
                 `Hidden::new(..)` of that column beside it",
                field[0]
            ),
            Self::OuterField { field, name, problem } => write!(
                f,
                "`{}` reads `{name}` with `outer_field`, but {problem}: read a field of the form that holds the \
                 item's list, and call `outer()` once for each form further out",
                field[0]
            ),
            Self::DistinctOutsideList { field } => write!(
                f,
                "`{}` is `distinct()`, which only a list checks across its items: a field outside any repeater or \
                 builder holds one value, so drop the setter, or use `unique` for a column",
                field[0]
            ),
            Self::UntranslatableColumn { field } => write!(
                f,
                "`{}` is `translatable()`, which keeps a value for each content locale in a JSON column: make its \
                 column a `Json<Value>`, or drop the setter",
                field[0]
            ),
            Self::UntranslatedColumn { field } => write!(
                f,
                "`{}` writes text to a JSON column, which keeps a value for each content locale: mark it \
                 `translatable()`",
                field[0]
            ),
            Self::UniqueTranslations { field } => write!(
                f,
                "`{}` is translatable, and `unique()` can't compare a value across its locales: drop it, and check \
                 the locale that must be unique with a `rule` over its JSON path",
                field[0]
            ),
            Self::UnmatchedOption { field, detail, value } => write!(
                f,
                "`{}` gives {detail} to `{value}`, which none of its options holds: add the option, or drop the value",
                field[0]
            ),
            Self::UnknownCode { field, code, standard } => {
                write!(f, "`{}` offers `{code}`, which isn't {standard}", field[0])
            }
            Self::UnofferedCountry { field, country } => write!(
                f,
                "`{}` has the default country `{country}`, which `only` leaves out: add it to `only`, or pick another",
                field[0]
            ),
            Self::NoCountries { field } => {
                write!(
                    f,
                    "`{}` takes no country's numbers: name one in `only`, or drop it",
                    field[0]
                )
            }
            Self::UnofferedDefault { field, value } => write!(
                f,
                "`{}` starts with `{value}`, which is none of the options that it can choose: add the option, or \
                 start with another",
                field[0]
            ),
            Self::HiddenButtonLabel { field, value } => write!(
                f,
                "`{}` hides its buttons' labels, and its option `{value}` has no icon or no tooltip to show instead: \
                 give it both with `icons` and `tooltips`",
                field[0]
            ),
            Self::EmptySlider { field, min, max } => write!(
                f,
                "`{}` slides from {min} to {max}: set a `min_value` below its `max_value`",
                field[0]
            ),
            Self::NoOptions { field, sources } => {
                write!(
                    f,
                    "`{}` names no source of options: give it one with {sources}",
                    field[0]
                )
            }
        }
    }
}

impl Error for SchemaError {}
