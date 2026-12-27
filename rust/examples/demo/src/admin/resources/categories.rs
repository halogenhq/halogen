use halogen::action::{ActionGroup, Actions, ClientAction, DeleteAction, EditAction, UrlAction, ViewAction};
use halogen::ai::AiAccess;
use halogen::form::{ColorPicker, Derive, Form, IconPicker, RuleKind, Select, TextInput};
use halogen::table::{ColorColumn, IconColumn, SortDirection, SparklineColumn, Table, TextColumn};
use halogen::widgets::Interval;
use halogen::{Icon, SubNavigation};

use crate::admin::navigation::Desk;
use crate::admin::relation_managers::SectionCommentsRelationManager;
use crate::admin::resources::PostResource;
use crate::models::{Category, CategoryPolicy, Post, Publication};

/// The magazine's sections, in a tree. A section is a few fields, so the list creates and edits
/// them in its modal, with no page of their own. Sections file the posts, so the newsroom finds
/// them under Posts.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    model_label = "category",
    plural_model_label = "categories",
    navigation_label = "Categories",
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
                .validation_message(RuleKind::Unique, "Another category already uses this :attribute"),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .hint("Created from the name")
                // A renamed section takes a slug of its new name again.
                .hint_client_action(ClientAction::set(
                    "Generate from name",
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
                .label("Parent")
                .ignore_record(),
            // The website's theme holds a palette of accents, which a new section picks from.
            ColorPicker::new(Category::color).swatches([
                "#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#0d9488", "#ea580c", "#db2777",
            ]),
            IconPicker::new(Category::icon).helper_text("Shown in the website's menu"),
        ))
    }

    /// The section's icon leads its row, as in the website's menu. Its accent shows as its swatch, and a designer copies it into the website's theme.
    /// The magazine has a handful of sections, so the list shows them all on one page, and the
    /// browser sorts and searches them without asking the server. An editor sees which sections went
    /// quiet in the last twelve weeks. The list shows the sections as the menu does, in two levels, and
    /// the staff drag a section to its place.
    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                IconColumn::new(Category::icon),
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::new(Category::slug).searchable_individually(),
                ColorColumn::new(Category::color).label("Accent").copyable(),
                TextColumn::count(Category::posts).label("Posts").sortable(),
                SparklineColumn::trend(Category::posts, Post::published_at)
                    .per(Interval::Week)
                    .last(12)
                    .label("Posts per week"),
            ))
            .client_side()
            .default_sort(Category::position, SortDirection::Asc)
            .reorderable(Category::position)
            .tree(Category::parent_id)
            .max_depth(2)
    }

    /// A category shows little, so its row opens it in a modal rather than on its own page, as its
    /// edit does. Its Comments lead to the readers' comments on the section's posts.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| definition.in_modal())
                .add_url(
                    UrlAction::new("Comments")
                        .label("Comments")
                        .icon(Icon::MessageSquare)
                        .url_with(|category: &Category| {
                            CategoryResource::relation_url::<SectionCommentsRelationManager>(&category.slug).ok()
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

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}
