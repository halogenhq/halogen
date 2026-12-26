//! Two fields on one column, which The Forge places nowhere: each of its forms shows one field for a column on both
//! pages. A drawers panel of this test's own gives the create page and the edit page each their own select of a
//! section's parent and of its color.

use app::models::{Category, Role, User};
use halogen::form::{Form, Operation, Select, TextInput};
use halogen::schema::props::OptionLabel;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

pub struct DrawerPolicy;

impl DrawerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn delete(_user: &User, _category: &Category) -> bool {
        false
    }
}

#[halogen::resource(model = Category, policy = DrawerPolicy, user = User, slug = "drawers", without_tenant_scope)]
impl halogen::ResourceHooks for DrawerResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
            Select::relationship(Category::parent_id, Category::name)
                .scope(|query| query.filter(Category::name.eq("Kiln")))
                .create_option_form()
                .visible_on(Operation::Create),
            Select::relationship(Category::parent_id, Category::name)
                .scope(|query| query.filter(Category::name.eq("Anvil")))
                .table_select::<DrawerResource>()
                .hidden_on(Operation::Create),
            Select::new(Category::color)
                .search_results_with(|_search| async { Ok([("#c9f31d", "Chlorine, in print")]) })
                .option_label_with(|_color: String| async { Ok(Some("Chlorine, in print")) })
                .hidden_on(Operation::Create),
            Select::new(Category::color)
                .search_results_with(|_search| async { Ok([("#c9f31d", "Chlorine, in draft")]) })
                .option_label_with(|_color: String| async { Ok(Some("Chlorine, in draft")) })
                .default("#c9f31d")
                .visible_on(Operation::Create),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

/// The drawers' panel, beside the staff's and the contributors'.
pub struct Drawers;

impl PanelId for Drawers {
    const ID: &'static str = "drawers";
}

fn with_drawers() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Drawers>()
                    .path("/desk")
                    .renderer::<React>()
                    .resource::<DrawerResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_drawers)]
async fn each_page_asks_and_shows_its_own_of_two_fields_on_one_column(app: Application) -> laravel::Result<()> {
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    let kiln = create!(Category::factory() { name: "Kiln", slug: "kiln" })
        .recycle(&forge)
        .await?;
    let anvil = create!(Category::factory() { name: "Anvil", slug: "anvil" })
        .recycle(&forge)
        .await?;
    let tongs = create!(Category::factory() { name: "Tongs", slug: "tongs", parent: &anvil, color: "#c9f31d" })
        .recycle(&forge)
        .await?;
    let on_create = || app.halogen::<User>().panel::<Drawers>();
    let on_edit = || on_create().query([("record", "tongs")]);

    for (desk, parent, color) in [
        (on_create(), "Kiln", "Chlorine, in draft"),
        (on_edit(), "Anvil", "Chlorine, in print"),
    ] {
        let parents = desk
            .options::<DrawerResource>(Category::parent_id)
            .acting_as(&editor)
            .await
            .assert_options();
        let colors = desk
            .options::<DrawerResource>(Category::color)
            .acting_as(&editor)
            .await
            .assert_options();
        assert_eq!(
            parents.iter().map(|option| option.label.as_str()).collect::<Vec<_>>(),
            [parent]
        );
        assert_eq!(
            colors.iter().map(|option| option.label.as_str()).collect::<Vec<_>>(),
            [color]
        );
    }

    // The create page's select creates a record, and the edit page's chooses from the table.
    for (desk, creates, chooses) in [(on_create(), 200, 403), (on_edit(), 403, 200)] {
        desk.option_form::<DrawerResource>(Category::parent_id)
            .acting_as(&editor)
            .await
            .assert_status(creates);
        desk.select_table::<DrawerResource>(Category::parent_id)
            .acting_as(&editor)
            .await
            .assert_status(chooses);
    }
    let modal = on_create()
        .option_form::<DrawerResource>(Category::parent_id)
        .acting_as(&editor)
        .await
        .assert_option_form();
    assert_eq!(
        modal.option_labels.0["color"],
        OptionLabel::Label("Chlorine, in draft".to_owned())
    );

    let create = on_create()
        .create::<DrawerResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    let edit = on_create()
        .edit::<DrawerResource>("tongs")
        .acting_as(&editor)
        .await
        .assert_halogen();
    for page in [&create, &edit] {
        page.equals("resource.form.components.2.createOptionForm", true)
            .missing("resource.form.components.2.tableSelect")
            .missing("resource.form.components.3.createOptionForm")
            .equals("resource.form.components.3.tableSelect", true);
    }
    create.equals("optionLabels", json!({ "color": "Chlorine, in draft" }));
    edit.equals(
        "optionLabels",
        json!({ "color": "Chlorine, in print", "parent_id": "Anvil" }),
    );

    // A save takes what its own page's select offers.
    let save = |parent: i64| {
        let input = FormData::new()
            .set(Category::name, "Kiln")
            .set(Category::slug, "kiln")
            .set(Category::parent_id, Some(parent));
        on_create()
            .update::<DrawerResource>("kiln", input)
            .acting_as(&editor)
            .header("accept", "application/json")
    };
    save(tongs.id)
        .await
        .assert_unprocessable()
        .assert_invalid(&["parent_id"]);
    save(anvil.id).await.assert_redirect();
    assert_eq!(Category::find_or_fail(kiln.id).await?.parent_id, Some(anvil.id));
    Ok(())
}
