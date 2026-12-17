use std::marker::PhantomData;

use schemars::Schema;
use serde_json::{Map, Value};

use crate::form::json_schema::{one_of, schema};
use crate::form::translatable;
use crate::model_column::{LocaleMap, ModelColumn};
use crate::schema;
use crate::table::{Constraint, Filter, FilterSpec, FilterValue, TableFilter, filter};

/// Lists the records whose translatable column has no value in the content locale that the user
/// picks from the panel's: the locale absent from the column's map, or its value blank, which is
/// what a translator works from. It is a select of the content locales, named after the column, as
/// `filter[summary]=vi`.
///
/// ```ignore
/// UntranslatedFilter::new(Product::summary).label("Not translated into")
/// ```
pub struct UntranslatedFilter<M> {
    spec: UntranslatedFilterSpec,
    model: PhantomData<fn() -> M>,
}

struct UntranslatedFilterSpec {
    filter: Filter,
}

impl<M> std::fmt::Debug for UntranslatedFilter<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("UntranslatedFilter").finish_non_exhaustive()
    }
}

impl<M> UntranslatedFilter<M> {
    /// The filter of the records without a value of `column`, a translatable JSON column, in a
    /// content locale.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: LocaleMap,
    {
        Self {
            spec: UntranslatedFilterSpec {
                filter: Filter::new(column.name()),
            },
            model: PhantomData,
        }
    }
}

filter!(UntranslatedFilter);

impl FilterSpec for UntranslatedFilterSpec {
    fn to_schema(&self) -> schema::Filter {
        let options: Map<String, Value> = translatable::current()
            .into_iter()
            .flat_map(|locales| locales.available)
            .map(|locale| (locale.code, Value::String(locale.label)))
            .collect();
        schema::SelectFilter {
            filter: self.filter.base(),
            options: Some(options),
            ..schema::SelectFilter::default()
        }
        .into()
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// A content locale of the panel keeps the records without a value in it, and any other value
    /// is ignored.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let column = self.filter.column()?;
        let asked = value.as_str()?;
        let locale = translatable::codes()
            .into_iter()
            .find(|code| code.eq_ignore_ascii_case(asked))?;
        Some(Constraint::Untranslated(column, locale))
    }

    /// One of the content locales, by its code, as the request's panel names them.
    fn json_schema(&self) -> Schema {
        match translatable::current() {
            Some(locales) => one_of(
                locales
                    .available
                    .into_iter()
                    .map(|locale| (Value::String(locale.code), locale.label)),
            ),
            None => schema(serde_json::json!({ "type": "string" })),
        }
    }
}

impl<M: 'static> TableFilter<M> for UntranslatedFilter<M> {
    fn into_spec(self: Box<Self>) -> Box<dyn FilterSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn outside_a_panels_request_it_offers_no_locale_and_keeps_every_record() {
        let filter = UntranslatedFilter::<Post>::new(Post::HEADLINE).label("Not translated into");
        assert_eq!(
            serde_json::to_value(filter.spec.to_schema()).unwrap(),
            json!({
                "component": "SelectFilter",
                "name": "headline",
                "label": "Not translated into",
                "options": {},
            })
        );
        assert_eq!(filter.spec.constraint(&"vi".into()), None);
    }
}
