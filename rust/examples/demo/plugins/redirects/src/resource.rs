use halogen::cluster::ClusterInfo;
use halogen::form::{Form, Select, TextInput};
use halogen::i18n::Label;
use halogen::table::{Collation, SortDirection, Table, TextColumn};
use halogen::{Color, HasLabel, HasOptions, Icon, ResourceConfiguration};
use serde_json::Value;

use crate::page::path_of;
use crate::{Redirect, RedirectPolicy, RedirectStatus, RedirectsUser};

/// Where the application files the redirects in its panel: the cluster, or else the sidebar group,
/// that it gives the plugin, which the resource's own declaration can't name.
#[derive(Default)]
pub struct Placement {
    pub(crate) cluster: Option<ClusterInfo>,
    pub(crate) group: Option<&'static (dyn HasLabel + Sync)>,
}

impl ResourceConfiguration for Placement {
    fn cluster(&self) -> Option<ClusterInfo> {
        self.cluster
    }

    fn navigation_group(&self) -> Option<Label> {
        self.group.map(|group| group.label().into())
    }
}

/// The website's old links and where each leads: those that the plugin keeps as posts are renamed,
/// and those that the editors add, such as the old feed's.
#[halogen::resource(
    model = Redirect,
    policy = RedirectPolicy,
    without_tenant_scope,
    navigation_icon = Icon::ArrowRightLeft,
    record_title_attribute = Redirect::from_path,
    configuration = Placement
)]
impl<U: RedirectsUser> halogen::ResourceHooks for RedirectResource<U> {
    fn form(form: Form<Redirect>) -> Form<Redirect> {
        form.components((
            // Kept as Check a link reads a link, so that a reader's link finds it with its host, its
            // query string or a trailing slash.
            TextInput::new(Redirect::from_path)
                .label("Old link")
                .prefix_icon(Icon::Link)
                .placeholder("/posts/an-old-headline")
                .required()
                .max_length(512)
                .unique()
                .dehydrate_state_with(|link| match link {
                    Value::String(link) if !link.trim().is_empty() => Value::String(path_of(&link)),
                    other => other,
                }),
            TextInput::new(Redirect::to_path)
                .label("Leads to")
                .placeholder("/posts/the-new-headline")
                .required()
                .max_length(512)
                .starts_with(["/"]),
            Select::new(Redirect::status)
                .enum_options()
                .required()
                .default(RedirectStatus::MovedPermanently)
                .helper_text("301 unless the old link comes back."),
        ))
    }

    /// Newest first, which puts the links of the posts renamed last on top. A path tells case and
    /// accents apart, so the links are searched and sorted as written. A kept link shows its post's
    /// key, since a column can't read the title of another resource's record.
    fn table(table: Table<Redirect>) -> Table<Redirect> {
        table
            .columns((
                TextColumn::new(Redirect::from_path)
                    .label("Old link")
                    .searchable()
                    .without_search_folding()
                    .sortable()
                    .sort_collation(Collation::Binary)
                    .copyable(),
                TextColumn::new(Redirect::to_path)
                    .label("Leads to")
                    .searchable()
                    .without_search_folding(),
                TextColumn::new(Redirect::status)
                    .badge()
                    .labels(RedirectStatus::options())
                    .colors([(RedirectStatus::Found, Color::Warning)]),
                TextColumn::new(Redirect::post_id)
                    .label("Post")
                    .placeholder("Added by an editor"),
                TextColumn::new(Redirect::created_at).label("Kept").since().sortable(),
            ))
            .default_sort(Redirect::created_at, SortDirection::Desc)
    }
}
