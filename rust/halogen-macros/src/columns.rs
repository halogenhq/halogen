use proc_macro2::Span;
use quote::format_ident;
use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, Ident, ItemFn, Path};

/// What `form()` or `table()` binds its components to, read from the calls that take a column of
/// the model first, such as `TextInput::new(Post::title)` or
/// `Select::relationship(Post::user_id, User::name)`. Layouts are searched too, since they hold
/// their fields in the same expression. A `TextEntry::new(Post::created_at)` binds no column: it
/// writes nothing, and the form gives the page its value.
pub(crate) struct BoundColumns {
    /// The columns, in order and without repeats.
    pub columns: Vec<Ident>,
    /// The relationships, one per foreign key column.
    pub relationships: Vec<Relationship>,
    /// The `#[belongs_to_many]` relationships, one per relation, whose fields write no column.
    pub many: Vec<ManyRelationship>,
    /// The relationship filters, as in `SelectFilter::relationship(Post::user, User::name)`, one
    /// per relation, each keyed by its relation rather than by a column.
    pub filters: Vec<Relationship>,
    /// Whether a `Select::tree(..)` chooses a parent, whose write checks the tree's records.
    pub has_tree: bool,
}

/// A `belongs_to_many(Post::tags, Tag::name)` call.
pub(crate) struct ManyRelationship {
    /// The relation, which names the field: `tags`.
    pub relation: Ident,
    /// The related model: `Tag`.
    pub related: Path,
}

/// A `relationship(Post::user_id, User::name)` call, or a filter's
/// `relationship(Post::user, User::name)`.
pub(crate) struct Relationship {
    /// The foreign key column, `user_id`, or a filter's relation, `user`.
    pub key: Ident,
    /// The related model: `User`.
    pub related: Path,
}

pub(crate) fn bound_columns(model: &Path, form: &syn::ImplItemFn) -> BoundColumns {
    let mut finder = Finder::new(model);
    finder.visit_block(&form.block);
    finder.found
}

/// What `table()` passes to `columns(..)`: what the list page shows. A filter binds a column too,
/// but the page receives no value of it.
pub(crate) struct ShownColumns {
    /// The model's columns, in order and without repeats, with those that a column shows as its
    /// description, as in `TextColumn::new(Post::title).description(Post::body)`.
    pub columns: Vec<Ident>,
    /// The relation columns, in order and without repeats, with the related records' columns that
    /// title a group, as in `Group::relationship(Post::category, Category::name)`.
    pub relations: Vec<RelationColumn>,
}

/// A relation column, such as `TextColumn::relationship(Post::user, User::name)` or
/// `TextColumn::count(Post::comments)`.
pub(crate) struct RelationColumn {
    /// The relation: `user`.
    pub relation: Ident,
    pub value: RelationValue,
}

/// What a relation column shows of the records that its relation relates.
pub(crate) enum RelationValue {
    /// `relationship(Post::user, User::name)`: a column of the related record.
    Column(RelatedColumn),
    /// `count(Post::comments)`.
    Count,
    /// `exists(Post::comments)`.
    Exists,
    /// `sum(Post::comments, Comment::votes)`.
    Sum(RelatedColumn),
    /// `avg(Post::comments, Comment::rating)`.
    Avg(RelatedColumn),
}

/// A column of the related model, as in `User::name`.
pub(crate) struct RelatedColumn {
    /// The related model: `User`.
    pub model: Path,
    /// The column: `name`.
    pub column: Ident,
}

impl RelationValue {
    /// The name of this value of `relation`, as laravel-rust names aggregates: `user__name`,
    /// `comments_count`, `comments_exists`, `comments_sum_votes` or `comments_avg_rating`.
    pub(crate) fn key(&self, relation: &Ident) -> String {
        let relation = relation.unraw();
        match self {
            Self::Column(related) => format!("{relation}__{}", related.column.unraw()),
            Self::Count => format!("{relation}_count"),
            Self::Exists => format!("{relation}_exists"),
            Self::Sum(related) => format!("{relation}_sum_{}", related.column.unraw()),
            Self::Avg(related) => format!("{relation}_avg_{}", related.column.unraw()),
        }
    }
}

impl RelationColumn {
    /// The column's name, which its row field holds.
    pub(crate) fn key(&self) -> String {
        self.value.key(&self.relation)
    }

    /// The row field that holds the column's value.
    pub(crate) fn ident(&self) -> Ident {
        format_ident!("{}", self.key(), span = self.relation.span())
    }

    pub(crate) fn span(&self) -> Span {
        self.relation.span()
    }
}

pub(crate) fn shown_columns(model: &Path, table: &syn::ImplItemFn) -> ShownColumns {
    let mut shown = Shown {
        model,
        shown: ShownColumns {
            columns: Vec::new(),
            relations: Vec::new(),
        },
    };
    shown.visit_block(&table.block);
    shown.shown
}

/// A relation that `infolist()` shows through a relationship or an aggregate entry: `user` in
/// `TextEntry::relationship(Post::user, User::name)`, `comments` in
/// `RepeatableEntry::relationship(Post::comments)`, or `meetups` in
/// `TextEntry::count(Venue::meetups)`.
pub(crate) struct EntryRelation {
    pub relation: Ident,
    /// What a text entry shows of the relation: the related model's column, or an aggregate of the
    /// related records. None for the records that a repeatable entry repeats its entries for.
    pub value: Option<RelationValue>,
}

impl EntryRelation {
    /// The name of the entry's value, as a relation column's: `user__name`, `meetups_count`, or
    /// `comments`.
    pub(crate) fn key(&self) -> String {
        match &self.value {
            Some(value) => value.key(&self.relation),
            None => self.relation.unraw().to_string(),
        }
    }

    /// Whether the entry shows an aggregate of the related records, which the View page's query
    /// computes, rather than the records that it loads.
    pub(crate) fn is_aggregate(&self) -> bool {
        !matches!(self.value, None | Some(RelationValue::Column(_)))
    }
}

/// The relationship and aggregate entries of `infolist()`, in order and without repeats. An entry of a repeatable
/// entry's items, whose relation is the related model's, isn't one.
pub(crate) fn entry_relations(model: &Path, infolist: &syn::ImplItemFn) -> Vec<EntryRelation> {
    let mut entries = EntryRelations {
        finder: Finder::new(model),
        found: Vec::new(),
    };
    entries.visit_block(&infolist.block);
    entries.found
}

struct EntryRelations<'a> {
    finder: Finder<'a>,
    found: Vec<EntryRelation>,
}

impl<'ast> Visit<'ast> for EntryRelations<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(entry) = self.entry_relation(call)
            && !self.found.iter().any(|known| known.key() == entry.key())
        {
            self.found.push(entry);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

impl EntryRelations<'_> {
    /// The relation of the entry that `call` builds, when it is a relationship or an aggregate entry
    /// over one of the model's relations.
    fn entry_relation(&self, call: &ExprCall) -> Option<EntryRelation> {
        let Expr::Path(function) = &*call.func else {
            return None;
        };
        let [.., component, constructor] = function.path.segments.iter().collect::<Vec<_>>()[..] else {
            return None;
        };
        if !component.ident.to_string().ends_with("Entry") {
            return None;
        }
        let related = || related_column(call.args.iter().nth(1)).map(|(model, column)| RelatedColumn { model, column });
        let value = match constructor.ident.to_string().as_str() {
            "relationship" => related().map(RelationValue::Column),
            "count" => Some(RelationValue::Count),
            "exists" => Some(RelationValue::Exists),
            "sum" => Some(RelationValue::Sum(related()?)),
            "avg" => Some(RelationValue::Avg(related()?)),
            _ => return None,
        };
        let relation = self.finder.column(call.args.first())?.clone();
        Some(EntryRelation { relation, value })
    }
}

struct Finder<'a> {
    model: &'a Ident,
    found: BoundColumns,
}

impl<'a> Finder<'a> {
    fn new(model: &'a Path) -> Self {
        Self {
            model: &model.segments.last().expect("a path has a segment").ident,
            found: BoundColumns {
                columns: Vec::new(),
                relationships: Vec::new(),
                many: Vec::new(),
                filters: Vec::new(),
                has_tree: false,
            },
        }
    }

    /// The column that `argument` names, when it is a column of the model, as in `Post::title`.
    fn column<'e>(&self, argument: Option<&'e Expr>) -> Option<&'e Ident> {
        let Some(Expr::Path(argument)) = argument else {
            return None;
        };
        match argument.path.segments.iter().collect::<Vec<_>>()[..] {
            [.., model, column] if model.ident == *self.model => Some(&column.ident),
            _ => None,
        }
    }

    /// The relation column that `call` builds, as in `TextColumn::count(Post::comments)`, when its
    /// relation is one of the model's.
    fn relation_column(&self, call: &ExprCall) -> Option<RelationColumn> {
        let constructor = relation_constructor(call)?;
        let relation = self.column(call.args.first())?.clone();
        let related = || related_column(call.args.iter().nth(1)).map(|(model, column)| RelatedColumn { model, column });
        let value = match constructor.as_str() {
            "relationship" => RelationValue::Column(related()?),
            "count" => RelationValue::Count,
            "exists" => RelationValue::Exists,
            "sum" => RelationValue::Sum(related()?),
            _ => RelationValue::Avg(related()?),
        };
        Some(RelationColumn { relation, value })
    }
}

/// The constructor that `call` builds a relation column with, as `count` in
/// `TextColumn::count(Post::comments)`. A `SelectColumn::relationship` writes its first argument,
/// a foreign key column, so it is a column of the model as `Select::relationship` is.
fn relation_constructor(call: &ExprCall) -> Option<String> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    match function.path.segments.iter().collect::<Vec<_>>()[..] {
        [.., component, constructor]
            if component.ident.to_string().ends_with("Column")
                && component.ident != "SelectColumn"
                && ["relationship", "count", "exists", "sum", "avg"]
                    .contains(&constructor.ident.to_string().as_str()) =>
        {
            Some(constructor.ident.to_string())
        }
        _ => None,
    }
}

/// Whether `call` builds a group by a related record, as in `Group::relationship(Post::category, Category::name)`.
fn is_group_relationship(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor] if component.ident == "Group" && constructor.ident == "relationship"
    )
}

/// Whether `call` builds a relationship filter, as in `SelectFilter::relationship(Post::user, User::name)`.
fn is_filter_relationship(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor]
            if component.ident.to_string().ends_with("Filter") && constructor.ident == "relationship"
    )
}

/// Whether `call` builds a query builder's relationship constraint, as in
/// `RelationshipConstraint::new(Post::comments)`, whose argument is a relation.
pub(crate) fn is_relationship_constraint(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor] if component.ident == "RelationshipConstraint" && constructor.ident == "new"
    )
}

/// The related model and its column that `argument` names, as `User` and `name` in `User::name`.
fn related_column(argument: Option<&Expr>) -> Option<(Path, Ident)> {
    let Some(Expr::Path(column)) = argument else {
        return None;
    };
    let mut related = column.path.clone();
    let title = related.segments.pop()?.into_value().ident;
    related.segments.pop_punct();
    (!related.segments.is_empty()).then_some((related, title))
}

/// Whether `call` builds an entry, such as `TextEntry::new(Post::created_at)`.
fn is_entry(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, _] if component.ident.to_string().ends_with("Entry")
    )
}

/// Whether `call` builds a date range, as `DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)` does.
fn is_date_range(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor] if component.ident == "DateRangePicker" && constructor.ident == "new"
    )
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        // An entry holds no field, so its arguments, such as a state's closure, bind no column, and a
        // relation column's, a group's by a related record and a query builder's relationship
        // constraint's arguments are relations.
        if is_entry(call)
            || relation_constructor(call).is_some()
            || is_group_relationship(call)
            || is_relationship_constraint(call)
        {
            return;
        }
        // A has-many repeater's first argument is a relation, whose records it writes rather than a
        // column, which `#[halogen::resource]` reads on its own.
        if is_has_many(call) {
            return;
        }
        // A `#[belongs_to_many]` field's first argument is a relation, which links records through
        // the join table rather than writing a column.
        let is_many = matches!(
            &*call.func,
            Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "belongs_to_many")
        );
        if is_many {
            if let (Some(relation), Some((related, _))) =
                (self.column(call.args.first()), related_column(call.args.iter().nth(1)))
                && !self.found.many.iter().any(|many| many.relation == *relation)
            {
                self.found.many.push(ManyRelationship {
                    relation: relation.clone(),
                    related,
                });
            }
            return;
        }
        // A relationship filter's first argument is a relation too, which it constrains through.
        if is_filter_relationship(call) {
            if let (Some(relation), Some((related, _))) =
                (self.column(call.args.first()), related_column(call.args.iter().nth(1)))
                && !self.found.filters.iter().any(|filter| filter.key == *relation)
            {
                self.found.filters.push(Relationship {
                    key: relation.clone(),
                    related,
                });
            }
            return;
        }
        if let Some(column) = self.column(call.args.first()) {
            if !self.found.columns.contains(column) {
                self.found.columns.push(column.clone());
            }
            // `Select::tree` chooses a related record as `Select::relationship` does.
            let is_tree = matches!(
                &*call.func,
                Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "tree")
            );
            self.found.has_tree |= is_tree;
            let is_relationship = is_tree
                || matches!(
                    &*call.func,
                    Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "relationship")
                );
            if is_relationship
                && let Some((related, _)) = related_column(call.args.iter().nth(1))
                && !self
                    .found
                    .relationships
                    .iter()
                    .any(|relationship| relationship.key == *column)
            {
                self.found.relationships.push(Relationship {
                    key: column.clone(),
                    related,
                });
            }
        }
        // A date range writes its end to the column of its second argument.
        if is_date_range(call)
            && let Some(end) = self.column(call.args.iter().nth(1))
            && !self.found.columns.contains(end)
        {
            self.found.columns.push(end.clone());
        }
        visit::visit_expr_call(self, call);
    }

    // The item form of a has-many repeater binds the related model's columns.
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if !chain_root(call).is_some_and(is_has_many) {
            visit::visit_expr_method_call(self, call);
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// Whether `call` builds a has-many repeater, as in `Repeater::has_many(Post::comments)`.
pub(crate) fn is_has_many(call: &ExprCall) -> bool {
    matches!(
        &*call.func,
        Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "has_many")
    )
}

/// The items of `list`, a tuple or an array, or `list` itself when it is neither.
pub(crate) fn list_items(list: &Expr) -> Vec<&Expr> {
    match list {
        Expr::Tuple(tuple) => tuple.elems.iter().collect(),
        Expr::Array(array) => array.elems.iter().collect(),
        item => vec![item],
    }
}

/// The call that a chain of method calls starts with, as `Repeater::has_many(Post::comments)` in
/// `Repeater::has_many(Post::comments).schema(..).order_column(..)`.
pub(crate) fn chain_root(call: &ExprMethodCall) -> Option<&ExprCall> {
    let mut receiver = &*call.receiver;
    loop {
        match receiver {
            Expr::MethodCall(call) => receiver = &call.receiver,
            Expr::Call(call) => return Some(call),
            _ => return None,
        }
    }
}

struct Shown<'a> {
    model: &'a Path,
    shown: ShownColumns,
}

impl<'ast> Visit<'ast> for Shown<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        // A columns layout and a column group add their columns as `columns` does.
        if call.method == "columns" || call.method == "columns_layout" || call.method == "column_group" {
            let mut finder = Finder::new(self.model);
            let mut relations = Relations {
                finder: Finder::new(self.model),
                found: Vec::new(),
            };
            let mut descriptions = Descriptions(Finder::new(self.model));
            for argument in &call.args {
                finder.visit_expr(argument);
                relations.visit_expr(argument);
                descriptions.visit_expr(argument);
            }
            finder.found.columns.extend(descriptions.0.found.columns);
            for column in finder.found.columns {
                if !self.shown.columns.contains(&column) {
                    self.shown.columns.push(column);
                }
            }
            self.push_relations(relations.found);
        }
        // A related record's column that the search looks in, as `(Post::user, User::email)` in
        // `searchable((Post::slug, (Post::user, User::email)))`, is searched as a relationship
        // column is.
        if call.method == "searchable"
            && let Some(list) = call.args.first()
        {
            let finder = Finder::new(self.model);
            let searched = list_items(list)
                .into_iter()
                .filter_map(|item| match item {
                    Expr::Tuple(pair) if pair.elems.len() == 2 => Some(pair),
                    _ => None,
                })
                .filter_map(|pair| {
                    let relation = finder.column(pair.elems.first())?.clone();
                    let (model, column) = related_column(pair.elems.iter().nth(1))?;
                    Some(RelationColumn {
                        relation,
                        value: RelationValue::Column(RelatedColumn { model, column }),
                    })
                })
                .collect();
            self.push_relations(searched);
        }
        // A group by a related record reads its related record as a relationship column does.
        if call.method == "groups" || call.method == "default_group" {
            let mut groups = GroupRelations {
                finder: Finder::new(self.model),
                found: Vec::new(),
            };
            for argument in &call.args {
                groups.visit_expr(argument);
            }
            self.push_relations(groups.found);
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

impl Shown<'_> {
    fn push_relations(&mut self, relations: Vec<RelationColumn>) {
        for relation in relations {
            if !self.shown.relations.iter().any(|known| known.key() == relation.key()) {
                self.shown.relations.push(relation);
            }
        }
    }
}

/// The groups by a related record of a `groups(..)` or `default_group(..)` call's arguments, as
/// relationship columns.
struct GroupRelations<'a> {
    finder: Finder<'a>,
    found: Vec<RelationColumn>,
}

impl<'ast> Visit<'ast> for GroupRelations<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if is_group_relationship(call)
            && let Some(relation) = self.finder.column(call.args.first())
            && let Some((model, column)) = related_column(call.args.iter().nth(1))
        {
            self.found.push(RelationColumn {
                relation: relation.clone(),
                value: RelationValue::Column(RelatedColumn { model, column }),
            });
            return;
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// The columns that the `description(..)` calls of a `columns(..)` call's arguments show.
struct Descriptions<'a>(Finder<'a>);

impl<'ast> Visit<'ast> for Descriptions<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "description"
            && let Some(column) = self.0.column(call.args.first())
            && !self.0.found.columns.contains(column)
        {
            self.0.found.columns.push(column.clone());
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// The relation columns of a `columns(..)` call's arguments.
struct Relations<'a> {
    finder: Finder<'a>,
    found: Vec<RelationColumn>,
}

impl<'ast> Visit<'ast> for Relations<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        match self.finder.relation_column(call) {
            Some(relation) => self.found.push(relation),
            None => visit::visit_expr_call(self, call),
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_related_records_column_that_the_search_looks_in_is_a_relationship_column() {
        let model: Path = syn::parse_quote!(Meetup);
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Meetup>) -> Table<Meetup> {
                table
                    .columns((TextColumn::new(Meetup::title).searchable(),))
                    .searchable((Meetup::id, (Meetup::venue, Venue::city)))
                    .searchable([(Meetup::host, User::email)])
            }
        );
        let shown = shown_columns(&model, &table);
        let keys: Vec<String> = shown.relations.iter().map(RelationColumn::key).collect();
        assert_eq!(keys, ["host__email", "venue__city"]);
        assert_eq!(shown.columns, ["title"]);
    }

    #[test]
    fn a_relationship_select_column_shows_its_foreign_key_rather_than_a_relation() {
        let model: Path = syn::parse_quote!(Post);
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Post>) -> Table<Post> {
                table.columns((
                    SelectColumn::relationship(Post::category_id, Category::name).searchable_options(),
                    TextColumn::relationship(Post::user, User::name),
                ))
            }
        );
        let shown = shown_columns(&model, &table);
        assert_eq!(shown.columns, ["category_id"]);
        let keys: Vec<String> = shown.relations.iter().map(RelationColumn::key).collect();
        assert_eq!(keys, ["user__name"]);
        let bound = bound_columns(&model, &table);
        assert_eq!(bound.columns, ["category_id"]);
    }

    #[test]
    fn a_group_by_a_related_record_reads_its_relation_as_a_relationship_column() {
        let model: Path = syn::parse_quote!(Post);
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Post>) -> Table<Post> {
                table
                    .columns((TextColumn::relationship(Post::user, User::name),))
                    .groups((
                        Group::new(Post::stage),
                        Group::relationship(Post::category, Category::name),
                        Group::relationship(Post::user, User::name),
                    ))
            }
        );
        let shown = shown_columns(&model, &table);
        let keys: Vec<String> = shown.relations.iter().map(RelationColumn::key).collect();
        assert_eq!(keys, ["category__name", "user__name"]);
        assert!(shown.columns.is_empty());
    }
}
