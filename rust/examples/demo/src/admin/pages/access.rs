use std::collections::BTreeMap;

use halogen::form::{Form, KeyValue};
use halogen::i18n::Catalog;
use halogen::{AbilitySubject, Icon, Input, Panel};
use laravel::db::Json;
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::StaffResource;
use crate::models::User;

/// What a staff member's role lets them do in the panel.
#[derive(Input, Serialize, Deserialize)]
pub struct MemberAccess {
    /// Each ability that the panel checks, as `posts · PostPolicy::create`, and what the role gets.
    pub abilities: Json<BTreeMap<String, String>>,
}

/// What a staff member may do in the newsroom's panel, read-only beside their profile: every ability
/// that the panel checks, its resources' and its pages', and whether their role gets it, so that an
/// admin sees what a role change grants before making it. An ability over one record, such as a
/// post's `update`, depends on the record, as a writer updates only their own posts.
#[halogen::page(resource = StaffResource, title = Newsroom::StaffAccess, navigation_icon = Icon::ShieldCheck)]
impl halogen::RecordPage for AccessPage {
    fn components(form: Form<MemberAccess>) -> Form<MemberAccess> {
        form.components((KeyValue::new(MemberAccess::abilities)
            .label(Newsroom::StaffAccessLabel)
            .key_label(Newsroom::StaffAbility)
            .value_label(Newsroom::StaffTheirRole)
            .without_adding()
            .without_deleting()
            .without_editing_keys()
            .without_editing_values(),))
    }

    async fn mount(_user: &User, member: &User) -> laravel::Result<MemberAccess> {
        let panel = laravel::resolve::<Panel<User>>().await?;
        let mut abilities = BTreeMap::new();
        for ability in panel.abilities() {
            let subject = match ability.subject() {
                AbilitySubject::Resource(slug) | AbilitySubject::Page(slug) => slug,
            };
            let name = format!(
                "{subject} · {}::{}",
                ability.ability().policy(),
                ability.ability().name()
            );
            let answer = match panel.allows(member, &ability).await? {
                Some(true) => Newsroom::StaffAllowed,
                Some(false) => Newsroom::StaffDenied,
                None => Newsroom::StaffDependsOnTheRecord,
            };
            abilities.insert(name, answer.message());
        }
        Ok(MemberAccess {
            abilities: Json(abilities),
        })
    }
}
