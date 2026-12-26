//! What a proposal's card shows of a call beside the record's fields: the join row of an attach and what a form takes
//! for its hooks. The Forge's assistant reaches neither, so the resources are this test's.

use app::admin::relation_managers::BeatsRelationManager;
use app::models::{Publication, Role, Subscriber, SubscriberPolicy, User, UserPolicy};
use halogen::ai::AiAccess;
use halogen::form::{Form, TextInput, Toggle};
use halogen::relation_manager::RelationManagers;
use halogen::schema::MessageStatus;
use halogen::table::{Table, TextColumn};
use halogen::testing::Reply;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::approvals::proposals;
use crate::support::{forge, staff};

/// What the form asks besides the reader's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ReaderInput {
    #[serde(default)]
    pub send_confirmation: bool,
}

#[halogen::resource(
    model = Subscriber,
    policy = SubscriberPolicy,
    user = User,
    slug = "readers",
    tenant = Publication,
    tenant_ownership_relationship = Subscriber::publication_id,
    input = ReaderInput
)]
impl halogen::ResourceHooks for ReaderResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((
            TextInput::new(Subscriber::email).required(),
            TextInput::new(Subscriber::first_name).required(),
            Toggle::new(ReaderInput::send_confirmation).label("Send the confirmation"),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email),))
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().create()
    }
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    without_tenant_scope,
    user = User,
    slug = "correspondents",
    model_label = "Correspondent",
    record_title_attribute = User::name
)]
impl halogen::ResourceHooks for CorrespondentResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<BeatsRelationManager>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().relation_manager::<BeatsRelationManager>()
    }
}

fn with_inputs() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<ReaderResource>()
                    .resource::<CorrespondentResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

// What the user approves runs, on the records that the card shows.
#[laravel::test(app = with_inputs)]
async fn an_approved_attach_and_detach_change_the_section_that_the_card_names(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let correspondent = create!(User::factory() { name: "Lan Phan" }).await?;
    let section = create!(app::models::Category::factory() { name: "Compilers", slug: "compilers" })
        .recycle(&forge)
        .await?;
    let change = |action: &str, key: Value| {
        json!({
            "resource": "correspondents",
            "relationship": "categories",
            "record": correspondent.id,
            "action": action,
            "keys": [key],
        })
    };
    let _provider = app.fake_assistant().script([
        Reply::call("run-action", change("attach", json!(section.id))),
        Reply::text("Added"),
        Reply::call("run-action", change("detach", json!("compilers"))),
        Reply::text("Removed"),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&admin);
    for (summary, linked) in [
        (
            "Add existing “Compilers” (Correspondent “Lan Phan”, Beats)",
            vec![section.id],
        ),
        ("Remove “Compilers” (Correspondent “Lan Phan”, Beats)", vec![]),
    ] {
        let asked = assistant.send("Go on").await;
        asked.assert_status(MessageStatus::AwaitingApproval);
        let proposal = &proposals(&asked)[0];
        assert_eq!(proposal.summary, summary);
        let url = proposal.records[0].url.as_deref().unwrap_or_default();
        assert!(url.ends_with("/categories?edit=compilers"), "{url}");
        assistant.approve(&asked).await;
        let held = correspondent.categories().query().get().await?;
        assert_eq!(held.iter().map(|category| category.id).collect::<Vec<_>>(), linked);
    }
    Ok(())
}

async fn inputs(app: &Application, user: &User, tool: &str, arguments: Value) -> laravel::Result<(String, Value)> {
    let _provider = app.fake_assistant().script([Reply::call(tool, arguments)]);
    let asked = app
        .halogen()
        .tenant(&forge().await?)
        .assistant(user)
        .send("Go on")
        .await;
    asked.assert_status(MessageStatus::AwaitingApproval);
    let proposal = &proposals(&asked)[0];
    Ok((proposal.summary.clone(), serde_json::to_value(&proposal.input)?))
}

#[laravel::test(app = with_inputs)]
async fn a_card_shows_what_the_form_takes_for_its_hooks(app: Application) -> laravel::Result<()> {
    let values = json!({ "email": "lan@example.com", "first_name": "Lan", "send_confirmation": true });
    let arguments = json!({ "resource": "readers", "values": values });
    let (_, shown) = inputs(&app, &staff(Role::Admin).await?, "create-record", arguments).await?;
    assert_eq!(
        shown,
        json!([{ "field": "send_confirmation", "label": "Send the confirmation", "value": true }])
    );
    Ok(())
}

#[laravel::test(app = with_inputs)]
async fn an_attachs_card_shows_the_join_rows_values(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let correspondent = create!(User::factory() { name: "Lan Phan" }).await?;
    let section = create!(app::models::Category::factory() { name: "Compilers" })
        .recycle(&forge)
        .await?;
    let arguments = json!({
        "resource": "correspondents",
        "relationship": "categories",
        "record": correspondent.id,
        "action": "attach",
        "keys": [section.id],
        "input": { "lead_editor": true },
    });
    let (summary, shown) = inputs(&app, &staff(Role::Admin).await?, "run-action", arguments).await?;
    assert_eq!(summary, "Add existing “Compilers” (Correspondent “Lan Phan”, Beats)");
    assert_eq!(shown[0]["field"], "lead_editor", "{shown}");
    assert_eq!(shown[0]["value"], true, "{shown}");
    Ok(())
}
