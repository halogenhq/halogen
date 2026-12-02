use app::models::{Category, CategoryPolicy, User};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Panel, any_user};

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, slug = "unlabeled-categories")]
impl UnlabeledCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().label(""),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name),
            TextColumn::new(Category::slug).label(" "),
        ))
    }
}

#[test]
#[should_panic(
    expected = "UnlabeledCategoryResource has an empty label on the form's `name` (TextInput), the column `slug`"
)]
fn an_empty_label_fails_at_boot_naming_the_resource_and_the_field() {
    let _ = Panel::<User>::new(any_user).resource(UnlabeledCategoryResource::new());
}
