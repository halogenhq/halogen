use halogen::Icon;
use halogen::action::{Actions, AttachAction, BulkActions, DetachAction, DetachBulkAction, EditAction};
use halogen::form::{DatePicker, Form, TextInput, Toggle};
use halogen::relation_manager::HeaderActions;
use halogen::table::{IconColumn, Table, TextColumn};

use crate::admin::newsroom::Newsroom;
use crate::models::{Beat, Category, User};

/// A staff member's beats: the sections they cover, each with whether they lead its editors and since
/// when they cover it, which the beat's join row holds. An editor attaches a section from the title's
/// sections, saying both as it does, changes both in a beat's Edit modal beside the section's own
/// fields, and detaches one, keeping the section itself.
#[halogen::relation_manager(
    relationship = User::categories,
    record_title_attribute = Category::name,
    title = Newsroom::StaffBeats,
    icon = Icon::Folder
)]
impl halogen::RelationManagerHooks for BeatsRelationManager {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug).required().max_length(255),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            IconColumn::join_row(Beat::lead_editor).boolean(),
            TextColumn::join_row(Beat::since)
                .date()
                .placeholder(Newsroom::StaffNotRecorded),
        ))
    }

    fn join_row_form(form: Form<Beat>) -> Form<Beat> {
        form.components((
            Toggle::new(Beat::lead_editor),
            DatePicker::new(Beat::since).label(Newsroom::StaffCoveringSince),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        // A title runs a few dozen sections, which the picker lists as it opens. Two under different
        // parents may share a name, so the sections' own table tells them apart by their slug.
        actions.add_with::<AttachAction>(|attach| attach.preload().pick_from_table())
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
    }
}
