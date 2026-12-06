use halogen::Icon;
use halogen::action::{Actions, AttachAction, BulkActions, CreateAction, DetachAction, DetachBulkAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};

use crate::models::{Post, Tag};

/// A post's tags, which its edit page attaches, picked by handle or name, creates and detaches, one by
/// one or several at once when a post is retagged, keeping the tags themselves.
#[halogen::relation_manager(relationship = Post::tags, record_title_attribute = Tag::name, icon = Icon::Tags)]
impl TagsRelationManager {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255).unique(),
            TextInput::new(Tag::handle).required().alpha_num().unique(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::new(Tag::handle).prefix("#"),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        // Editors know a tag by its handle as often as by its name.
        actions
            .add::<CreateAction>()
            .add_with::<AttachAction>(|attach| attach.preload().search_columns([Tag::handle, Tag::name]))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
    }
}
