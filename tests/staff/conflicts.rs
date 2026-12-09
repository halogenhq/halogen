//! Stale saves of a staff record (D24), whose version is its `updated_at`: the save that another
//! overtook writes nothing, and the edit page receives what it shows of the current record.

use crate::support::{ActingAsStaff, forge};
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_conflict_holds_only_what_the_edit_page_shows(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let tess =
        create!(User::factory().has(User::publications, &forge).author() { name: "Tess", api_token: "tok_secret" })
            .await?;
    let edit = app.halogen().tenant(&forge).edit_url::<StaffResource>(tess.id);
    let opened = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(tess.id)
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .prop("record.version")
        .cloned()
        .expect("the edit page's record has a version");
    let save = |name: &str| {
        FormData::new()
            .set(User::name, name)
            .set(User::email, &tess.email)
            .set(User::role, Role::Author)
            .version(opened.clone())
    };

    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(tess.id, save("Tessa"))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(&edit);

    let page = app
        .halogen()
        .tenant(&forge)
        .update::<StaffResource>(tess.id, save("Tess Two"))
        .acting_as_staff(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen();
    page.component("Halogen/Resources/Edit")
        .flash("conflict.theirs.name", "Tessa")
        .missing_flash("toasts");
    let mut theirs: Vec<&String> = page.page().flash["conflict"]["theirs"]
        .as_object()
        .expect("their values")
        .keys()
        .collect();
    theirs.sort();
    assert_eq!(
        theirs,
        ["avatar", "bio", "categories", "email", "id", "name", "role", "timezone"],
        "the edit page's attributes for an editor, without its passwords or the API token, which only admins see"
    );
    assert_eq!(User::find_or_fail(tess.id).await?.name, "Tessa");
    Ok(())
}
