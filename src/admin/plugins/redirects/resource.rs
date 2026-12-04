use halogen::form::{Form, Select, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::{Color, HasOptions, Icon};
use laravel::validation::Rule;

use crate::models::{Post, Redirect, RedirectPolicy, RedirectStatus};

/// The website's old links and where each leads: those that the plugin keeps as posts are renamed,
/// and those that the editors add, such as the old feed's.
#[halogen::resource(
    model = Redirect,
    policy = RedirectPolicy,
    navigation_icon = Icon::ArrowRightLeft,
    navigation_group = "Administration",
    record_title_attribute = "from_path"
)]
impl RedirectResource {
    fn form(form: Form<Redirect>) -> Form<Redirect> {
        form.components((
            TextInput::new(Redirect::from_path)
                .label("Old link")
                .prefix_icon(Icon::Link)
                .placeholder("/posts/an-old-headline")
                .required()
                .max_length(255)
                .rule(Rule::starts_with(["/"]))
                .unique(),
            TextInput::new(Redirect::to_path)
                .label("Leads to")
                .placeholder("/posts/the-new-headline")
                .required()
                .max_length(255)
                .rule(Rule::starts_with(["/"])),
            Select::new(Redirect::status)
                .enum_options()
                .required()
                .default(RedirectStatus::MovedPermanently)
                .helper_text("301 unless the old link comes back."),
        ))
    }

    /// Newest first, which puts the links of the posts renamed last on top.
    fn table(table: Table<Redirect>) -> Table<Redirect> {
        table
            .columns((
                TextColumn::new(Redirect::from_path)
                    .label("Old link")
                    .searchable()
                    .copyable(),
                TextColumn::new(Redirect::to_path).label("Leads to").searchable(),
                TextColumn::new(Redirect::status)
                    .badge()
                    .labels(RedirectStatus::options())
                    .colors([(RedirectStatus::Found, Color::Warning)]),
                TextColumn::relationship(Redirect::post, Post::title)
                    .label("Post")
                    .placeholder("Added by an editor"),
                TextColumn::new(Redirect::created_at).label("Kept").since().sortable(),
            ))
            .default_sort(Redirect::created_at, SortDirection::Desc)
    }
}
