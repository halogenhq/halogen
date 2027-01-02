//! The header of a record page: the actions that it alone shows run on the record at its resource's own
//! address, under their own policy and in the resource's scope, beside a link, a subheading and the widgets
//! above and below the page's content.

use app::models::{Role, User, UserPolicy};
use halogen::action::{ActionGroup, Actions, DeleteAction, ResourceAction, UrlAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, Widgets};
use halogen::{Action, ActionDefinition, ActionResult, Input, SubNavigation};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::support::{forge, staff};

#[halogen::resource(model = User, policy = UserPolicy, without_tenant_scope, user = User, slug = "colleagues")]
impl halogen::ResourceHooks for ColleagueResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }

    // Nobody reaches a viewer.
    fn query(query: Builder<User>, _user: Option<&User>, _: &()) -> Builder<User> {
        query.filter(User::role.ne(Role::Viewer))
    }

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().page::<DutiesPage>()
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct Duties {
    pub name: String,
}

#[halogen::page(resource = ColleagueResource, title = "Duties")]
impl halogen::RecordPage for DutiesPage {
    fn components(form: Form<Duties>) -> Form<Duties> {
        form.components((TextInput::new(Duties::name),))
    }

    async fn mount(_user: &User, colleague: &User) -> laravel::Result<Duties> {
        Ok(Duties {
            name: colleague.name.clone(),
        })
    }

    fn subheading(_user: &User, _colleague: &User, duties: &Duties) -> Option<String> {
        Some(format!("What {} covers", duties.name))
    }

    fn header_actions(actions: Actions<ColleagueResource>) -> Actions<ColleagueResource> {
        actions
            .add::<Rename>()
            .add_url(UrlAction::new("Write to").url_with(|colleague: &User| format!("mailto:{}", colleague.email)))
            .group(ActionGroup::new().add::<DeleteAction>())
            .add_resource_action::<CallMeeting>()
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<Reach>(|widget| widget.eager())
    }
}

#[derive(Input, Serialize, Deserialize)]
struct RenameInput {
    name: String,
}

#[derive(Action)]
struct Rename;

impl Action for Rename {
    type Model = User;
    type User = User;
    type Input = RenameInput;

    fn definition(definition: ActionDefinition<User, RenameInput>) -> ActionDefinition<User, RenameInput> {
        definition.schema((TextInput::new(RenameInput::name).required(),))
    }

    async fn authorize(user: &User, colleague: &User) -> laravel::Result<Access> {
        Ok(UserPolicy::update(user, colleague))
    }

    async fn handle(colleague: &mut User, _user: &User, input: RenameInput) -> laravel::Result<ActionResult> {
        colleague.update().name(input.name).await?;
        Ok(ActionResult::success("Renamed"))
    }
}

#[derive(Action)]
struct CallMeeting;

impl ResourceAction<ColleagueResource> for CallMeeting {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Called"))
    }
}

#[derive(Widget)]
struct Reach;

impl Widget for Reach {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let key = context.record_key().unwrap_or_default().to_owned();
        Ok(StatsOverviewWidget::new([Stat::new("Record", key)]))
    }
}

fn directory() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = app::providers();
            providers.add(app::admin::panel().resource::<ColleagueResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = directory)]
async fn a_record_page_shows_its_header_subheading_and_widgets(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let panel = app.halogen::<User>().tenant(&forge);

    let page = panel
        .record_page::<DutiesPage>(author.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.component("Halogen/Pages/Show")
        .equals("page.subheading", format!("What {} covers", author.name))
        .equals(
            "actionRecord",
            json!({
                "resource": "colleagues",
                "key": author.id.to_string(),
                "title": author.name,
                "modelLabel": "user",
            }),
        )
        .equals("page.headerActions.0.name", "rename")
        .equals("page.headerActions.0.schema.0.name", "name")
        .equals("actionStates.write-to.url", format!("mailto:{}", author.email))
        .equals("page.headerActions.2.name", "call-meeting")
        .equals("page.headerActions.2.resourceAction", true)
        // The policy keeps an editor from deleting a colleague, so the menu has nothing to show.
        .missing("actionStates.delete")
        .equals("headerWidgets.0.name", "reach")
        .equals("widget:reach.stats.0.value", author.id.to_string());
    Ok(())
}

#[laravel::test(app = directory)]
async fn an_action_of_a_record_page_alone_runs_on_the_record_under_its_own_policy(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let viewer = staff(Role::Viewer).await?;
    let panel = app.halogen::<User>().tenant(&forge);
    let rename = |key: i64, name: &str| {
        panel.call_action::<ColleagueResource, Rename>(key, RenameInput { name: name.to_owned() })
    };

    rename(author.id, "")
        .acting_as_past_challenge(&editor)
        .await
        .assert_invalid(&["name"]);
    rename(author.id, "Ann Writer")
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(author.id).await?.name, "Ann Writer");

    // A writer updates no colleague, and the resource's scope hides the viewer from everyone.
    rename(editor.id, "Mine")
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    rename(viewer.id, "Seen")
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    panel
        .record_page::<DutiesPage>(viewer.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    assert_ne!(User::find_or_fail(viewer.id).await?.name, "Seen");
    Ok(())
}
