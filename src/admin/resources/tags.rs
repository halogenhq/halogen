use halogen::Icon;
use halogen::form::{CheckboxList, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::Widgets;

use crate::admin::widgets::TagsOverview;
use crate::models::{Post, Tag, TagPolicy, User};

/// The posts a tag is on, as checkboxes of the posts that the post resource gives the user.
/// Tags are managed from a post's Tags tab, so the sidebar leaves them out.
#[halogen::resource(model = Tag, policy = TagPolicy, navigation_icon = Icon::Tags, navigation = false, record_title_attribute = "name")]
impl TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255).unique(),
            CheckboxList::belongs_to_many(Tag::posts, Post::title)
                .columns(2)
                .bulk_toggleable()
                .column_span_full(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::count(Tag::posts).label("Posts").numeric(0),
        ))
    }

    /// Above the list, how many tags its search finds, and above a tag's page, how many there are.
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<TagsOverview>()
    }
}
