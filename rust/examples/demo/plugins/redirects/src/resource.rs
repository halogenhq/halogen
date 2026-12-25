use halogen::form::{Form, Select, TextInput};
use halogen::table::{Collation, SortDirection, Table, TextColumn};
use halogen::{Color, HasOptions, Icon, Placement};
use serde_json::Value;

use crate::page::path_of;
use crate::{Redirect, RedirectPolicy, RedirectStatus, RedirectsUser};

/// The website's old links and where each leads: those that the plugin keeps as posts are renamed,
/// and those that the editors add, such as the old feed's.
#[halogen::resource(
    model = Redirect,
    policy = RedirectPolicy,
    without_tenant_scope,
    model_label = "redirect",
    plural_model_label = "redirects",
    navigation_label = "Redirects",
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
                .placeholder("/read/forge/an-old-headline")
                .required()
                .max_length(512)
                .unique()
                .dehydrate_state_with(|link| match link {
                    Value::String(link) if !link.trim().is_empty() => Value::String(path_of(&link)),
                    other => other,
                }),
            TextInput::new(Redirect::to_path)
                .label("Leads to")
                .placeholder("/read/forge/the-new-headline")
                .required()
                .max_length(512)
                .starts_with(["/"])
                // A browser reads these as another website's address.
                .doesnt_start_with(["//", "/\\"]),
            Select::new(Redirect::status)
                .label("Redirect status")
                .enum_options()
                .required()
                .default(RedirectStatus::MovedPermanently)
                .helper_text("301 unless the old link comes back"),
        ))
    }

    /// Newest first, which puts the links of the posts renamed last on top. A path tells case and
    /// accents apart, so the links are searched and sorted as written. The plugin adds the column of
    /// the post that kept the link, whose title the application reads.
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
                    .label("Redirect status")
                    .badge()
                    .labels(RedirectStatus::options())
                    .colors([(RedirectStatus::Found, Color::Warning)]),
                TextColumn::new(Redirect::created_at).label("Kept").since().sortable(),
            ))
            .default_sort(Redirect::created_at, SortDirection::Desc)
    }
}
