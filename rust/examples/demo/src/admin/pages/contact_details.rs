use halogen::form::{Form, RuleKind, Select, TextInput};
use halogen::{ActionResult, Icon, Input};
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::{StaffResource, time_zone_label, time_zones_matching};
use crate::models::User;

/// How the newsroom reaches a staff member.
#[derive(Input, Serialize, Deserialize)]
pub struct Contact {
    pub email: String,
    /// The zone they work in, or none for the newsroom's own, Hanoi's.
    pub timezone: Option<String>,
}

/// A staff member's contact details, a second edit page beside their profile: the editors keep a
/// colleague's address and working hours current without the profile's role, password and beats. A
/// colleague who may view the record reads them, and the staff policy's `update` decides who changes
/// them. No two colleagues share an address, which the member keeps as their own.
#[halogen::page(resource = StaffResource, title = Newsroom::StaffContactDetails, navigation_icon = Icon::Mail)]
impl halogen::RecordPage for ContactDetailsPage {
    fn components(form: Form<Contact>) -> Form<Contact> {
        form.components((
            TextInput::new(Contact::email)
                .email()
                .required()
                .max_length(255)
                .unique_in(User::email)
                .validation_message(RuleKind::Unique, "A colleague already has this address."),
            Select::new(Contact::timezone)
                .label("Time zone")
                .search_results_with(time_zones_matching)
                .option_label_with(time_zone_label)
                .placeholder("Hanoi, the newsroom's")
                .helper_text("The panel shows them times in this zone."),
        ))
    }

    async fn mount(_user: &User, member: &User) -> laravel::Result<Contact> {
        Ok(Contact {
            email: member.email.clone(),
            timezone: member.timezone.clone(),
        })
    }

    async fn submit(_user: &User, member: &User, contact: Contact) -> laravel::Result<ActionResult> {
        member
            .clone()
            .update()
            .email(contact.email)
            .timezone(contact.timezone)
            .await?;
        Ok(ActionResult::none())
    }
}
