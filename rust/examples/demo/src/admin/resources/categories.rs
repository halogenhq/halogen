use halogen::action::{ActionGroup, Actions, ClientAction, DeleteAction, EditAction, UrlAction, ViewAction};
use halogen::form::{ColorPicker, Derive, Form, IconPicker, RuleKind, Select, TextInput};
use halogen::table::{ColorColumn, IconColumn, SortDirection, SparklineColumn, Table, TextColumn};
use halogen::widgets::Interval;
use halogen::{Icon, ResourcePage, SubNavigation};

use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::relation_managers::SectionCommentsRelationManager;
use crate::admin::resources::PostResource;
use crate::models::{Category, CategoryPolicy, Post, Publication};

/// The magazine's sections, in a tree. A section is a few fields, so the list creates and edits
/// them in its modal, with no page of their own. Sections file the posts, so the newsroom finds
/// them under Posts.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    model_label = Newsroom::CategoriesModel,
    plural_model_label = Newsroom::CategoriesPlural,
    navigation_label = Newsroom::CategoriesNavigation,
    tenant = Publication,
    tenant_ownership_relationship = Category::publication_id,
    simple,
    navigation_icon = Icon::Folder,
    navigation_group = Desk::Newsroom,
    navigation_sort = 3,
    navigation_parent_item = PostResource,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    /// Sections under different parents may share a name, as News › Releases and Events › Releases
    /// do, so only the top-level ones need their own. The slug is the section's URL on the website,
    /// clear of its reserved paths.
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name)
                .required()
                .max_length(255)
                .unique_where(|rule| rule.filter(Category::parent_id.is_null()))
                .validation_message(RuleKind::Unique, Newsroom::CategoryNameTaken),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .hint(Newsroom::CategorySlugHint)
                // A renamed section takes a slug of its new name again.
                .hint_client_action(ClientAction::set(
                    Newsroom::GenerateSlug,
                    Category::slug,
                    Category::name,
                    Derive::Slug,
                ))
                .prefix("/categories/")
                .required()
                .max_length(255)
                // What a name's slug writes: the lowercase letters, marks and digits of any script.
                .regex(r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$")
                .not_one_of(["feed", "search", "admin"])
                .unique()
                .live_validation(),
            // Sections nest, so an editor picks the parent in the tree of the sections, which leaves out
            // the category itself and those under it.
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label(Newsroom::CategoryParent)
                .ignore_record(),
            // The website's theme holds a palette of accents, which a new section picks from.
            ColorPicker::new(Category::color)
                .swatches([
                    "#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#0d9488", "#ea580c", "#db2777",
                ])
                .helper_text(Newsroom::CategoryColorHelp),
            IconPicker::new(Category::icon).helper_text(Newsroom::CategoryIconHelp),
        ))
    }

    /// The section's icon leads its row, as in the website's menu. Its accent shows as its swatch, and a designer copies it into the website's theme.
    /// The magazine has a handful of sections, so the list shows them all on one page, and the
    /// browser sorts and searches them without asking the server. An editor sees which sections went
    /// quiet in the last twelve weeks. The list keeps the menu's order, which the editors change by
    /// dragging a section's row.
    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                IconColumn::new(Category::icon),
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::new(Category::slug),
                ColorColumn::new(Category::color)
                    .label(Newsroom::CategoryAccent)
                    .copyable(),
                TextColumn::count(Category::posts)
                    .label(Newsroom::CategoryPosts)
                    .sortable(),
                SparklineColumn::trend(Category::posts, Post::published_at)
                    .per(Interval::Week)
                    .last(12)
                    .label(Newsroom::CategoryPostsPerWeek),
            ))
            .client_side()
            .default_sort(Category::position, SortDirection::Asc)
            .reorderable(Category::position)
    }

    /// A category shows little, so its row opens it in a modal rather than on its own page, as its
    /// edit does. Its Comments lead to the readers' comments on the section's posts.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| definition.in_modal())
                .add_url(
                    UrlAction::new("Comments")
                        .label(Newsroom::CommentsNavigation)
                        .icon(Icon::MessageSquare)
                        .url_with(|category: &Category| {
                            let section = CategoryResource::url(ResourcePage::View(&category.slug)).ok()?;
                            Some(format!("{section}/comments"))
                        }),
                )
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }

    /// A section's page and the readers' comments on its posts, which its editor moderates there.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().relation::<SectionCommentsRelationManager>()
    }
}
