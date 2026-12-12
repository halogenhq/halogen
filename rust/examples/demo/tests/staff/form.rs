//! The staff form: its vertical tabs, the password typed twice, the role that only admins set on a
//! create, the public avatar, the beats, and the View page that reads the form. A new colleague's
//! create is an invitation, which `invitations.rs` covers, and a role changes later through the
//! action that `roles.rs` covers.

use app::admin::resources::{StaffInput, StaffResource};
use app::models::{Category, Role, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::ActingAsStaff;
use crate::support::{Masthead, forge, staff};

/// A staff member's name, email and role, which the form requires.
fn member(name: &str, email: &str, role: Role) -> FormData<User> {
    FormData::new()
        .set(User::name, name)
        .set(User::email, email)
        .set(User::role, role)
}

#[laravel::test]
async fn the_form_reads_down_vertical_tabs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let tess = staff(Role::Author).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(tess.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    page.equals("resource.form.components.0.component", "Tabs")
        .equals("resource.form.components.0.vertical", true)
        .equals("resource.form.components.0.children.0.key", "profile")
        .equals("resource.form.components.0.children.0.icon", "user")
        .equals("resource.form.components.0.children.1.key", "security")
        .equals("resource.form.components.0.children.1.icon", "key-round")
        .equals("resource.form.components.0.children.2.key", "beats")
        .equals("resource.form.components.0.children.2.badgeCount", "categories")
        .equals("resource.form.components.0.children.1.children.1.heading", "API access")
        .assert_form_field_exists("password_confirmation")
        .assert_form_field_exists("categories");
    assert_eq!(page.form_field("email")["type"], "email");
    assert_eq!(page.form_field("role")["component"], "Select");

    // A field in a tab is validated and written as any other.
    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            tess.id,
            member("Tess", &tess.email, Role::Author).set(User::bio, "x".repeat(501)),
        )
        .acting_as_staff(&admin)
        .submitted_from(&app.halogen().tenant(&forge).edit_url::<StaffResource>(tess.id))
        .await
        .assert_redirect_back_with_errors(&["bio"]);
    Ok(())
}

#[laravel::test]
async fn staff_are_created_with_validation(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;

    app.halogen()
        .tenant(&forge)
        .store::<StaffResource>(FormData::new().set(User::name, "").set(User::email, "nope"))
        .acting_as_staff(&admin)
        .submitted_from("/admin/forge/staff/create")
        .await
        .assert_redirect_back_with_errors(&["name", "email"]);

    app.halogen()
        .tenant(&forge)
        .store::<StaffResource>(member("Taken", &admin.email, Role::Author))
        .acting_as_staff(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.halogen()
        .tenant(&forge)
        .store_raw::<StaffResource>(json!({
            "id": admin.id,
            "email_verified_at": "2026-01-01T00:00:00Z",
            "name": "Zed",
            "email": "zed@example.com",
            "role": "author",
            "password": "secret123",
            "password_confirmation": "secret123",
        }))
        .acting_as_staff(&admin)
        .await
        .assert_redirect_contains("/edit");

    let zed = User::first_where(User::email.eq("zed@example.com"))
        .await?
        .expect("zed was created");
    assert_ne!(zed.id, admin.id);
    assert_eq!(zed.role, Role::Author);
    assert!(zed.email_verified_at.is_none(), "email_verified_at isn't a form field");
    assert!(
        !laravel::hash::check("secret123", zed.password.as_ref()).await,
        "the create page sets no password: the invitee sets their own"
    );
    app.assert_database_has(
        "users",
        json!({ "id": admin.id, "name": admin.name, "email": admin.email }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_password_is_typed_twice_masked_and_hashed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;

    let pat =
        create!(User::factory().has(User::publications, &forge).author() { name: "Pat", email: "pat@example.com" })
            .await?;
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(pat.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    let password = edit.form_field("password");
    assert_eq!(
        (&password["component"], &password["type"]),
        (&json!("TextInput"), &json!("password"))
    );
    assert_eq!(password["revealable"], true);
    assert_eq!(password["minLength"], 8);
    let confirmation = edit.form_field("password_confirmation");
    assert_eq!(
        (&confirmation["label"], &confirmation["type"]),
        (&json!("Confirm password"), &json!("password"))
    );

    let update = |password: &str, confirmation: &str| {
        app.halogen().tenant(&forge).update::<StaffResource>(
            pat.id,
            member("Pat", "pat@example.com", Role::Author)
                .set(User::password, password)
                .set(StaffInput::password_confirmation, confirmation),
        )
    };
    // Longer than bcrypt hashes.
    let long = "a".repeat(73);
    for (password, confirmation) in [
        ("short", "short"),
        ("correct horse", "correct hoarse"),
        (&*long, &*long),
    ] {
        update(password, confirmation)
            .acting_as_staff(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["password"]);
    }

    update("correct horse", "correct horse")
        .acting_as_staff(&admin)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_missing(
        "users",
        json!({ "email": "pat@example.com", "password": "correct horse" }),
    )
    .await;
    let pat = User::find_or_fail(pat.id).await?;
    assert!(laravel::hash::check("correct horse", pat.password.as_ref()).await);

    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(pat.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .assert_form_field_exists("password_confirmation")
        .missing("record.password")
        .missing("record.password_confirmation");
    Ok(())
}

#[laravel::test]
async fn a_password_changes_only_when_filled_and_confirmed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let other = staff(Role::Author).await?;
    let edit = format!("/admin/forge/staff/{}/edit", other.id);
    let update = |password: &'static str, confirmation: &'static str| {
        app.halogen()
            .tenant(&forge)
            .update::<StaffResource>(
                other.id,
                member(&other.name, &other.email, Role::Author)
                    .set(User::password, password)
                    .set(StaffInput::password_confirmation, confirmation),
            )
            .acting_as_staff(&admin)
    };

    let before = User::find_or_fail(other.id).await?.password;
    update("", "").await.assert_redirect_to(&edit);
    let after = User::find_or_fail(other.id).await?.password;
    assert_eq!(
        after.as_ref(),
        before.as_ref(),
        "a blank password keeps the stored hash"
    );

    update("short", "short")
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);
    update("changed123", "nope")
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);
    update("changed123", "changed123").await.assert_redirect_to(&edit);
    let reloaded = User::find_or_fail(other.id).await?;
    assert!(laravel::hash::check("changed123", reloaded.password.as_ref()).await);
    Ok(())
}

#[laravel::test]
async fn only_admins_invite_staff_and_edit_another_admin(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;

    for member in [&masthead.editor, &masthead.viewer] {
        app.halogen()
            .tenant(&forge)
            .create::<StaffResource>()
            .acting_as_staff(member)
            .await
            .assert_forbidden();
    }
    let denied = app
        .halogen()
        .tenant(&forge)
        .store::<StaffResource>(member("New", "new@example.com", Role::Author))
        .acting_as_staff(&masthead.editor)
        .from("/admin/forge/staff")
        .await;
    denied.assert_redirect_to("/admin/forge/staff");
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_staff(&masthead.editor)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Only admins invite staff.");
    app.assert_database_missing("users", json!({ "email": "new@example.com" }))
        .await;

    let admin = &masthead.admin;
    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(admin.id)
        .acting_as_staff(&masthead.editor)
        .await
        .assert_forbidden();
    let denied = app
        .halogen()
        .tenant(&forge)
        .update::<StaffResource>(admin.id, member("Changed", "changed@example.com", Role::Admin))
        .acting_as_staff(&masthead.editor)
        .from("/admin/forge/staff")
        .await;
    denied.assert_redirect_to("/admin/forge/staff");
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_staff(&masthead.editor)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Only admins edit another admin.");
    app.assert_database_has(
        "users",
        json!({ "id": admin.id, "name": admin.name, "email": admin.email }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_writer_edits_their_own_record_but_not_their_role(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "Ann" }).await?;

    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(author.id)
        .acting_as_staff(&author)
        .await
        .assert_halogen()
        .assert_form_field_read_only("role")
        .equals("record.role", "author");
    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            author.id,
            member("Ann Pham", &author.email, Role::Admin).set(User::bio, "Writes about Rust."),
        )
        .acting_as_staff(&author)
        .await
        .assert_redirect_to(format!("/admin/forge/staff/{}/edit", author.id));
    let reloaded = User::find_or_fail(author.id).await?;
    assert_eq!(
        (reloaded.name.as_str(), reloaded.bio.as_deref(), reloaded.role),
        ("Ann Pham", Some("Writes about Rust."), Role::Author)
    );
    Ok(())
}

#[laravel::test]
async fn an_avatar_is_stored_on_the_public_disk(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    storage::fake("local")?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;

    // A new colleague sets their portrait themselves, once invited.
    let avatar = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(writer.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .form_field("avatar")
        .clone();
    assert_eq!(avatar["component"], "FileUpload");
    assert_eq!(avatar["image"], true);

    let uploaded = app
        .post("/admin/forge/uploads")
        .acting_as_staff(&admin)
        .header("accept", "application/json")
        .form([
            ("resource", "staff"),
            ("field", "avatar"),
            ("record", &writer.id.to_string()),
        ])
        .attach("file", Attachment::fake_image("portrait.png", 64, 64))
        .await;
    uploaded.assert_ok();
    let token = uploaded.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();
    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            writer.id,
            member(&writer.name, &writer.email, Role::Author).set(User::avatar, &token),
        )
        .acting_as_staff(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_to(format!("/admin/forge/staff/{}/edit", writer.id));
    let path = User::find_or_fail(writer.id)
        .await?
        .avatar
        .expect("the staff member has an avatar");
    assert!(path.starts_with("avatars/") && path.ends_with(".png"), "{path}");
    public.assert_exists(&path).await;

    // The website shows it too, so its preview is the file's public URL, never a signed one.
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(writer.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    let url = edit
        .prop("fileUrls.avatar")
        .and_then(|urls| urls[path.as_str()].as_str())
        .expect("the avatar's preview URL")
        .to_owned();
    assert!(url.ends_with(&path) && !url.contains("signature="), "{url}");
    Ok(())
}

#[laravel::test]
async fn beats_are_checked_from_the_categories(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let releases = create!(Category::factory() { name: "Releases", slug: "releases" })
        .recycle(&forge)
        .await?;

    let beats = app
        .halogen()
        .tenant(&forge)
        .create::<StaffResource>()
        .acting_as_staff(&staff(Role::Admin).await?)
        .await
        .assert_halogen()
        .form_field("categories")
        .clone();
    assert_eq!(beats["component"], "CheckboxList");
    assert_eq!(beats["label"], "Beats");
    // The magazine runs a few dozen sections, which a search narrows.
    assert_eq!(beats["searchable"], true);
    assert_eq!(beats["relationship"], json!({ "titleAttribute": "name" }));

    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            writer.id,
            member(&writer.name, &writer.email, Role::Author)
                .set_relationship(User::categories, [news.id, releases.id]),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/staff/{}/edit", writer.id));
    let mut covered: Vec<String> = writer
        .categories()
        .get()
        .await?
        .into_iter()
        .map(|category| category.name)
        .collect();
    covered.sort();
    assert_eq!(covered, ["News", "Releases"]);

    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            writer.id,
            member(&writer.name, &writer.email, Role::Author).set_relationship(User::categories, [releases.id]),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let covered: Vec<i64> = writer
        .categories()
        .get()
        .await?
        .iter()
        .map(|category| category.id)
        .collect();
    assert_eq!(covered, [releases.id]);
    Ok(())
}

#[laravel::test]
async fn the_view_page_tells_when_the_email_was_verified(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let colleague = staff(Role::Author).await?;

    app.halogen()
        .tenant(&forge)
        .show::<StaffResource>(colleague.id)
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View")
        .has("record.email")
        .has("record.email_verified_at")
        .missing("record.password_confirmation");
    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(colleague.id)
        .acting_as_staff(&staff(Role::Admin).await?)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .has("record.email")
        .missing("record.email_verified_at");
    // Viewers write nothing.
    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(colleague.id)
        .acting_as_staff(&viewer)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_time_zone_is_found_among_every_zone_as_the_admin_types(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let dung = staff(Role::Viewer).await?;
    let found = app
        .halogen()
        .tenant(&forge)
        .search("sao pa")
        .options::<StaffResource>("timezone")
        .acting_as_staff(&admin)
        .await
        .assert_options();
    let found: Vec<_> = found
        .iter()
        .map(|option| (option.value.as_str(), option.label.as_str()))
        .collect();
    assert_eq!(found, [("America/Sao_Paulo", "America/Sao Paulo")]);

    // The edit page names the zone that the member keeps before any search.
    dung.clone()
        .update()
        .timezone(Some("America/Sao_Paulo".to_owned()))
        .await?;
    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(dung.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .equals("optionLabels.timezone", "America/Sao Paulo");
    Ok(())
}

#[laravel::test]
async fn a_staff_member_away_from_the_newsroom_gets_their_time_zone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let dung = staff(Role::Viewer).await?;
    let update = |zone: Option<&str>| {
        app.halogen()
            .tenant(&forge)
            .update::<StaffResource>(
                dung.id,
                member("Dung", &dung.email, Role::Viewer).set(User::timezone, zone.map(str::to_owned)),
            )
            .acting_as_staff(&admin)
    };

    update(Some("Mars/Olympus"))
        .await
        .assert_unprocessable()
        .assert_invalid(&["timezone"]);
    update(Some("Europe/Berlin")).await.assert_redirect();
    assert_eq!(
        User::find_or_fail(dung.id).await?.timezone.as_deref(),
        Some("Europe/Berlin")
    );
    // Back on the newsroom's zone.
    update(None).await.assert_redirect();
    assert_eq!(User::find_or_fail(dung.id).await?.timezone, None);
    Ok(())
}

#[laravel::test]
async fn the_password_section_saves_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let tess = create!(User::factory().has(User::publications, &forge).author() { name: "Tess" }).await?;
    let edit = app.halogen().tenant(&forge).edit_url::<StaffResource>(tess.id);
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(tess.id)
        .acting_as_staff(&admin)
        .await;
    let page = page.assert_halogen();
    let security = page
        .prop("resource.form.components.0.children.1.children.0")
        .expect("the Security tab's section");
    assert_eq!(
        (&security["heading"], &security["footerActions"]),
        (&json!("Password"), &json!(["saveSection"]))
    );
    let opened = page
        .prop("record.version")
        .cloned()
        .expect("the edit page's record has a version");

    // The section sends its own fields with the version, and the page stays on the edit page.
    let save = |password: &str, version: &serde_json::Value| {
        app.patch(format!(
            "{}?_section=1",
            app.halogen().tenant(&forge).show_url::<StaffResource>(tess.id)
        ))
        .json(json!({ "password": password, "password_confirmation": password, "version": version }))
        .acting_as_staff(&admin)
    };
    save("correct horse", &opened)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_notified(Status::Success, "Staff member saved");
    let saved = User::find_or_fail(tess.id).await?;
    assert!(laravel::hash::check("correct horse", saved.password.as_ref()).await);
    assert_eq!(
        (saved.name.as_str(), saved.role),
        ("Tess", Role::Author),
        "the other fields keep their values"
    );

    // A section save from a page that another save overtook writes nothing.
    save("battery staple", &opened)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.version", json!(saved.updated_at))
        .missing_flash("toasts");
    let kept = User::find_or_fail(tess.id).await?;
    assert!(laravel::hash::check("correct horse", kept.password.as_ref()).await);
    Ok(())
}
