use crate::support::User;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

/// A label whose order a package keeps in a nullable column, as Spatie's tags do.
#[model]
pub struct Label {
    pub id: i64,
    pub name: String,
    pub order_column: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct LabelPolicy;

#[policy]
impl LabelPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _label: &Label) -> bool {
        true
    }

    pub fn delete(_user: &User, _label: &Label) -> bool {
        true
    }

    pub fn reorder(_user: &User) -> bool {
        true
    }
}

/// The labels in their order, which a reorder fills.
#[halogen::resource(model = Label, policy = LabelPolicy)]
impl halogen::ResourceHooks for LabelResource {
    fn form(form: Form<Label>) -> Form<Label> {
        form.components((TextInput::new(Label::name).required(),))
    }

    fn table(table: Table<Label>) -> Table<Label> {
        table
            .columns((TextColumn::new(Label::name),))
            .without_pagination()
            .default_sort(Label::order_column, SortDirection::Asc)
            .reorderable(Label::order_column)
    }
}
