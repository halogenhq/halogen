use halogen::export::{ExportAction, ExportColumn, Xlsx};
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, record_title_attribute = User::name)]
impl halogen::ResourceHooks for UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required(),
            TextInput::new(User::email).email().required(),
            DateTimePicker::new(User::email_verified_at),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::name).searchable(),
            TextColumn::new(User::email).searchable(),
        ))
    }

    /// The list as an Excel workbook of the table's columns and the model's other columns, which the queue writes and a notification links to.
    fn export(action: ExportAction<User>) -> ExportAction<User> {
        action
            .columns((
                ExportColumn::new(User::id),
                ExportColumn::new(User::email_verified_at),
                ExportColumn::new(User::created_at),
                ExportColumn::new(User::updated_at),
            ))
            .formats(Xlsx)
    }

    /// Rows of a CSV file, each written through the form as the create page writes it.
    fn import(action: ImportAction<User>) -> ImportAction<User> {
        action.columns([
            ImportColumn::new(User::name).required_mapping(),
            ImportColumn::new(User::email).required_mapping(),
            ImportColumn::new(User::email_verified_at),
        ])
    }
}
