//! A relation page whose manager has a visibility rule: a talk's programme is a page of its record, and a social has none.
//! No relation page of The Forge depends on its record, so the resource is this test's.

use app::models::{AgendaItem, Meetup, MeetupKind, MeetupPolicy, Role, User};
use halogen::SubNavigation;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::meetup;
use crate::support::{forge, staff};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "evenings")]
impl halogen::ResourceHooks for EveningResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.edit().relation::<SlotsRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Meetup::agenda_items, user = User)]
impl halogen::RelationManagerHooks for SlotsRelationManager {
    fn is_visible(owner: &Meetup, user: &User) -> bool {
        owner.kind != MeetupKind::Social && user.role != Role::Moderator
    }

    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
        form.components((TextInput::new(AgendaItem::title).required(),))
    }

    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
        table.columns((TextColumn::new(AgendaItem::title),))
    }
}

fn with_evenings() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = app::providers();
            providers.add(app::admin::panel().resource::<EveningResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_evenings)]
async fn a_relation_page_shows_for_the_owners_and_to_the_users_that_its_manager_shows_for(
    app: Application,
) -> laravel::Result<()> {
    forge().await?;
    let editor = staff(Role::Editor).await?;
    let talk = meetup("Rust Hanoi").await?;
    let mut social = meetup("Drinks").await?;
    social.update().kind(MeetupKind::Social).await?;
    let base = "/admin/forge/evenings";

    app.get(format!("{base}/{}/agenda-items", talk.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has_count("subNavigation", 2)
        .equals("subNavigation.1.url", format!("{base}/{}/agenda-items", talk.id));
    app.get(format!("{base}/{}/edit", social.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has_count("subNavigation", 1);
    app.get(format!("{base}/{}/agenda-items", social.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();

    let moderator = staff(Role::Moderator).await?;
    app.get(format!("{base}/{}/edit", talk.id))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .has_count("subNavigation", 1);
    app.get(format!("{base}/{}/agenda-items", talk.id))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    Ok(())
}
