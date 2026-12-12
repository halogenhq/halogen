use proc_macro2::{Span, TokenStream, TokenTree};
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Expr, ExprLit, Ident, Lit, LitBool, LitInt, LitStr, Path};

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
    pub navigation_parent_item: Option<Path>,
    /// An `Icon` in place of the item's icon while one of the resource's pages is open.
    pub navigation_active_icon: Option<Expr>,
    /// Whether the sidebar has an item for the resource.
    pub navigation: bool,
    /// The model's column that titles a record, `title` in `record_title_attribute = Post::title`.
    pub record_title_attribute: Option<Ident>,
    /// Sends the pages whole records rather than the attributes they show.
    pub without_projection: bool,
    /// The policy has a `view` method, which authorizes the View page. Without it, `update` does.
    pub view: bool,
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
    pub parent: Option<Path>,
    /// The model's `#[belongs_to]` relation to the parent's model, `meetup` in
    /// `parent_relationship = AgendaItem::meetup`.
    pub parent_relationship: Option<Ident>,
    /// The model's nullable timestamp that a delete sets rather than deleting the record, `deleted_at`
    /// in `soft_deletes = Comment::deleted_at`.
    pub soft_deletes: Option<Ident>,
    /// The list creates and edits the records in its modal, and the resource has no create or edit
    /// page.
    pub simple: bool,
    /// The `#[halogen::cluster]` that the resource joins, `WebsiteCluster` in `cluster = WebsiteCluster`.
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

const USAGE: &str = "expected `#[halogen::resource(model = Post, policy = PostPolicy)]`";

impl Args {
    pub(crate) fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let (mut model, mut policy, mut user, mut version, mut input) = (None, None, None, None, None);
        let (mut parent, mut parent_relationship): (Option<Path>, Option<Expr>) = (None, None);
        let (mut simple, mut cluster, mut configuration) = (false, None, None);
        let (mut record_title_attribute, mut max_content_width): (Option<Expr>, Option<Expr>) = (None, None);
        let (mut autosave, mut soft_deletes): (Option<Expr>, Option<Expr>) = (None, None);
        let (mut without_projection, mut without_version_check) = (false, false);
        let (mut without_sticky_form_actions, mut without_activity_log) = (false, false);
        let (mut discussions, mut without_tenant_scope) = (false, false);
        let (mut tenant, mut tenant_ownership): (Option<Path>, Option<Expr>) = (None, None);
        let (mut navigation_icon, mut navigation_group, mut navigation_sort) = (None, None, None);
        let (mut navigation_parent_item, mut navigation_active_icon): (Option<Path>, Option<Expr>) = (None, None);
        let mut global_columns: Option<Expr> = None;
        let (mut global_results_limit, mut global_sort): (Option<LitInt>, Option<LitInt>) = (None, None);
        let mut slug: Option<LitStr> = None;
        let mut labels: [(&str, Option<Expr>); 3] = [
            ("model_label", None),
            ("plural_model_label", None),
            ("navigation_label", None),
        ];
        let mut bools: [(&str, Option<LitBool>); 5] = [
            ("view", None),
            ("database_transactions", None),
            ("navigation", None),
            ("split_global_search_terms", None),
            ("requires_tenant_subscription", None),
        ];

        let parser = syn::meta::parser(|meta: ParseNestedMeta| {
            let set = |slot: &mut Option<Path>, meta: &ParseNestedMeta| -> syn::Result<()> {
                if slot.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                *slot = Some(meta.value()?.parse()?);
                Ok(())
            };
            if meta.path.is_ident("model") {
                return set(&mut model, &meta);
            }
            if meta.path.is_ident("policy") {
                return set(&mut policy, &meta);
            }
            if meta.path.is_ident("user") {
                return set(&mut user, &meta);
            }
            for (name, slot) in [
                ("navigation_icon", &mut navigation_icon),
                ("navigation_active_icon", &mut navigation_active_icon),
            ] {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(crate::args::icon(name, meta.value()?.parse()?)?);
                    return Ok(());
                }
            }
            if meta.path.is_ident("navigation_parent_item") {
                return set(&mut navigation_parent_item, &meta);
            }
            if meta.path.is_ident("navigation_group") {
                if navigation_group.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                navigation_group = Some(crate::args::navigation_group(meta.value()?.parse()?)?);
                return Ok(());
            }
            if meta.path.is_ident("navigation_sort") {
                if navigation_sort.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                let sort: LitInt = meta
                    .value()?
                    .parse()
                    .map_err(|_| meta.error("`navigation_sort` takes an `i32`, such as `navigation_sort = 2`"))?;
                sort.base10_parse::<i32>()?;
                navigation_sort = Some(sort);
                return Ok(());
            }
            if meta.path.is_ident("version") {
                return set(&mut version, &meta);
            }
            if meta.path.is_ident("input") {
                return set(&mut input, &meta);
            }
            if meta.path.is_ident("parent") {
                return set(&mut parent, &meta);
            }
            if meta.path.is_ident("cluster") {
                return set(&mut cluster, &meta);
            }
            if meta.path.is_ident("configuration") {
                return set(&mut configuration, &meta);
            }
            if meta.path.is_ident("tenant") {
                return set(&mut tenant, &meta);
            }
            if meta.path.is_ident("tenant_ownership_relationship") {
                if tenant_ownership.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                tenant_ownership = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("parent_relationship") {
                if parent_relationship.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                parent_relationship = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("max_content_width") {
                if max_content_width.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                max_content_width = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("autosave") {
                if autosave.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                autosave = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("soft_deletes") {
                if soft_deletes.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                soft_deletes = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("globally_searchable_attributes") {
                if global_columns.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                global_columns = Some(meta.value()?.parse()?);
                return Ok(());
            }
            for (name, slot, kind) in [
                (
                    "global_search_results_limit",
                    &mut global_results_limit,
                    "a `u64`, such as `20`",
                ),
                ("global_search_sort", &mut global_sort, "an `i32`, such as `1`"),
            ] {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    let value: LitInt = meta
                        .value()?
                        .parse()
                        .map_err(|_| meta.error(format!("`{name}` takes {kind}")))?;
                    *slot = Some(value);
                    return Ok(());
                }
            }
            if meta.path.is_ident("record_title_attribute") {
                if record_title_attribute.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                record_title_attribute = Some(meta.value()?.parse()?);
                return Ok(());
            }
            for (name, flag) in [
                ("without_projection", &mut without_projection),
                ("without_version_check", &mut without_version_check),
                ("without_sticky_form_actions", &mut without_sticky_form_actions),
                ("without_activity_log", &mut without_activity_log),
                ("discussions", &mut discussions),
                ("simple", &mut simple),
                ("without_tenant_scope", &mut without_tenant_scope),
            ] {
                if meta.path.is_ident(name) {
                    if *flag {
                        return Err(meta.error("duplicate argument"));
                    }
                    if !meta.input.is_empty() && !meta.input.peek(syn::Token![,]) {
                        return Err(meta.error(format!("`{name}` takes no value")));
                    }
                    *flag = true;
                    return Ok(());
                }
            }
            if meta.path.is_ident("slug") {
                if slug.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                slug = Some(meta.value()?.parse()?);
                return Ok(());
            }
            for (name, slot) in &mut labels {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(meta.value()?.parse()?);
                    return Ok(());
                }
            }
            for (name, slot) in &mut bools {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(
                        meta.value()?
                            .parse()
                            .map_err(|_| meta.error(format!("`{name}` takes `true` or `false`")))?,
                    );
                    return Ok(());
                }
            }
            Err(meta.error(
                "unknown argument; expected `model`, `policy`, `user`, `slug`, `model_label`, `plural_model_label`, \
                 `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, \
                 `navigation_parent_item`, `navigation_active_icon`, `navigation`, `record_title_attribute`, `without_projection`, `view`, `database_transactions`, `version`, \
                 `without_version_check`, `without_activity_log`, `discussions`, `max_content_width`, `without_sticky_form_actions`, \
                 `autosave`, `input`, \
                 `parent`, `parent_relationship`, `soft_deletes`, `simple`, `cluster`, `configuration`, \
                 `globally_searchable_attributes`, \
                 `global_search_results_limit`, `global_search_sort`, `split_global_search_terms`, `tenant`, \
                 `tenant_ownership_relationship`, `without_tenant_scope` or `requires_tenant_subscription`",
            ))
        });
        parser.parse2(tokens)?;
        if let (Some(version), true) = (&version, without_version_check) {
            return Err(syn::Error::new_spanned(
                version,
                "`version` names the column that versions the records, which `without_version_check` doesn't check: \
                 remove one of them",
            ));
        }

        let missing = |name: &str| syn::Error::new(Span::call_site(), format!("missing `{name}`: {USAGE}"));
        let [model_label, plural_model_label, navigation_label] = labels.map(|(_, value)| value);
        check_labels(&model_label, &plural_model_label, Some(&navigation_label))?;
        let [
            view,
            database_transactions,
            navigation,
            split_global_search_terms,
            requires_tenant_subscription,
        ] = bools.map(|(_, value)| value.map(|value| value.value));
        let model: Path = model.ok_or_else(|| missing("model"))?;
        let record_title_attribute = record_title_attribute
            .map(|column| title_column(column, &model))
            .transpose()?;
        let soft_deletes = soft_deletes
            .map(|column| model_column(column, &model, "soft_deletes", "deleted_at"))
            .transpose()?;
        let parent_relationship = match (&parent, parent_relationship) {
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
        if let (Some(parent), Some(true)) = (&parent, navigation) {
            return Err(syn::Error::new_spanned(
                parent,
                "a nested resource's list is a page of its parent record, which its sub-navigation links to, so the \
                 sidebar has no item for it: remove `navigation = true`",
            ));
        }
        if let (Some(parent), Some(_)) = (&parent, &soft_deletes) {
            return Err(syn::Error::new_spanned(
                parent,
                "a nested resource deletes its records for good: remove `soft_deletes`",
            ));
        }
        if let (Some(parent), Some(_)) = (&parent, &cluster) {
            return Err(syn::Error::new_spanned(
                parent,
                "a nested resource lives under its parent record and joins no cluster: remove `cluster`",
            ));
        }
        let hidden = match (&parent, navigation) {
            (Some(_), _) => Some("a nested resource has none of"),
            (None, Some(false)) => Some("`navigation = false` leaves out"),
            (None, _) => None,
        };
        navigation_structure(
            navigation_parent_item.as_ref(),
            navigation_active_icon.as_ref(),
            hidden,
            cluster.as_ref(),
        )?;
        let global_search = global_search(
            &model,
            global_columns,
            (global_results_limit, global_sort),
            split_global_search_terms,
        )?;
        let tenancy = tenancy(&model, tenant, tenant_ownership, without_tenant_scope)?;
        if let (Some(parent), true) = (&parent, simple) {
            return Err(syn::Error::new_spanned(
                parent,
                "a nested resource's records have their own create and edit pages: remove `simple`",
            ));
        }
        if let (Some(parent), Some(_)) = (&parent, &configuration) {
            return Err(syn::Error::new_spanned(
                parent,
                "a nested resource lives under its parent record's pages, which the panel registers once: remove \
                 `configuration`",
            ));
        }
        Ok(Self {
            model,
            policy: Some(policy.ok_or_else(|| missing("policy"))?),
            user,
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            navigation_icon,
            navigation_group,
            navigation_sort,
            navigation_parent_item,
            navigation_active_icon,
            navigation: navigation.unwrap_or(parent.is_none()),
            record_title_attribute,
            without_projection,
            view: view.unwrap_or(false),
            database_transactions,
            version,
            without_version_check,
            without_activity_log,
            discussions,
            max_content_width,
            without_sticky_form_actions,
            autosave,
            input,
            parent,
            parent_relationship,
            soft_deletes,
            simple,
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

/// The icon argument `name`, such as `navigation_icon`, an `Icon` rather than its name, so that a
/// misspelt icon doesn't compile.
pub(crate) fn icon(name: &str, icon: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = icon {
        return Err(syn::Error::new_spanned(
            icon,
            format!("`{name}` takes an `Icon`, such as `{name} = Icon::Users`"),
        ));
    }
    Ok(icon)
}

/// Checks `navigation_parent_item` and `navigation_active_icon`, which shape the item of a resource or
/// a page in the panel's navigation: a declaration without an item, for the reason `hidden` says,
/// takes neither, and neither does a member of `cluster`, whose sub-navigation neither nests nor
/// changes its icons.
pub(crate) fn navigation_structure(
    parent: Option<&Path>,
    active_icon: Option<&Expr>,
    hidden: Option<&str>,
    cluster: Option<&Path>,
) -> syn::Result<()> {
    let set: [Option<(&dyn quote::ToTokens, &str)>; 2] = [
        parent.map(|parent| (parent as &dyn quote::ToTokens, "navigation_parent_item")),
        active_icon.map(|icon| (icon as &dyn quote::ToTokens, "navigation_active_icon")),
    ];
    for (tokens, name) in set.into_iter().flatten() {
        if let Some(hidden) = hidden {
            return Err(syn::Error::new_spanned(
                tokens,
                format!("`{name}` shapes a navigation item, which {hidden}: remove it"),
            ));
        }
        if let Some(cluster) = cluster {
            return Err(syn::Error::new_spanned(
                tokens,
                format!(
                    "`{name}` shapes an item of the panel's navigation, but a member of `{}` shows in the cluster's \
                     sub-navigation, which neither nests nor changes its icons: remove it",
                    quote::ToTokens::to_token_stream(cluster).to_string().replace(' ', "")
                ),
            ));
        }
    }
    Ok(())
}

/// The `navigation_group` argument, a value of the host's type of groups rather than its label, so
/// that a misspelt group doesn't compile.
pub(crate) fn navigation_group(group: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = group {
        return Err(syn::Error::new_spanned(
            group,
            "`navigation_group` takes a group of the panel's type of groups, such as `navigation_group = Desk::Newsroom`, which `halogen::HasLabel` names",
        ));
    }
    Ok(group)
}

/// The `user = User` argument of a store macro on a host model, `crate::models::User` without it.
/// `usage` is how the macro takes it, as `#[halogen::access_token(user = User)]`.
pub(crate) fn user(args: TokenStream, usage: &str) -> syn::Result<Path> {
    let mut user = None;
    syn::meta::parser(|meta: ParseNestedMeta| {
        if !meta.path.is_ident("user") {
            return Err(meta.error(format!("expected `{usage}`")));
        }
        if user.is_some() {
            return Err(meta.error("duplicate argument"));
        }
        user = Some(meta.value()?.parse()?);
        Ok(())
    })
    .parse2(args)?;
    Ok(user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)))
}

/// The arguments of `#[halogen::resource(store = MediaStore, ..)]`, a resource over a record store
/// rather than a model.
pub(crate) struct StoreArgs {
    pub store: Path,
    pub policy: Path,
    pub user: Path,
    pub slug: Option<LitStr>,
    /// A string or a catalog's key, as each label below.
    pub model_label: Option<Expr>,
    pub plural_model_label: Option<Expr>,
    pub navigation_label: Option<Expr>,
    /// An `Icon`, such as `Icon::Image`.
    pub navigation_icon: Option<Expr>,
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    pub navigation_group: Option<Expr>,
    /// The item's place in its group, an `i32`.
    pub navigation_sort: Option<LitInt>,
    /// The resource or the page whose item the resource's item nests under.
    pub navigation_parent_item: Option<Path>,
    /// An `Icon` in place of the item's icon while one of the resource's pages is open.
    pub navigation_active_icon: Option<Expr>,
    /// Whether the sidebar has an item for the resource.
    pub navigation: bool,
    /// The record's field that titles it, as `MediaFile::name`.
    pub record_title_attribute: Option<Expr>,
    /// The policy has a `view` method, which authorizes the View page. Without it, `update` does.
    pub view: bool,
    /// Saves without checking that the record is still at the version the edit page showed.
    pub without_version_check: bool,
    /// Leaves the resource's writes out of the panel's activity log.
    pub without_activity_log: bool,
    /// A `Width` that bounds the content of the resource's pages.
    pub max_content_width: Option<Expr>,
    /// Keeps the create and edit forms' buttons below the forms.
    pub without_sticky_form_actions: bool,
    /// A `std::time::Duration` after which the edit page saves the form on its own.
    pub autosave: Option<Expr>,
    /// The `#[halogen::cluster]` that the resource joins.
    pub cluster: Option<Path>,
    /// Leaves the Create page out, for a store that doesn't create.
    pub without_create_page: bool,
    /// Leaves the Edit page out, for a store that doesn't update.
    pub without_edit_page: bool,
    /// Leaves the View page out.
    pub without_view_page: bool,
    /// Whether the resource needs the tenant's subscription, or else what the panel says.
    pub requires_tenant_subscription: Option<bool>,
}

const STORE_USAGE: &str = "expected `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]`";

/// The arguments of a resource over a model that a store-backed resource has no use for, with what
/// each needs.
const MODEL_ARGUMENTS: [(&str, &str); 14] = [
    ("version", "a model's version column"),
    ("input", "a model's write hooks"),
    ("parent", "a model's relation to its parent"),
    ("parent_relationship", "a model's relation to its parent"),
    ("soft_deletes", "a model's deletion time"),
    ("simple", "a model's list modals"),
    ("configuration", "a model's query scope"),
    ("database_transactions", "a model's database transaction"),
    ("without_projection", "a model's serialized record"),
    ("discussions", "a model's records"),
    ("globally_searchable_attributes", "a model's query"),
    ("global_search_results_limit", "a model's query"),
    ("global_search_sort", "a model's query"),
    ("split_global_search_terms", "a model's query"),
];

/// Whether `#[halogen::resource(..)]`'s arguments `tokens` name a record store, `store = ..`, which
/// stands in place of the model.
pub(crate) fn names_store(tokens: &TokenStream) -> bool {
    let mut tokens = tokens.clone().into_iter().peekable();
    let mut at_start = true;
    while let Some(token) = tokens.next() {
        match &token {
            TokenTree::Ident(ident) if at_start && ident == "store" => {
                if matches!(tokens.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == '=') {
                    return true;
                }
                at_start = false;
            }
            TokenTree::Punct(punct) if punct.as_char() == ',' => at_start = true,
            _ => at_start = false,
        }
    }
    false
}

impl StoreArgs {
    pub(crate) fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let mut paths: [(&str, Option<Path>); 5] = [
            ("store", None),
            ("policy", None),
            ("user", None),
            ("cluster", None),
            ("navigation_parent_item", None),
        ];
        let mut exprs: [(&str, Option<Expr>); 6] = [
            ("navigation_icon", None),
            ("navigation_active_icon", None),
            ("navigation_group", None),
            ("record_title_attribute", None),
            ("max_content_width", None),
            ("autosave", None),
        ];
        let mut navigation_sort: Option<LitInt> = None;
        let mut slug: Option<LitStr> = None;
        let mut labels: [(&str, Option<Expr>); 3] = [
            ("model_label", None),
            ("plural_model_label", None),
            ("navigation_label", None),
        ];
        let mut bools: [(&str, Option<LitBool>); 3] = [
            ("view", None),
            ("navigation", None),
            ("requires_tenant_subscription", None),
        ];
        let mut flags: [(&str, bool); 6] = [
            ("without_version_check", false),
            ("without_activity_log", false),
            ("without_sticky_form_actions", false),
            ("without_create_page", false),
            ("without_edit_page", false),
            ("without_view_page", false),
        ];
        let parser = syn::meta::parser(|meta: ParseNestedMeta| {
            if meta.path.is_ident("model") {
                return Err(meta.error("a resource stands on a `model` or a `store`, not both: remove one of them"));
            }
            if let Some((name, what)) = MODEL_ARGUMENTS.iter().find(|(name, _)| meta.path.is_ident(name)) {
                return Err(meta.error(format!(
                    "`{name}` needs {what}, which a store-backed resource has none of: remove it"
                )));
            }
            if meta.path.is_ident("navigation_sort") {
                if navigation_sort.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                let sort: LitInt = meta
                    .value()?
                    .parse()
                    .map_err(|_| meta.error("`navigation_sort` takes an `i32`, such as `navigation_sort = 2`"))?;
                sort.base10_parse::<i32>()?;
                navigation_sort = Some(sort);
                return Ok(());
            }
            for (name, slot) in &mut paths {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(meta.value()?.parse()?);
                    return Ok(());
                }
            }
            for (name, slot) in &mut exprs {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(meta.value()?.parse()?);
                    return Ok(());
                }
            }
            if meta.path.is_ident("slug") {
                if slug.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                slug = Some(meta.value()?.parse()?);
                return Ok(());
            }
            for (name, slot) in &mut labels {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(meta.value()?.parse()?);
                    return Ok(());
                }
            }
            for (name, slot) in &mut bools {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(
                        meta.value()?
                            .parse()
                            .map_err(|_| meta.error(format!("`{name}` takes `true` or `false`")))?,
                    );
                    return Ok(());
                }
            }
            for (name, flag) in &mut flags {
                if meta.path.is_ident(name) {
                    if *flag {
                        return Err(meta.error("duplicate argument"));
                    }
                    if !meta.input.is_empty() && !meta.input.peek(syn::Token![,]) {
                        return Err(meta.error(format!("`{name}` takes no value")));
                    }
                    *flag = true;
                    return Ok(());
                }
            }
            Err(meta.error(
                "unknown argument; a store-backed resource takes `store`, `policy`, `user`, `slug`, `model_label`, \
                 `plural_model_label`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, \
                 `navigation_parent_item`, `navigation_active_icon`, `navigation`, `record_title_attribute`, `view`, `without_version_check`, `without_activity_log`, \
                 `max_content_width`, `without_sticky_form_actions`, `autosave`, `cluster`, `without_create_page`, \
                 `without_edit_page`, `without_view_page` or `requires_tenant_subscription`",
            ))
        });
        parser.parse2(tokens)?;
        let missing = |name: &str| syn::Error::new(Span::call_site(), format!("missing `{name}`: {STORE_USAGE}"));
        let [store, policy, user, cluster, navigation_parent_item] = paths.map(|(_, value)| value);
        let [model_label, plural_model_label, navigation_label] = labels.map(|(_, value)| value);
        check_labels(&model_label, &plural_model_label, Some(&navigation_label))?;
        let [view, navigation, requires_tenant_subscription] = bools.map(|(_, value)| value.map(|value| value.value));
        let [
            navigation_icon,
            navigation_active_icon,
            navigation_group,
            record_title_attribute,
            max_content_width,
            autosave,
        ] = exprs.map(|(_, value)| value);
        let [
            without_version_check,
            without_activity_log,
            without_sticky_form_actions,
            without_create_page,
            without_edit_page,
            without_view_page,
        ] = flags.map(|(_, flag)| flag);
        let navigation_icon = navigation_icon
            .map(|icon| crate::args::icon("navigation_icon", icon))
            .transpose()?;
        let navigation_active_icon = navigation_active_icon
            .map(|icon| crate::args::icon("navigation_active_icon", icon))
            .transpose()?;
        navigation_structure(
            navigation_parent_item.as_ref(),
            navigation_active_icon.as_ref(),
            (navigation == Some(false)).then_some("`navigation = false` leaves out"),
            cluster.as_ref(),
        )?;
        Ok(Self {
            store: store.ok_or_else(|| missing("store"))?,
            policy: policy.ok_or_else(|| missing("policy"))?,
            user: user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)),
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            navigation_icon,
            navigation_group: navigation_group.map(crate::args::navigation_group).transpose()?,
            navigation_sort,
            navigation_parent_item,
            navigation_active_icon,
            navigation: navigation.unwrap_or(true),
            record_title_attribute,
            view: view.unwrap_or(false),
            without_version_check,
            without_activity_log,
            max_content_width,
            without_sticky_form_actions,
            autosave,
            cluster,
            without_create_page,
            without_edit_page,
            without_view_page,
            requires_tenant_subscription,
        })
    }
}

/// Checks that a model label given as a catalog's key comes with its plural, and a plural given as one with the
/// navigation label, when `navigation` follows from it: Halogen derives neither from a translation.
pub(crate) fn check_labels(
    model: &Option<Expr>,
    plural: &Option<Expr>,
    navigation: Option<&Option<Expr>>,
) -> syn::Result<()> {
    if let (Some(model), None) = (model, plural)
        && is_catalog_key(model)
    {
        return Err(syn::Error::new_spanned(
            model,
            "a model label from a catalog derives no plural: give `plural_model_label` too",
        ));
    }
    if let (Some(plural), Some(None)) = (plural, navigation)
        && is_catalog_key(plural)
    {
        return Err(syn::Error::new_spanned(
            plural,
            "a plural model label from a catalog derives no navigation label: give `navigation_label` too",
        ));
    }
    Ok(())
}

/// Whether `label` is a catalog's key, such as `Portal::Draft`, rather than a string.
fn is_catalog_key(label: &Expr) -> bool {
    !matches!(label, Expr::Lit(ExprLit { lit: Lit::Str(_), .. }))
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    #[test]
    fn a_resource_takes_the_parent_and_the_active_icon_of_its_navigation_item() {
        let args = Args::parse(quote!(
            model = Category,
            policy = CategoryPolicy,
            navigation_parent_item = PostResource,
            navigation_active_icon = Icon::FolderOpen
        ))
        .unwrap();
        assert!(
            args.navigation_parent_item
                .is_some_and(|parent| parent.is_ident("PostResource"))
        );
        assert!(args.navigation_active_icon.is_some());
        let store = StoreArgs::parse(quote!(
            store = MediaStore,
            policy = MediaPolicy,
            navigation_parent_item = PostResource,
            navigation_active_icon = Icon::FolderOpen
        ))
        .unwrap();
        assert!(store.navigation_parent_item.is_some() && store.navigation_active_icon.is_some());
    }

    #[test]
    fn a_resource_without_an_item_of_the_panels_navigation_takes_neither() {
        let refused = |args: TokenStream| Args::parse(args).err().expect("refused").to_string();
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
        let store = StoreArgs::parse(quote!(
            store = MediaStore,
            policy = MediaPolicy,
            cluster = WebsiteCluster,
            navigation_active_icon = Icon::Image
        ))
        .err()
        .expect("refused")
        .to_string();
        assert!(store.contains("a member of `WebsiteCluster`"), "{store}");
    }
}
