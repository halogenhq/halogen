use halogen::form::{Form, Select, TextInput};
use halogen::{ActionResult, Icon, Input};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::resources::{StaffResource, TIMEZONES};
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
/// them.
#[halogen::page(resource = StaffResource, record, title = "Contact details", navigation_icon = Icon::Mail)]
impl ContactDetailsPage {
    fn components(form: Form<Contact>) -> Form<Contact> {
        form.components((
            TextInput::new(Contact::email).email().required().max_length(255),
            Select::new(Contact::timezone)
                .label("Time zone")
                .options(TIMEZONES)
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
        let taken = User::query()
            .filter(User::email.eq(contact.email.as_str()) & User::id.ne(member.id))
            .exists()
            .await?;
        if taken {
            let mut errors = InvalidInput::new();
            errors.add("email", "A colleague already has this address.");
            return Err(errors.into());
        }
        member
            .clone()
            .update()
            .email(contact.email)
            .timezone(contact.timezone)
            .await?;
        Ok(ActionResult::none())
    }
}
