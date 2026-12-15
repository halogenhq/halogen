use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::{Flag, PreservedStrExpr};
use proc_macro2::Span;
use syn::{Expr, Ident, LitInt, LitStr, Path, Type};

use super::{Labels, Navigation, Tenancy, check_labels, expr, navigation_structure, read};
use crate::columns::RelatedColumn;

/// The arguments of `#[halogen::resource(..)]`.
pub(crate) struct Args {
    pub model: Path,
    /// The policy, which a relation manager has none of: its related resource's authorizes its records.
    pub policy: Option<Path>,
    /// The `user` argument, which a declaration generic over the user takes from its parameter.
    pub user: Option<Path>,
    pub slug: Option<LitStr>,
    /// A string or a catalog's key, as each label below.
    pub model_label: Option<Expr>,
    pub plural_model_label: Option<Expr>,
    pub navigation_label: Option<Expr>,
    /// An `Icon`, such as `Icon::Users`.
    pub navigation_icon: Option<Expr>,
    /// The label of the sidebar group that the resource's item is in.
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    pub navigation_group: Option<Expr>,
    /// The item's place in its group, an `i32`.
    pub navigation_sort: Option<LitInt>,
    /// The resource or the page whose item the resource's item nests under, `PostResource` in
    /// `navigation_parent_item = PostResource`.
    pub navigation_parent_item: Option<Type>,
    /// An `Icon` in place of the item's icon while one of the resource's pages is open.
    pub navigation_active_icon: Option<Expr>,
    /// Whether the sidebar has an item for the resource.
    pub navigation: bool,
    /// The model's column that titles a record, `title` in `record_title_attribute = Post::title`.
    pub record_title_attribute: Option<Ident>,
    /// Sends the pages whole records rather than the attributes they show.
    pub without_projection: bool,
    /// Overrides the panel's `database_transactions()` for this resource's writes.
    pub database_transactions: Option<bool>,
    /// The integer column, such as `Post::lock_version`, that versions the records, and that each
    /// save increments. Without it, `updated_at` does, or else a hash of the edit page's record.
    pub version: Option<Path>,
    /// Saves without checking that the record is still at the version the edit page showed.
    pub without_version_check: bool,
    /// Leaves the resource's writes out of the panel's activity log.
    pub without_activity_log: bool,
    /// Whether each record has a discussion on its View and edit pages.
    pub discussions: bool,
    /// A `Width`, such as `Width::Full`, that bounds the content of the resource's pages.
    pub max_content_width: Option<Expr>,
    /// Keeps the create and edit forms' buttons below the forms rather than in a bar at the bottom
    /// of the window.
    pub without_sticky_form_actions: bool,
    /// A `std::time::Duration`, such as `Duration::from_secs(5)`, after which the edit page saves
    /// the form on its own once the user stops changing it.
    pub autosave: Option<Expr>,
    /// The `#[derive(halogen::Input)]` struct of the form's extra inputs, which no column holds, and
    /// which the write hooks that take it receive, typed.
    pub input: Option<Path>,
    /// The resource that the resource is nested under, `MeetupResource` in `parent = MeetupResource`.
    pub parent: Option<Type>,
    /// The model's `#[belongs_to]` relation to the parent's model, `meetup` in
    /// `parent_relationship = AgendaItem::meetup`.
    pub parent_relationship: Option<Ident>,
    /// The model's nullable timestamp that a delete sets rather than deleting the record, `deleted_at`
    /// in `soft_deletes = Comment::deleted_at`.
    pub soft_deletes: Option<Ident>,
    /// The list creates and edits the records in its modal, and the resource has no create or edit
    /// page.
    pub simple: bool,
    /// The `halogen::Cluster` that the resource joins, `WebsiteCluster` in `cluster = WebsiteCluster`.
    pub cluster: Option<Path>,
    /// The `ResourceConfiguration` that each registration of the resource is built with, `Shelf` in
    /// `configuration = Shelf`.
    pub configuration: Option<Path>,
    /// The panel's global search of the resource's records, which `globally_searchable_attributes`
    /// opts into.
    pub global_search: Option<GlobalSearchArgs>,
    /// Whose the records are in a panel with tenants.
    pub tenancy: TenancyArgs,
}

/// The tenancy arguments: `tenant` with `tenant_ownership_relationship`, or `without_tenant_scope`,
/// and `requires_tenant_subscription`.
#[derive(Default)]
pub(crate) struct TenancyArgs {
    /// The tenants' model, `Publication` in `tenant = Publication`.
    pub tenant: Option<Path>,
    /// What holds a record's tenant: `publication_id` in `tenant_ownership_relationship =
    /// Post::publication_id`, a column of the tenant's key, a `#[belongs_to]` relation to a parent
    /// that a tenant owns, or a `#[belongs_to_many]` relation to the tenants.
    pub ownership: Option<Ident>,
    /// Every tenant shares the records.
    pub without_tenant_scope: bool,
    /// Whether the resource's pages need the tenant's subscription, against the panel's
    /// `requires_tenant_subscription()` when `false`.
    pub requires_tenant_subscription: Option<bool>,
}

/// The global search arguments: `globally_searchable_attributes`, `global_search_results_limit`,
/// `global_search_sort` and `split_global_search_terms`.
pub(crate) struct GlobalSearchArgs {
    /// The columns a global search looks in, in order.
    pub columns: Vec<GlobalColumn>,
    /// How many records a search returns at most, a `u64`.
    pub results_limit: Option<LitInt>,
    /// The resource's place among the searched resources, an `i32`.
    pub sort: Option<LitInt>,
    /// Whether the search is split into words, rather than as the table splits it.
    pub split_terms: Option<bool>,
}

/// A column that a global search looks in.
pub(crate) enum GlobalColumn {
    /// `Post::title`: a column of the model.
    Model(Ident),
    /// `(Post::user, User::name)`: a column of the record that a `#[belongs_to]` relation relates.
    Relation { relation: Ident, related: RelatedColumn },
}

/// `#[halogen::resource(..)]` over a model, as darling reads it.
#[derive(FromMeta)]
struct ResourceArgs {
    model: Path,
    policy: Path,
    user: Option<Path>,
    slug: Option<LitStr>,
    record_title_attribute: Option<PreservedStrExpr>,
    version: Option<Path>,
    input: Option<Path>,
    #[darling(map = Some)]
    parent: Option<Type>,
    parent_relationship: Option<PreservedStrExpr>,
    cluster: Option<Path>,
    configuration: Option<Path>,
    soft_deletes: Option<PreservedStrExpr>,
    max_content_width: Option<PreservedStrExpr>,
    autosave: Option<PreservedStrExpr>,
    database_transactions: Option<bool>,
    globally_searchable_attributes: Option<PreservedStrExpr>,
    global_search_results_limit: Option<LitInt>,
    global_search_sort: Option<LitInt>,
    split_global_search_terms: Option<bool>,
    without_projection: Flag,
    without_version_check: Flag,
    without_activity_log: Flag,
    without_sticky_form_actions: Flag,
    discussions: Flag,
    simple: Flag,
    #[darling(flatten)]
    labels: Labels<Navigation<Tenancy>>,
}

impl Args {
    /// The arguments `tokens` of a resource over a model, as a test gives them.
    #[cfg(test)]
    pub(crate) fn parse(tokens: proc_macro2::TokenStream) -> syn::Result<Self> {
        Self::from_items(&NestedMeta::parse_meta_list(tokens)?)
    }

    /// The arguments `items` of a resource over a model, checked against each other.
    pub(crate) fn from_items(items: &[NestedMeta]) -> syn::Result<Self> {
        let ResourceArgs {
            model,
            policy,
            user,
            slug,
            record_title_attribute,
            version,
            input,
            parent,
            parent_relationship,
            cluster,
            configuration,
            soft_deletes,
            max_content_width,
            autosave,
            database_transactions,
            globally_searchable_attributes,
            global_search_results_limit,
            global_search_sort,
            split_global_search_terms,
            without_projection,
            without_version_check,
            without_activity_log,
            without_sticky_form_actions,
            discussions,
            simple,
            labels,
        } = read(items)?;
        let Labels {
            model_label,
            plural_model_label,
            navigation_label,
            rest: navigation,
        } = labels;
        let (navigation, tenancy) = navigation.split()?;
        if let (Some(version), true) = (&version, without_version_check.is_present()) {
            return Err(syn::Error::new_spanned(
                version,
                "`version` names the column that versions the records, which `without_version_check` doesn't check: \
                 remove one of them",
            ));
        }
        let (model_label, plural_model_label, navigation_label) =
            (expr(model_label), expr(plural_model_label), expr(navigation_label));
        check_labels(&model_label, &plural_model_label, Some(&navigation_label))?;
        let record_title_attribute = expr(record_title_attribute)
            .map(|column| title_column(column, &model))
            .transpose()?;
        let soft_deletes = expr(soft_deletes)
            .map(|column| model_column(column, &model, "soft_deletes", "deleted_at"))
            .transpose()?;
        let parent_relationship = match (&parent, expr(parent_relationship)) {
            (Some(_), Some(relation)) => Some(parent_column(relation, &model)?),
            (None, None) => None,
            (Some(parent), None) => {
                return Err(syn::Error::new_spanned(
                    parent,
                    "a nested resource names the relation to its parent: \
                     `parent = MeetupResource, parent_relationship = AgendaItem::meetup`",
                ));
            }
            (None, Some(relation)) => {
                return Err(syn::Error::new_spanned(
                    relation,
                    "`parent_relationship` nests the resource under the records of `parent`, which it needs: \
                     `parent = MeetupResource, parent_relationship = AgendaItem::meetup`",
                ));
            }
        };
        let nested = |refusal: Option<&str>| match (&parent, refusal) {
            (Some(parent), Some(refusal)) => Err(syn::Error::new_spanned(parent, refusal)),
            _ => Ok(()),
        };
        nested((navigation.shown == Some(true)).then_some(
            "a nested resource's list is a page of its parent record, which its sub-navigation links to, so the \
             sidebar has no item for it: remove `navigation = true`",
        ))?;
        nested(
            soft_deletes
                .as_ref()
                .map(|_| "a nested resource deletes its records for good: remove `soft_deletes`"),
        )?;
        nested(
            cluster
                .as_ref()
                .map(|_| "a nested resource lives under its parent record and joins no cluster: remove `cluster`"),
        )?;
        let hidden = match (&parent, navigation.shown) {
            (Some(_), _) => Some("a nested resource has none of"),
            (None, Some(false)) => Some("`navigation = false` leaves out"),
            (None, _) => None,
        };
        navigation_structure(
            navigation.parent_item.as_ref(),
            navigation.active_icon.as_ref(),
            hidden,
            cluster.as_ref(),
        )?;
        let global_search = global_search(
            &model,
            expr(globally_searchable_attributes),
            (global_search_results_limit, global_search_sort),
            split_global_search_terms,
        )?;
        let Tenancy {
            tenant,
            tenant_ownership_relationship,
            without_tenant_scope,
            requires_tenant_subscription,
        } = tenancy;
        let tenancy = self::tenancy(
            &model,
            tenant,
            expr(tenant_ownership_relationship),
            without_tenant_scope.is_present(),
        )?;
        nested(
            simple
                .is_present()
                .then_some("a nested resource's records have their own create and edit pages: remove `simple`"),
        )?;
        nested(configuration.as_ref().map(|_| {
            "a nested resource lives under its parent record's pages, which the panel registers once: remove \
             `configuration`"
        }))?;
        Ok(Self {
            navigation: navigation.shown.unwrap_or(parent.is_none()),
            model,
            policy: Some(policy),
            user,
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            navigation_icon: navigation.icon,
            navigation_group: navigation.group,
            navigation_sort: navigation.sort,
            navigation_parent_item: navigation.parent_item,
            navigation_active_icon: navigation.active_icon,
            record_title_attribute,
            without_projection: without_projection.is_present(),
            database_transactions,
            version,
            without_version_check: without_version_check.is_present(),
            without_activity_log: without_activity_log.is_present(),
            discussions: discussions.is_present(),
            max_content_width: expr(max_content_width),
            without_sticky_form_actions: without_sticky_form_actions.is_present(),
            autosave: expr(autosave),
            input,
            parent,
            parent_relationship,
            soft_deletes,
            simple: simple.is_present(),
            cluster,
            configuration,
            global_search,
            tenancy: TenancyArgs {
                requires_tenant_subscription,
                ..tenancy
            },
        })
    }
}

/// The ownership arguments: `tenant = Publication` with `tenant_ownership_relationship`, a path of
/// `model`'s, or `without_tenant_scope` alone.
fn tenancy(
    model: &Path,
    tenant: Option<Path>,
    ownership: Option<Expr>,
    without_tenant_scope: bool,
) -> syn::Result<TenancyArgs> {
    let model_name = &model.segments.last().expect("a path has a segment").ident;
    let example = format!("`tenant = Publication, tenant_ownership_relationship = {model_name}::publication_id`");
    let ownership = match (tenant, ownership) {
        (Some(tenant), Some(path)) => {
            let segment = owned_segment(&path, model).ok_or_else(|| {
                syn::Error::new_spanned(
                    &path,
                    format!(
                        "`tenant_ownership_relationship` is a column or a relation of `{model_name}`, such as \
                         `{model_name}::publication_id`"
                    ),
                )
            })?;
            Some((tenant, segment))
        }
        (Some(tenant), None) => {
            return Err(syn::Error::new_spanned(
                tenant,
                format!("a tenant-owned resource names what holds a record's tenant: {example}"),
            ));
        }
        (None, Some(path)) => {
            return Err(syn::Error::new_spanned(
                path,
                format!("`tenant_ownership_relationship` holds a tenant, which `tenant` names: {example}"),
            ));
        }
        (None, None) => None,
    };
    if let (Some((tenant, _)), true) = (&ownership, without_tenant_scope) {
        return Err(syn::Error::new_spanned(
            tenant,
            "`without_tenant_scope` shares the records between every tenant, which `tenant` gives each record one of: \
             remove one of them",
        ));
    }
    let (tenant, ownership) = ownership.unzip();
    Ok(TenancyArgs {
        tenant,
        ownership,
        without_tenant_scope,
        requires_tenant_subscription: None,
    })
}

/// The global search arguments, which `globally_searchable_attributes` opts into and the others
/// tune: `[Post::title, (Post::user, User::name)]`, each a column of `model` or a column of the
/// record that one of its relations relates. The expansion reads them as `ResourceModel::title` and
/// `ResourceModel::user`, so that a misspelt column or relation doesn't compile.
fn global_search(
    model: &Path,
    columns: Option<Expr>,
    (results_limit, sort): (Option<LitInt>, Option<LitInt>),
    split_terms: Option<bool>,
) -> syn::Result<Option<GlobalSearchArgs>> {
    let model_name = &model.segments.last().expect("a path has a segment").ident;
    let example = format!("`globally_searchable_attributes = [{model_name}::title, ({model_name}::user, User::name)]`");
    let Some(columns) = columns else {
        let tuning = [
            results_limit
                .as_ref()
                .map(|limit| (limit.span(), "global_search_results_limit")),
            sort.as_ref().map(|sort| (sort.span(), "global_search_sort")),
            split_terms.map(|_| (Span::call_site(), "split_global_search_terms")),
        ];
        return match tuning.into_iter().flatten().next() {
            Some((span, name)) => Err(syn::Error::new(
                span,
                format!("`{name}` tunes the global search, which needs the columns it looks in: {example}"),
            )),
            None => Ok(None),
        };
    };
    let Expr::Array(array) = &columns else {
        return Err(syn::Error::new_spanned(
            &columns,
            format!("`globally_searchable_attributes` takes a list of columns: {example}"),
        ));
    };
    if array.elems.is_empty() {
        return Err(syn::Error::new_spanned(
            array,
            format!("`globally_searchable_attributes` lists at least one column: {example}"),
        ));
    }
    let mut parsed: Vec<GlobalColumn> = Vec::new();
    for element in &array.elems {
        let column = match element {
            Expr::Tuple(tuple) if tuple.elems.len() == 2 => {
                let relation = owned_segment(&tuple.elems[0], model).ok_or_else(|| {
                    syn::Error::new_spanned(
                        &tuple.elems[0],
                        format!(
                            "a related column is `({model_name}::relation, Related::column)`, through a \
                             `#[belongs_to]` relation of `{model_name}`"
                        ),
                    )
                })?;
                let related = related_column(&tuple.elems[1]).ok_or_else(|| {
                    syn::Error::new_spanned(
                        &tuple.elems[1],
                        "expected a column of the related model, such as `User::name`",
                    )
                })?;
                GlobalColumn::Relation { relation, related }
            }
            element => GlobalColumn::Model(owned_segment(element, model).ok_or_else(|| {
                syn::Error::new_spanned(
                    element,
                    format!("expected a column of `{model_name}`, such as `{model_name}::title`: {example}"),
                )
            })?),
        };
        if parsed.iter().any(|known| known.key() == column.key()) {
            return Err(syn::Error::new_spanned(
                element,
                "the global search lists this column twice",
            ));
        }
        parsed.push(column);
    }
    if let Some(limit) = &results_limit
        && limit.base10_parse::<u64>()? == 0
    {
        return Err(syn::Error::new_spanned(
            limit,
            "`global_search_results_limit` is at least 1",
        ));
    }
    if let Some(sort) = &sort {
        sort.base10_parse::<i32>()?;
    }
    Ok(Some(GlobalSearchArgs {
        columns: parsed,
        results_limit,
        sort,
        split_terms,
    }))
}

impl GlobalColumn {
    /// The column's name as the table names it: `title`, or a related column's `user__name`.
    pub(crate) fn key(&self) -> String {
        match self {
            Self::Model(column) => column.to_string(),
            Self::Relation { relation, related } => format!("{relation}__{}", related.column),
        }
    }
}

/// The last segment of `expr`, a path whose segment before it is `model`'s name: `title` in
/// `Post::title`.
fn owned_segment(expr: &Expr, model: &Path) -> Option<Ident> {
    let model = &model.segments.last().expect("a path has a segment").ident;
    let Expr::Path(path) = expr else {
        return None;
    };
    match &path.path.segments.iter().collect::<Vec<_>>()[..] {
        [.., owner, column] if owner.ident == *model => Some(column.ident.clone()),
        _ => None,
    }
}

/// The related model and its column of `expr`, `User` and `name` in `User::name`.
fn related_column(expr: &Expr) -> Option<RelatedColumn> {
    let Expr::Path(path) = expr else {
        return None;
    };
    let segments: Vec<_> = path.path.segments.iter().collect();
    let [.., _, column] = &segments[..] else {
        return None;
    };
    let mut model = path.path.clone();
    model.segments = path.path.segments.iter().take(segments.len() - 1).cloned().collect();
    Some(RelatedColumn {
        model,
        column: column.ident.clone(),
    })
}

/// The relation of `model` that `parent_relationship` names, `meetup` in `AgendaItem::meetup`, which
/// the expansion reads as `ResourceModel::meetup`, so that a misspelt relation doesn't compile.
fn parent_column(relation: Expr, model: &Path) -> syn::Result<Ident> {
    let model = &model.segments.last().expect("a path has a segment").ident;
    let error = |relation: &dyn quote::ToTokens| {
        syn::Error::new_spanned(
            relation,
            format!(
                "`parent_relationship` takes a `#[belongs_to]` relation of `{model}`, such as \
                 `parent_relationship = {model}::meetup`"
            ),
        )
    };
    let Expr::Path(path) = &relation else {
        return Err(error(&relation));
    };
    match &path.path.segments.iter().collect::<Vec<_>>()[..] {
        [.., owner, relation] if owner.ident == *model => Ok(relation.ident.clone()),
        _ => Err(error(&relation)),
    }
}

/// The column of `model` that `record_title_attribute` names, `title` in `Post::title`, which the
/// expansion reads as `ResourceModel::title`, so that a misspelt column doesn't compile.
pub(crate) fn title_column(column: Expr, model: &Path) -> syn::Result<Ident> {
    model_column(column, model, "record_title_attribute", "title")
}

/// The column of `model` that the argument `argument` names, `example` in `Post::{example}`, which
/// the expansion reads as `ResourceModel::{example}`, so that a misspelt column doesn't compile.
pub(crate) fn model_column(column: Expr, model: &Path, argument: &str, example: &str) -> syn::Result<Ident> {
    let model = &model.segments.last().expect("a path has a segment").ident;
    let error = |column: &dyn quote::ToTokens| {
        syn::Error::new_spanned(
            column,
            format!("`{argument}` takes a column of `{model}`, such as `{argument} = {model}::{example}`"),
        )
    };
    let Expr::Path(path) = &column else {
        return Err(error(&column));
    };
    match &path.path.segments.iter().collect::<Vec<_>>()[..] {
        [.., owner, column] if owner.ident == *model => Ok(column.ident.clone()),
        _ => Err(error(&column)),
    }
}

#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;
    use quote::{ToTokens, quote};

    use super::*;

    fn parse(tokens: TokenStream) -> syn::Result<Args> {
        Args::parse(tokens)
    }

    fn refused(tokens: TokenStream) -> String {
        parse(tokens).err().expect("refused").to_string()
    }

    #[test]
    fn a_resource_takes_the_parent_and_the_active_icon_of_its_navigation_item() {
        let args = parse(quote!(
            model = Category,
            policy = CategoryPolicy,
            navigation_parent_item = PostResource,
            navigation_active_icon = Icon::FolderOpen
        ))
        .unwrap();
        assert_eq!(
            args.navigation_parent_item.to_token_stream().to_string(),
            "PostResource"
        );
        assert!(args.navigation_active_icon.is_some());
    }

    #[test]
    fn an_argument_that_names_a_resource_takes_one_that_is_generic_over_the_user() {
        let args = parse(quote!(
            model = Slot,
            policy = SlotPolicy,
            parent = BoardResource<U>,
            parent_relationship = Slot::board
        ))
        .unwrap();
        assert_eq!(args.parent.to_token_stream().to_string(), "BoardResource < U >");
        let args = parse(quote!(model = Slot, policy = SlotPolicy, navigation_parent_item = BoardResource<U>)).unwrap();
        assert_eq!(
            args.navigation_parent_item.to_token_stream().to_string(),
            "BoardResource < U >"
        );
    }

    #[test]
    fn a_resource_without_an_item_of_the_panels_navigation_takes_neither() {
        let named = refused(quote!(
            model = Category,
            policy = CategoryPolicy,
            navigation_active_icon = "folder-open"
        ));
        assert!(named.contains("`navigation_active_icon` takes an `Icon`"), "{named}");
        let hidden = refused(quote!(
            model = Category,
            policy = CategoryPolicy,
            navigation = false,
            navigation_parent_item = PostResource
        ));
        assert!(
            hidden.contains("`navigation_parent_item` shapes a navigation item, which `navigation = false` leaves out"),
            "{hidden}"
        );
        let nested = refused(quote!(
            model = Comment,
            policy = CommentPolicy,
            parent = PostResource,
            parent_relationship = Comment::post,
            navigation_active_icon = Icon::MessageSquare
        ));
        assert!(nested.contains("which a nested resource has none of"), "{nested}");
        let clustered = refused(quote!(
            model = Redirect,
            policy = RedirectPolicy,
            cluster = WebsiteCluster,
            navigation_parent_item = PostResource
        ));
        assert!(
            clustered.contains("a member of `WebsiteCluster` shows in the cluster's sub-navigation"),
            "{clustered}"
        );
    }

    #[test]
    fn a_misspelt_argument_names_the_one_it_is_closest_to() {
        let error = refused(quote!(
            model = Post,
            policy = PostPolicy,
            navigation_icno = Icon::Newspaper
        ));
        assert_eq!(
            error,
            "Unknown field: `navigation_icno`. Did you mean `navigation_icon`?"
        );
        let error = refused(quote!(
            model = Post,
            policy = PostPolicy,
            soft_delete = Post::deleted_at
        ));
        assert_eq!(error, "Unknown field: `soft_delete`. Did you mean `soft_deletes`?");
    }

    #[test]
    fn an_argument_given_twice_or_a_valued_flag_is_refused() {
        let error = refused(quote!(
            model = Post,
            policy = PostPolicy,
            slug = "posts",
            slug = "articles"
        ));
        assert_eq!(error, "Duplicate field `slug`");
        let error = refused(quote!(model = Post, policy = PostPolicy, without_projection = true));
        assert!(error.starts_with("Unexpected type"), "{error}");
    }

    #[test]
    fn a_missing_policy_is_named() {
        let error = refused(quote!(model = Post));
        assert_eq!(error, "Missing field `policy`");
    }

    #[test]
    fn the_view_ability_is_no_argument() {
        let error = refused(quote!(model = Post, policy = PostPolicy, view = true));
        assert!(error.starts_with("Unknown field: `view`"), "{error}");
    }

    #[test]
    fn a_label_keeps_its_string_and_a_catalog_key_needs_its_plural() {
        let args = parse(quote!(model = Post, policy = PostPolicy, model_label = "Article")).unwrap();
        assert!(matches!(
            args.model_label,
            Some(Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(_),
                ..
            }))
        ));
        let error = refused(quote!(model = Post, policy = PostPolicy, model_label = Forge::Article));
        assert!(error.contains("derives no plural"), "{error}");
    }

    #[test]
    fn tenancy_takes_its_owner_and_its_subscription() {
        let args = parse(quote!(
            model = Post,
            policy = PostPolicy,
            tenant = Publication,
            tenant_ownership_relationship = Post::publication_id,
            requires_tenant_subscription = false
        ))
        .unwrap();
        assert!(args.tenancy.tenant.is_some_and(|tenant| tenant.is_ident("Publication")));
        assert!(args.tenancy.ownership.is_some_and(|column| column == "publication_id"));
        assert_eq!(args.tenancy.requires_tenant_subscription, Some(false));
        let error = refused(quote!(
            model = Post,
            policy = PostPolicy,
            tenant = Publication,
            tenant_ownership_relationship = Post::publication_id,
            without_tenant_scope
        ));
        assert!(error.contains("`without_tenant_scope` shares the records"), "{error}");
    }
}
