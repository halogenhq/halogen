//! A store whose records can't be read back, through the panel's HTTP API: a script that only writes gets the `201` of
//! the record that it created, and not the failure of a read that it didn't ask for.

use std::sync::Mutex;

use halogen::ai::Scope;
use halogen::api::{Api, ApiAccess};
use halogen::form::{Form, FormData, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, Row, any_user};
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User};

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Tip {
    #[row(key)]
    subject: String,
}

/// The tips, whose archive answers no read.
#[derive(Default)]
pub struct Tips {
    tips: Mutex<Vec<Tip>>,
}

impl TableSource<User> for Tips {
    type Row = Tip;

    const SORTABLE: &'static [&'static str] = &["subject"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Tip>> {
        Err(laravel::Error::msg("the archive is down"))
    }
}

impl RecordStore<User> for Tips {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Create];

    async fn find(&self, _key: &str, _user: &User) -> laravel::Result<Option<Tip>> {
        Err(laravel::Error::msg("the archive is down"))
    }

    async fn create(&self, data: FormData<Tip>, _user: &User) -> laravel::Result<Tip> {
        let tip = Tip {
            subject: data.get(Tip::subject).unwrap_or_default(),
        };
        self.tips.lock().unwrap().push(tip.clone());
        Ok(tip)
    }
}

pub struct TipPolicy;

impl TipPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _tip: &Tip) -> bool {
        false
    }

    pub fn delete(_user: &User, _tip: &Tip) -> bool {
        false
    }
}

#[halogen::resource(store = Tips, policy = TipPolicy, user = User, slug = "tips", without_edit_page)]
impl halogen::StoreHooks for TipResource {
    fn form(form: Form<Tip>) -> Form<Tip> {
        form.components((TextInput::new(Tip::subject).required(),))
    }

    fn table(table: Table<Tip>) -> Table<Tip> {
        table.columns((TextColumn::new(Tip::subject),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create()
    }
}

fn create() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<TipResource>()
            .access_tokens::<AccessTokens>()
            .api(Api::new()),
    )
    .with_services(|app| {
        app.instance(Tips::default());
    })
    .create()
}

#[laravel::test(app = create)]
async fn a_create_by_a_credential_that_only_writes_reads_nothing(app: Application) {
    let created = app
        .halogen()
        .api(&EDITOR)
        .scopes([Scope::Write])
        .post::<TipResource>(json!({ "subject": "leak" }))
        .await;
    created.assert_status(201);
    assert_eq!(created.text(), "");
    assert!(
        created
            .header("location")
            .is_some_and(|location| location.ends_with("/admin/api/tips/leak"))
    );
}
