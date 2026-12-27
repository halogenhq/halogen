use std::fmt;

use super::engine::model::ModelFacts;
use super::{Resource, Revisions};
use crate::PanelUser;
use crate::http::routes::is_record_segment;
use crate::i18n::Label;
use crate::macro_support::{read_model, table_problems};
use crate::model_column::{HasQuery, RelationKey, label_for};
use crate::panel::AnyPanel;
use crate::schema::{Icon, SubNavigationItem, names};
use crate::table::callback::{Argument, QueryClosure};
use crate::table::{Table, TableSpec};

/// The segment under a resource's path that its lenses' paths go through.
pub(crate) const LENSES: &str = "lenses";

pub(crate) fn lens_path(slug: &str, name: &str) -> String {
    format!("{slug}/{LENSES}/{name}")
}

/// The sub-navigation's items of the lenses of `resource`, of which the one at the path `active` is the
/// page shown.
pub(crate) fn lens_items<U: PanelUser>(
    panel: &AnyPanel<U>,
    resource: &dyn Resource<U>,
    active: Option<&str>,
) -> impl Iterator<Item = SubNavigationItem> {
    let slug = resource.identity().slug();
    resource.navigation().lenses().iter().map(move |lens| {
        let path = lens_path(slug, lens.name);
        SubNavigationItem {
            label: lens.label(),
            icon: lens.icon,
            url: panel.link(&format!("/{path}")),
            is_active: active == Some(&*path),
        }
    })
}

/// Another list of a resource's records at `{resource}/lenses/{name}`, with a table and a query of its
/// own, as Nova's lenses are. A resource's
/// [`lenses`](crate::ResourceHooks::lenses) gives them, and its list's sub-navigation links to each:
///
/// ```ignore
/// fn lenses() -> Vec<Lens<Product>> {
///     vec![
///         Lens::new("low-stock")
///             .table(|table| {
///                 table
///                     .columns((TextColumn::new(Product::name), TextColumn::new(Product::stock).sortable()))
///                     .default_sort(Product::stock, SortDirection::Asc)
///             })
///             .scope(|query| query.filter(Product::stock.lt(10))),
///     ]
/// }
/// ```
///
/// Everything but the table and its query stays the resource's: whoever may list its records opens its
/// lenses, a lens reads the records that the resource's `query` and the tenant let its user reach, and
/// each record's actions and pages are the resource's, under its policy. A lens shows none of the
/// list's widgets.
pub struct Lens<M> {
    name: &'static str,
    label: Option<Label>,
    icon: Option<Icon>,
    table: Option<BuildTable<M>>,
    query: Option<QueryClosure>,
}

type BuildTable<M> = Box<dyn FnOnce(Table<M>) -> Table<M>>;

impl<M> fmt::Debug for Lens<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Lens")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<M> Lens<M> {
    /// The lens at `{resource}/lenses/{name}`, whose name is in kebab case. Its label defaults to the
    /// name, as in "Low stock".
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            label: None,
            icon: None,
            table: None,
            query: None,
        }
    }

    /// The lens's name in the sub-navigation and over its table.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The icon of the lens's item in the sub-navigation.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The lens's table, which `build` gives its columns, filters, sorts and everything else that a
    /// resource's own table takes but `reorderable`. The form's fields write its editable columns.
    pub fn table(mut self, build: impl FnOnce(Table<M>) -> Table<M> + 'static) -> Self {
        self.table = Some(Box::new(build));
        self
    }
}

impl<M: HasQuery> Lens<M> {
    /// Keeps the records that `scope` keeps of those that the panel's user reaches through the
    /// resource, as in `scope(|query| query.filter(Product::stock.lt(10)))`. Everything that the list
    /// reads starts from it: its rows, tabs, summaries, selections and exports. Give the order to the
    /// table's `default_sort` or `default_sort_by`.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(M::Query) -> M::Query + Send + Sync + 'static,
    {
        self.query = Some(QueryClosure::scope(scope).after(self.query.take()));
        self
    }

    /// Keeps the records that `query` keeps for the panel's user, as [`scope`](Self::scope) does for
    /// everyone, as in `query_with(|query, user: &User| query.filter(Order::user_id.eq(user.id)))`.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, query: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(M::Query, &U) -> M::Query + Send + Sync + 'static,
    {
        let closure = QueryClosure::new(move |builder: M::Query, user: &U, _: &Argument| query(builder, user));
        self.query = Some(closure.after(self.query.take()));
        self
    }
}

/// What the panel reads of a resource's [`Lens`].
#[derive(Debug)]
pub struct LensSpec {
    name: &'static str,
    label: Option<Label>,
    icon: Option<Icon>,
    pub(crate) table: TableSpec,
    // Of the schema of its pages, whose table is its own.
    pub(crate) revisions: Revisions,
}

impl LensSpec {
    /// The lens's name in its path.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The lens's name as its page shows it.
    pub fn label(&self) -> String {
        match &self.label {
            Some(label) => label.text(),
            None => label_for(&self.name.replace('-', "_")),
        }
    }

    /// The icon of the lens's item in the sub-navigation.
    pub fn icon(&self) -> Option<Icon> {
        self.icon
    }

    /// Its table, which only its own records reach.
    pub fn table(&self) -> &TableSpec {
        &self.table
    }

    /// The lens in a problem of `resource`.
    pub fn owner(&self, resource: &str) -> String {
        format!("{resource}'s `{}` lens", self.name)
    }
}

/// The lenses that `resource` declares over `model`, with what keeps them from booting in `problems`:
/// `relation_keys` names the relation columns of their tables, and `relation_filters` the relations that
/// their filters may name, as for the resource's own table.
pub fn build_lenses<M: 'static, U: 'static>(
    resource: &str,
    lenses: Vec<Lens<M>>,
    relation_keys: &[RelationKey],
    model: &ModelFacts,
    relation_filters: &[&str],
    problems: &mut Vec<String>,
) -> Vec<LensSpec> {
    let mut built: Vec<LensSpec> = Vec::with_capacity(lenses.len());
    for lens in lenses {
        let mut table = Table::with_relation_keys(relation_keys.iter().cloned());
        if let Some(build) = lens.table {
            table = build(table);
        }
        let mut table = TableSpec::from(table);
        table.lens_query = lens.query.map(|query| (lens.name, query));
        read_model(&mut table, model);
        let spec = LensSpec {
            name: lens.name,
            label: lens.label,
            icon: lens.icon,
            table,
            revisions: Revisions::default(),
        };
        let owner = spec.owner(resource);
        problems.extend(name_problem(&owner, &spec, &built));
        if spec.table.iter_columns().next().is_none() {
            problems.push(format!("{owner} has no columns: give it some in its `table`"));
        }
        if spec.table.is_reorderable() {
            problems.push(format!(
                "{owner} can't reorder its records, which are some of those that the order holds: reorder them in the \
                 resource's own `table()`, and remove the lens's `reorderable`"
            ));
        }
        if spec.table.has_tree() {
            problems.push(format!(
                "{owner} can't show a tree, which needs every record of the resource: show it in the resource's own \
                 `table()`, and remove the lens's `tree(..)`"
            ));
        }
        if spec.label().trim().is_empty() {
            problems.push(format!("{owner} has an empty label: give it one"));
        }
        problems.extend(spec.table.callback_problems::<U>(&owner));
        problems.extend(table_problems(&owner, &spec.table, model, relation_filters, false));
        built.push(spec);
    }
    built
}

fn name_problem(owner: &str, lens: &LensSpec, others: &[LensSpec]) -> Option<String> {
    let name = lens.name;
    if !names::is_kebab(name) {
        return Some(format!(
            "{owner}'s name isn't in kebab case, lowercase ASCII letters and digits joined by dashes: give it one that is"
        ));
    }
    if is_record_segment(name) {
        return Some(format!(
            "{owner} has the name of one of a record's own routes, which would shadow it: give it another"
        ));
    }
    others
        .iter()
        .any(|other| other.name == name)
        .then(|| format!("{owner} is declared twice: give each its own name"))
}

#[cfg(test)]
mod tests {
    use super::super::engine::fixtures::{Article, articles};
    use super::*;
    use crate::table::TextColumn;

    fn lens(name: &'static str) -> Lens<Article> {
        Lens::new(name).table(|table| table.columns((TextColumn::new(Article::title),)))
    }

    fn built(lenses: Vec<Lens<Article>>) -> (Vec<LensSpec>, Vec<String>) {
        let mut problems = Vec::new();
        let built = build_lenses::<_, String>("Articles", lenses, &[], &articles(), &[], &mut problems);
        (built, problems)
    }

    #[test]
    fn a_lens_is_named_by_its_name_unless_it_has_a_label() {
        let (lenses, problems) = built(vec![lens("low-stock"), lens("top").label("Top writers")]);
        assert!(problems.is_empty(), "{problems:?}");
        let labels: Vec<String> = lenses.iter().map(LensSpec::label).collect();
        assert_eq!(labels, ["Low stock", "Top writers"]);
    }

    #[test]
    fn a_lens_that_no_path_reaches_is_a_problem() {
        let (_, problems) = built(vec![lens("Top_Writers"), lens("edit"), lens("top"), lens("top")]);
        assert_eq!(
            problems,
            [
                "Articles's `Top_Writers` lens's name isn't in kebab case, lowercase ASCII letters and digits joined by \
                 dashes: give it one that is",
                "Articles's `edit` lens has the name of one of a record's own routes, which would shadow it: give it \
                 another",
                "Articles's `top` lens is declared twice: give each its own name",
            ]
        );
    }

    #[test]
    fn a_lens_shows_columns_under_a_label() {
        let (_, problems) = built(vec![Lens::new("bare"), lens("blank").label(" ")]);
        assert_eq!(
            problems,
            [
                "Articles's `bare` lens has no columns: give it some in its `table`",
                "Articles's `blank` lens has an empty label: give it one",
            ]
        );
    }
}
