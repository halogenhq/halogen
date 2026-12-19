use halogen::Icon;
use halogen::action::{Actions, AttachAction, BulkActions, CreateAction, DetachAction, DetachBulkAction, EditAction};
use halogen::form::{Form, FormData, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};
use laravel::model::create;

use crate::admin::newsroom::Newsroom;
use crate::models::{Post, Publication, Tag, User};

/// A post's tags, which its edit page attaches, picked by handle or name, creates and detaches, one by
/// one or several at once when a post is retagged, keeping the tags themselves. A tag typed here that
/// the magazine has already is that tag, which the post takes, where the Tags list refuses it as
/// taken.
#[halogen::relation_manager(
    relationship = Post::tags,
    title = Newsroom::PostTags,
    record_title_attribute = Tag::name,
    icon = Icon::Tags
)]
impl halogen::RelationManagerHooks for TagsRelationManager {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name)
                .label(Newsroom::TagName)
                .required()
                .max_length(255),
            TextInput::new(Tag::handle)
                .label(Newsroom::TagHandle)
                .required()
                .alpha_num(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name)
                .label(Newsroom::TagName)
                .sortable()
                .searchable(),
            TextColumn::new(Tag::handle).label(Newsroom::TagHandle).prefix("#"),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        // Editors know a tag by its handle as often as by its name.
        actions
            .add_with::<CreateAction>(CreateAction::create_with(Self::reuse_tag))
            .add_with::<AttachAction>(|attach| attach.preload().search_columns([Tag::handle, Tag::name]))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
    }
}

impl TagsRelationManager {
    /// An editor retagging a post types the tag they mean: one that the post's title has by that handle, or
    /// else by that name, is the tag they get, rather than a second one.
    async fn reuse_tag(data: FormData<Tag>, _user: &User) -> laravel::Result<Tag> {
        let publication = halogen::tenancy::key::<Publication>()?;
        let name = data.get(Tag::name).unwrap_or_default();
        let handle = data.get(Tag::handle).unwrap_or_default().to_lowercase();
        let ours = || Tag::query().filter(Tag::publication_id.eq(publication));
        if let Some(tag) = ours().filter(Tag::handle.eq(handle.as_str())).first().await? {
            return Ok(tag);
        }
        if let Some(tag) = ours().filter(Tag::name.eq(name.as_str())).first().await? {
            return Ok(tag);
        }
        create!(Tag {
            publication_id: publication,
            name,
            handle
        })
        .await
    }
}
