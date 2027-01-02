use proc_macro2::Span;
use quote::format_ident;
use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, Ident, ItemFn, Path};

// Layouts are searched too, since they hold their fields in the same expression.
pub(crate) struct BoundColumns {
    pub columns: Vec<Ident>,
    pub relationships: Vec<Relationship>,
    pub many: Vec<ManyRelationship>,
    pub filters: Vec<Relationship>,
    pub has_tree: bool,
}

pub(crate) struct ManyRelationship {
    pub relation: Ident,
    pub related: Path,
}

pub(crate) struct Relationship {
    pub key: Ident,
    pub related: Path,
}

pub(crate) fn bound_columns(model: &Path, form: &syn::ImplItemFn) -> BoundColumns {
    let mut finder = Finder::new(model);
    finder.visit_block(&form.block);
    finder.found
}

pub(crate) struct ShownColumns {
    pub columns: Vec<Ident>,
    pub relations: Vec<RelationColumn>,
}

pub(crate) struct RelationColumn {
    pub relation: Ident,
    pub value: RelationValue,
}

pub(crate) enum RelationValue {
    Column(RelatedColumn),
    Count,
    Exists,
    Sum(RelatedColumn),
    Avg(RelatedColumn),
    Max(RelatedColumn),
    Min(RelatedColumn),
    Trend(RelatedColumn),
}

pub(crate) struct RelatedColumn {
    pub model: Path,
    pub column: Ident,
}

impl RelationValue {
    pub(crate) fn key(&self, relation: &Ident) -> String {
        let relation = relation.unraw();
        match self {
            Self::Column(related) => format!("{relation}__{}", related.column.unraw()),
            Self::Count => format!("{relation}_count"),
            Self::Exists => format!("{relation}_exists"),
            Self::Sum(related) => format!("{relation}_sum_{}", related.column.unraw()),
            Self::Avg(related) => format!("{relation}_avg_{}", related.column.unraw()),
            Self::Max(related) => format!("{relation}_max_{}", related.column.unraw()),
            Self::Min(related) => format!("{relation}_min_{}", related.column.unraw()),
            Self::Trend(related) => format!("{relation}_trend_{}", related.column.unraw()),
        }
    }
}

impl RelationColumn {
    pub(crate) fn key(&self) -> String {
        self.value.key(&self.relation)
    }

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

pub(crate) struct EntryRelation {
    pub relation: Ident,
    pub value: Option<RelationValue>,
}

impl EntryRelation {
    pub(crate) fn key(&self) -> String {
        match &self.value {
            Some(value) => value.key(&self.relation),
            None => self.relation.unraw().to_string(),
        }
    }

    pub(crate) fn is_aggregate(&self) -> bool {
        !matches!(self.value, None | Some(RelationValue::Column(_)))
    }
}

pub(crate) fn entry_relations(model: &Path, infolist: &syn::ImplItemFn) -> Vec<EntryRelation> {
    let mut entries = EntryRelations {
        finder: Finder::new(model),
        found: Vec::new(),
    };
    entries.visit_block(&infolist.block);
    entries.found
}

// The columns that the infolist's entries show, as `Post::title` in `TextEntry::new(Post::title)`.
pub(crate) fn entry_columns(model: &Path, infolist: &syn::ImplItemFn) -> Vec<Ident> {
    struct Entries<'a> {
        finder: Finder<'a>,
        found: Vec<Ident>,
    }

    impl<'ast> Visit<'ast> for Entries<'_> {
        fn visit_expr_call(&mut self, call: &'ast ExprCall) {
            if is_new(call)
                && is_entry(call)
                && let Some(column) = self.finder.column(call.args.first())
                && !self.found.contains(column)
            {
                self.found.push(column.clone());
            }
            visit::visit_expr_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
    }

    let mut entries = Entries {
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
            "max" => Some(RelationValue::Max(related()?)),
            "min" => Some(RelationValue::Min(related()?)),
            "trend" => Some(RelationValue::Trend(related()?)),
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

    fn column<'e>(&self, argument: Option<&'e Expr>) -> Option<&'e Ident> {
        let Some(Expr::Path(argument)) = argument else {
            return None;
        };
        match argument.path.segments.iter().collect::<Vec<_>>()[..] {
            [.., model, column] if model.ident == *self.model => Some(&column.ident),
            _ => None,
        }
    }

    fn relation_column(&self, call: &ExprCall) -> Option<RelationColumn> {
        let constructor = relation_constructor(call)?;
        let relation = self.column(call.args.first())?.clone();
        let related = || related_column(call.args.iter().nth(1)).map(|(model, column)| RelatedColumn { model, column });
        let value = match constructor.as_str() {
            "relationship" => RelationValue::Column(related()?),
            "count" => RelationValue::Count,
            "exists" => RelationValue::Exists,
            "sum" => RelationValue::Sum(related()?),
            "max" => RelationValue::Max(related()?),
            "min" => RelationValue::Min(related()?),
            "trend" => RelationValue::Trend(related()?),
            _ => RelationValue::Avg(related()?),
        };
        Some(RelationColumn { relation, value })
    }
}

// Its first argument is a foreign key column, as `Select::relationship`'s is.
fn relation_constructor(call: &ExprCall) -> Option<String> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    match function.path.segments.iter().collect::<Vec<_>>()[..] {
        [.., component, constructor]
            if component.ident.to_string().ends_with("Column")
                && component.ident != "SelectColumn"
                && ["relationship", "count", "exists", "sum", "avg", "max", "min", "trend"]
                    .contains(&constructor.ident.to_string().as_str()) =>
        {
            Some(constructor.ident.to_string())
        }
        _ => None,
    }
}

fn is_group_relationship(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor] if component.ident == "Group" && constructor.ident == "relationship"
    )
}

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

pub(crate) fn is_relationship_constraint(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor] if component.ident == "RelationshipConstraint" && constructor.ident == "new"
    )
}

fn related_column(argument: Option<&Expr>) -> Option<(Path, Ident)> {
    let Some(Expr::Path(column)) = argument else {
        return None;
    };
    let mut related = column.path.clone();
    let title = related.segments.pop()?.ident;
    related.segments.pop_punct();
    (!related.segments.is_empty()).then_some((related, title))
}

fn is_entry(call: &ExprCall) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, _] if component.ident.to_string().ends_with("Entry")
    )
}

fn is_new(call: &ExprCall) -> bool {
    matches!(
        &*call.func,
        Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "new")
    )
}

pub(crate) fn constructs(call: &ExprCall, components: &[&str]) -> bool {
    let Expr::Path(function) = &*call.func else {
        return false;
    };
    matches!(
        function.path.segments.iter().collect::<Vec<_>>()[..],
        [.., component, constructor]
            if constructor.ident == "new" && components.iter().any(|name| component.ident == name)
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
        // The title of a model that a polymorphic relation may hold, which can be the form's own.
        if constructs(call, &["MorphToSelectType"]) {
            return;
        }
        // A has-many repeater's first argument is a relation, whose records it writes rather than a
        // column, which `#[halogen::resource]` reads on its own, as is a related record's layout's.
        if writes_related(call) {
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
        // A component may write several columns, as a date range writes its end and a plugin's map its longitude.
        if is_new(call) {
            for argument in call.args.iter().skip(1) {
                if let Some(column) = self.column(Some(argument))
                    && !self.found.columns.contains(column)
                {
                    self.found.columns.push(column.clone());
                }
            }
        }
        visit::visit_expr_call(self, call);
    }

    // The item form of a has-many repeater, or of a related record's layout, binds the related model's columns.
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if !chain_root(call).is_some_and(writes_related) {
            visit::visit_expr_method_call(self, call);
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

pub(crate) fn is_has_many(call: &ExprCall) -> bool {
    matches!(
        &*call.func,
        Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "has_many")
    )
}

// Such as `Group::belongs_to(Order::customer)` and `Fieldset::has_one(User::profile)`, whatever the layout is imported
// as.
pub(crate) fn related_layout(call: &ExprCall) -> Option<RelatedKind> {
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let [.., _, constructor] = function.path.segments.iter().collect::<Vec<_>>()[..] else {
        return None;
    };
    match constructor.ident.to_string().as_str() {
        "belongs_to" => Some(RelatedKind::BelongsTo),
        "has_one" => Some(RelatedKind::HasOne),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RelatedKind {
    BelongsTo,
    HasOne,
}

pub(crate) fn writes_related(call: &ExprCall) -> bool {
    is_has_many(call) || related_layout(call).is_some()
}

pub(crate) fn list_items(list: &Expr) -> Vec<&Expr> {
    match list {
        Expr::Tuple(tuple) => tuple.elems.iter().collect(),
        Expr::Array(array) => array.elems.iter().collect(),
        item => vec![item],
    }
}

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
        // A board, a calendar and a planner read the columns that lay their records out, whether a column shows them or
        // not.
        if (call.method == "board" || call.method == "calendar" || call.method == "planner")
            && let Some(layout) = call.args.first()
        {
            for column in layout_columns(&Finder::new(self.model), layout) {
                if !self.shown.columns.contains(&column) {
                    self.shown.columns.push(column);
                }
            }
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

// Such as the two columns of `Calendar::new(Meetup::starts_at).end(Meetup::ends_at)`.
fn layout_columns(finder: &Finder<'_>, layout: &Expr) -> Vec<Ident> {
    let mut columns = Vec::new();
    let mut layout = layout;
    loop {
        match layout {
            Expr::MethodCall(call) => {
                if call.method == "end" || call.method == "title" || call.method == "relationship" {
                    columns.extend(finder.column(call.args.first()).cloned());
                }
                layout = &call.receiver;
            }
            Expr::Call(call) => {
                columns.extend(finder.column(call.args.first()).cloned());
                return columns;
            }
            _ => return columns,
        }
    }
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
    fn a_layout_reads_the_columns_that_place_its_records() {
        let model: Path = syn::parse_quote!(Meetup);
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Meetup>) -> Table<Meetup> {
                table
                    .columns((TextColumn::new(Meetup::title),))
                    .board(Board::relationship(Meetup::venue_id, Venue::name).can_move_with(can_move))
                    .calendar(
                        Calendar::new(Meetup::starts_at)
                            .end(Meetup::ends_at)
                            .title(Meetup::topic)
                            .without_moves(),
                    )
                    .planner(Planner::new(Meetup::doors_at).relationship(Meetup::host_id, User::name))
            }
        );
        let shown = shown_columns(&model, &table);
        assert_eq!(
            shown.columns,
            [
                "host_id",
                "doors_at",
                "topic",
                "ends_at",
                "starts_at",
                "venue_id",
                "title"
            ]
        );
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

    #[test]
    fn a_polymorphic_relations_select_binds_its_two_columns_and_no_title_of_its_types() {
        let model: Path = syn::parse_quote!(Comment);
        let form: syn::ImplItemFn = syn::parse_quote!(
            fn form(form: Form<Comment>) -> Form<Comment> {
                form.components((MorphToSelect::new(
                    Comment::commentable_type,
                    Comment::commentable_id,
                    (
                        MorphToSelectType::new(Post::title),
                        MorphToSelectType::new(Comment::body).label("Reply"),
                    ),
                ),))
            }
        );
        let bound = bound_columns(&model, &form);
        assert_eq!(bound.columns, ["commentable_type", "commentable_id"]);
        assert!(bound.relationships.is_empty());
    }

    #[test]
    fn a_plugins_component_binds_every_column_that_it_is_made_of() {
        let model: Path = syn::parse_quote!(Venue);
        let form: syn::ImplItemFn = syn::parse_quote!(
            fn form(form: Form<Venue>) -> Form<Venue> {
                form.components([Coordinates::new(Venue::latitude, Venue::longitude)
                    .center(21.0, 105.8)
                    .picker()])
            }
        );
        assert_eq!(bound_columns(&model, &form).columns, ["latitude", "longitude"]);
    }
}
