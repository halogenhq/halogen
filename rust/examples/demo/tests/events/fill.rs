//! What `mutate_before_fill` shows of a meetup, wherever the form takes the record's values: its edit page, a conflict of
//! two saves and the record that a program reads. No form of The Forge masks or converts a value, so the resource is
//! this test's.

use app::models::{Meetup, MeetupPolicy, Role, User};
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::form::{Form, FormData, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

/// Its form asks for the price in thousands of dong, and tells nobody why a meetup was cancelled.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "box-offices")]
impl halogen::ResourceHooks for BoxOfficeResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            TextInput::new(Meetup::price),
            TextInput::new(Meetup::keywords),
            TextInput::new(Meetup::reserved_seats),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    async fn mutate_before_fill(data: &mut FormData<Meetup>, meetup: &Meetup, _user: &User) -> laravel::Result<()> {
        data.insert(Meetup::price, meetup.price.map(|price| price / 1_000));
        data.insert(Meetup::keywords, Some("withheld".to_owned()));
        Ok(())
    }

    async fn mutate_before_save(
        data: &mut FormData<Meetup>,
        meetup: &Meetup,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        if let Some(price) = data.get(Meetup::price) {
            data.insert(Meetup::price, price.map(|price| price * 1_000));
        }
        data.insert(Meetup::keywords, meetup.keywords.clone());
        Ok(())
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().without_fields([Meetup::reserved_seats])
    }
}

fn with_box_offices() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<BoxOfficeResource>());
            providers.add(app::write::panel());
        })
        .create()
}

async fn sold_out() -> laravel::Result<Meetup> {
    let mut meetup = meetup("Rust Hanoi").await?;
    meetup
        .update()
        .price(Some(150_000))
        .keywords(Some("rust, hanoi".to_owned()))
        .await?;
    Ok(meetup)
}

#[laravel::test(app = with_box_offices)]
async fn a_conflict_holds_the_values_as_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = sold_out().await?;
    let save = async |values: Value, version: &str| {
        app.halogen()
            .tenant(&forge)
            .versions([(meetup.id, version)])
            .update_raw::<BoxOfficeResource>(meetup.id, values)
            .acting_as_past_challenge(&editor)
            .from(&format!("/admin/forge/box-offices/{}/edit", meetup.id))
            .follow_redirects()
            .await
            .assert_halogen()
    };

    let conflict = save(json!({ "title": "Mine", "price": 150, "reserved_seats": 0 }), "stale").await;
    let flash = serde_json::to_value(&conflict.page().flash)?;
    let (theirs, version) = (&flash["conflict"]["theirs"], &flash["conflict"]["version"]);
    assert_eq!(
        (&theirs["price"], &theirs["keywords"]),
        (&json!(150), &json!("withheld"))
    );
    assert!(!flash.to_string().contains("hanoi\""), "the conflict tells {flash}");

    // The form takes their price for the one that the user didn't change, and sends it back.
    let mut merged = theirs.clone();
    merged["title"] = json!("Mine");
    save(merged, version.as_str().expect("the record's version")).await;
    let saved = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!((saved.title.as_str(), saved.price), ("Mine", Some(150_000)));
    assert_eq!(saved.keywords.as_deref(), Some("rust, hanoi"));
    Ok(())
}

/// An access that keeps a field out reads the others again from the model.
#[laravel::test(app = with_box_offices)]
async fn a_program_reads_no_value_that_the_fill_masks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = sold_out().await?;
    let read = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read])
        .tool(Tool::GetRecord, json!({ "resource": "box-offices", "key": meetup.id }))
        .await;
    read.assert_ok();
    let record = read.structured()["attributes"].clone();
    assert_eq!(record["title"], "Rust Hanoi");
    assert!(!record.to_string().contains("rust, hanoi"), "an agent reads {record}");
    Ok(())
}
