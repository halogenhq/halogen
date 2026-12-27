use std::collections::BTreeSet;

use laravel::auth::{Access, Authenticatable, MustVerifyEmail, social};
use laravel::http::Method;
use laravel::mail::Address;
use laravel::routing::RouteModel;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::url::RouteParam;
use serde::Serialize;

use super::{PANEL_SEGMENTS, RECORD_SEGMENTS, TENANT_ROOT_SEGMENTS, is_record_segment};
use crate::accounts::social::Provider;
use crate::accounts::{HasEmailChangeVerification, HasImpersonation, HasSocialLogin, MultiFactorAuthentication};
use crate::ai::oauth::enterprise::EnterpriseIdentity;
use crate::ai::oauth::{
    AuthorizationCode, AuthorizationCodeRow, ConnectedClient, Consent, OauthClient, OauthClientRow, OauthCredential,
    OauthToken, OauthTokenRow,
};
use crate::ai::{AccessTokenRow, Mcp, PersonalAccessToken, TokenCredential};
use crate::api::Api;
use crate::database_notifications::{DatabaseNotificationPage, NotifiableKey};
use crate::form::Form;
use crate::macro_support::HasKey;
use crate::renderer::fixture::Fixture;
use crate::schema::props::SavedView;
use crate::store::{AccessTokenStore, DatabaseNotificationStore, EnterpriseIdentityStore, OauthStore, SavedViewStore};
use crate::testing::FakeGlobalSearchProvider;
use crate::{HasTenants, NewSavedView, Page, Panel, SavedViewChanges, Tenant, schema};

#[derive(Clone, Serialize, MustVerifyEmail)]
struct Staff {
    id: i64,
    email: String,
    email_verified_at: Option<Timestamp>,
}

impl Authenticatable for Staff {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl From<&Staff> for Address {
    fn from(staff: &Staff) -> Self {
        Address::new(&staff.email)
    }
}

impl HasImpersonation for Staff {
    async fn find_for_impersonation(_id: i64) -> laravel::Result<Option<Self>> {
        Ok(None)
    }
}

impl HasEmailChangeVerification for Staff {
    async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
        email.clone_into(&mut self.email);
        Ok(())
    }

    async fn find_for_email_change(_id: i64) -> laravel::Result<Option<Self>> {
        Ok(None)
    }
}

impl HasSocialLogin for Staff {
    async fn find_for_social_login(_profile: &social::User) -> laravel::Result<Option<Self>> {
        Ok(None)
    }
}

#[derive(Clone, Debug, Serialize)]
struct Publication {
    id: i64,
}

impl RouteModel for Publication {
    const PARAMETER: &'static str = "tenant";
    type Key = String;

    async fn find(_slug: String) -> laravel::Result<Option<Self>> {
        Ok(None)
    }
}

impl RouteParam for Publication {
    fn to_route_param(&self) -> String {
        self.id.to_string()
    }
}

impl HasKey for Publication {
    type Key = i64;

    const KEY_COLUMN: &'static str = "id";
}

impl Tenant for Publication {
    fn name(&self) -> String {
        "The Forge".to_owned()
    }
}

impl HasTenants<Publication> for Staff {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok(Vec::new())
    }

    async fn can_access_tenant(&self, _publication: &Publication) -> laravel::Result<bool> {
        Ok(false)
    }
}

struct ProfilePage;

impl crate::PanelPage for ProfilePage {
    type User = Staff;
    const SLUG: &'static str = "profile";

    fn title() -> crate::i18n::Label {
        "Profile".into()
    }
}

impl Page for ProfilePage {
    type Data = ();

    async fn authorize(_staff: &Staff) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

#[laravel::model::model(table = "stores")]
struct Stores {
    id: i64,
}

impl AccessTokenStore<Staff> for Stores {
    async fn create(_staff: &Staff, _row: AccessTokenRow) -> laravel::Result<PersonalAccessToken> {
        unreachable!()
    }

    async fn tokens(_staff: &Staff, _panel: &str) -> laravel::Result<Vec<PersonalAccessToken>> {
        unreachable!()
    }

    async fn find(_id: &str) -> laravel::Result<Option<TokenCredential<Staff>>> {
        unreachable!()
    }

    async fn touch(_id: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn revoke(_staff: &Staff, _panel: &str, _id: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn prune(_before: Timestamp) -> laravel::Result<u64> {
        unreachable!()
    }

    async fn has_table() -> laravel::Result<bool> {
        unreachable!()
    }
}

impl OauthStore<Staff> for Stores {
    async fn client(_client_id: &str) -> laravel::Result<Option<OauthClient>> {
        unreachable!()
    }

    async fn save_client(_row: OauthClientRow) -> laravel::Result<OauthClient> {
        unreachable!()
    }

    async fn consent(_staff: &Staff, _client: &str, _resource: &str) -> laravel::Result<Option<Consent>> {
        unreachable!()
    }

    async fn save_consent(_staff: &Staff, _client: &str, _consent: Consent) -> laravel::Result<()> {
        unreachable!()
    }

    async fn consents(_staff: &Staff) -> laravel::Result<Vec<ConnectedClient>> {
        unreachable!()
    }

    async fn revoke_consent(_staff: &Staff, _client: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn create_code(_staff: &Staff, _row: AuthorizationCodeRow) -> laravel::Result<()> {
        unreachable!()
    }

    async fn take_code(_code_hash: &str) -> laravel::Result<Option<AuthorizationCode<Staff>>> {
        unreachable!()
    }

    async fn create_token(_staff: &Staff, _row: OauthTokenRow) -> laravel::Result<OauthToken> {
        unreachable!()
    }

    async fn find_token(_token_hash: &str) -> laravel::Result<Option<OauthCredential<Staff>>> {
        unreachable!()
    }

    async fn find_refresh_token(_refresh_token_hash: &str) -> laravel::Result<Option<OauthCredential<Staff>>> {
        unreachable!()
    }

    async fn revoke_token(_id: &str) -> laravel::Result<bool> {
        unreachable!()
    }

    async fn rotate_token(_id: &str, _staff: &Staff, _row: OauthTokenRow) -> laravel::Result<Option<OauthToken>> {
        unreachable!()
    }

    async fn revoke_tokens(_staff: &Staff, _client: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn prune(_before: Timestamp) -> laravel::Result<u64> {
        unreachable!()
    }
}

impl EnterpriseIdentityStore<Staff> for Stores {
    async fn find(_identity: &EnterpriseIdentity) -> laravel::Result<Option<Staff>> {
        unreachable!()
    }

    async fn find_verified(_email: &str) -> laravel::Result<Option<Staff>> {
        unreachable!()
    }

    async fn link(_identity: &EnterpriseIdentity, _staff: &Staff) -> laravel::Result<()> {
        unreachable!()
    }
}

impl DatabaseNotificationStore<Staff> for Stores {
    async fn store(_staff: NotifiableKey, _notification: schema::Notification) -> laravel::Result<()> {
        unreachable!()
    }

    async fn unread_count(_staff: &Staff) -> laravel::Result<u64> {
        unreachable!()
    }

    async fn page(_staff: &Staff, _per_page: u64, _cursor_name: &str) -> laravel::Result<DatabaseNotificationPage> {
        unreachable!()
    }

    async fn mark_as_read(_staff: &Staff, _id: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn mark_as_unread(_staff: &Staff, _id: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn remove(_staff: &Staff, _id: &str) -> laravel::Result<()> {
        unreachable!()
    }

    async fn mark_all_as_read(_staff: &Staff) -> laravel::Result<()> {
        unreachable!()
    }

    async fn clear(_staff: &Staff) -> laravel::Result<()> {
        unreachable!()
    }

    async fn has_table() -> laravel::Result<bool> {
        unreachable!()
    }
}

impl SavedViewStore<Staff> for Stores {
    async fn views(_staff: &Staff, _panel: &str, _resource: &str) -> laravel::Result<Vec<SavedView>> {
        unreachable!()
    }

    async fn all_views(_staff: &Staff, _panel: &str) -> laravel::Result<Vec<(String, SavedView)>> {
        unreachable!()
    }

    async fn default_view(_staff: &Staff, _panel: &str, _resource: &str) -> laravel::Result<Option<SavedView>> {
        unreachable!()
    }

    async fn create(_staff: &Staff, _panel: &str, _resource: &str, _view: NewSavedView) -> laravel::Result<String> {
        unreachable!()
    }

    async fn update(
        _staff: &Staff,
        _panel: &str,
        _resource: &str,
        _id: &str,
        _changes: SavedViewChanges,
    ) -> laravel::Result<()> {
        unreachable!()
    }

    async fn delete(_staff: &Staff, _panel: &str, _resource: &str, _id: &str) -> laravel::Result<()> {
        unreachable!()
    }
}

fn application() -> Application {
    let panel = Panel::new(crate::any_user::<Staff>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .profile::<ProfilePage>()
        .email_verification()
        .email_change_verification()
        .impersonation()
        .social_login([Provider::github()])
        .multi_factor_authentication(MultiFactorAuthentication::new())
        .database_notifications::<Stores>()
        .saved_views::<Stores>()
        .access_tokens::<Stores>()
        .oauth::<Stores>()
        .dynamic_client_registration()
        .mcp(Mcp::new())
        .api(Api::new())
        .global_search_provider(FakeGlobalSearchProvider::new("help", "Help"))
        .locales(["en", "vi"])
        .broadcasting()
        .content_security_policy_report_to_panel()
        .readiness_route();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(panel);
        })
        .create()
}

#[laravel::test(app = application)]
async fn a_client_protocols_endpoint_refuses_every_method_but_post(app: Application) {
    for path in ["mcp", "northwind/mcp", "oauth/token", "oauth/revoke", "oauth/register"] {
        for method in [Method::GET, Method::PUT, Method::PATCH, Method::DELETE] {
            app.request(method, format!("/admin/{path}"))
                .await
                .assert_status(405)
                .assert_header("allow", "POST");
        }
    }
}

#[test]
fn a_page_of_a_record_takes_no_segment_of_either_implementations_record_routes() {
    for segment in ["edit", "expansion", "create", "action-downloads"] {
        assert!(is_record_segment(segment), "{segment}");
    }
    assert!(!is_record_segment("comments"));
}

#[laravel::test(app = application)]
async fn the_reserved_segments_are_those_of_the_registered_routes(app: Application) {
    let uris: Vec<String> = app.routes().iter().map(|route| route.uri.clone()).collect();
    let mut panel = BTreeSet::new();
    let mut record = BTreeSet::new();
    for uri in &uris {
        let Some(path) = uri.strip_prefix("/admin/") else {
            continue;
        };
        let segments: Vec<&str> = path.split('/').collect();
        let segments = match segments.as_slice() {
            ["{tenant}", rest @ ..] => rest,
            all => all,
        };
        match segments {
            [first, ..] if !first.starts_with('{') => {
                panel.insert(*first);
            }
            ["{resource}", "{key}", segment, ..] if !segment.starts_with('{') => {
                record.insert(*segment);
            }
            _ => {}
        }
    }
    // The assistant's, which no route takes yet, and the home dashboard's, which this panel has none of.
    panel.extend(["assistant", "screens", "layout"]);
    let own = ["login", "manifest.webmanifest", "profile"];
    let reserved: BTreeSet<&str> = PANEL_SEGMENTS.iter().chain(&own).copied().collect();
    assert_eq!(panel, reserved, "{uris:#?}");
    assert_eq!(record, RECORD_SEGMENTS.into_iter().collect(), "{uris:#?}");
    for segment in own.iter().filter(|segment| **segment != "profile") {
        assert!(TENANT_ROOT_SEGMENTS.contains(segment), "{segment}");
    }
}

#[laravel::test(app = application)]
async fn a_records_json_reads_answer_under_the_record_where_no_key_is_their_name(app: Application) {
    let uris: BTreeSet<String> = app.routes().iter().map(|route| route.uri.clone()).collect();
    for read in ["action-modal", "expansion", "peek", "record-view"] {
        for (path, answers) in [
            ("/{resource}/{key}", true),
            ("/{parent}/{parent_key}/{resource}/{key}", true),
            (
                "/{resource}/{key}/relations/{relation}/{related}",
                read == "action-modal",
            ),
            ("/{resource}", false),
            ("/{parent}/{parent_key}/{resource}", false),
            ("/{resource}/{key}/relations/{relation}", false),
        ] {
            let uri = format!("/admin/{{tenant}}{path}/{read}");
            assert_eq!(uris.contains(&uri), answers, "{uri} in {uris:#?}");
        }
    }
}
