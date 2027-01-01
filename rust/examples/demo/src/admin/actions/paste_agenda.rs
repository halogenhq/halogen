use halogen::action::FormAction;
use halogen::form::{FormState, Textarea};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::lang;
use laravel::time::civil::Time;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::models::{AgendaItem, AgendaItemPolicy, Meetup, User};

/// Adds slots to a meetup's agenda from the running order that an organiser mailed, a slot a line. The
/// editor checks them in the form before the save writes them.
#[derive(Action)]
pub struct PasteAgenda;

#[derive(Input, Serialize, Deserialize)]
pub struct PasteAgendaInput {
    pub lines: String,
}

impl FormAction<Meetup> for PasteAgenda {
    type User = User;
    type Input = PasteAgendaInput;

    fn definition(definition: ActionDefinition<(), PasteAgendaInput>) -> ActionDefinition<(), PasteAgendaInput> {
        definition
            .label("Paste agenda")
            .icon(Icon::ClipboardList)
            .schema([Textarea::new(PasteAgendaInput::lines)
                .label("Agenda")
                .helper_text("One slot a line, as in 18:30 Doors open")
                .required()
                .max_length(5000)
                .rows(8)])
            .modal_submit_action_label("Add slots")
    }

    async fn authorize(user: &User, _meetup: Option<&Meetup>) -> laravel::Result<Access> {
        Ok(AgendaItemPolicy::create(user))
    }

    async fn handle(
        state: &mut FormState<Meetup>,
        _user: &User,
        input: PasteAgendaInput,
    ) -> laravel::Result<ActionResult> {
        let mut slots = state.items_mut(Meetup::agenda_items);
        for line in input.lines.lines().filter(|line| !line.trim().is_empty()) {
            let mut words = line.split_whitespace();
            let starts_at = words.next().and_then(|start| Time::strptime("%H:%M", start).ok());
            let title = words.collect::<Vec<_>>().join(" ");
            let Some(starts_at) = starts_at.filter(|_| !title.is_empty()) else {
                return Err(refused(lang::get!(
                    "Start each line with a time, as in 18:30 Doors open"
                )));
            };
            let Some(slot) = slots.add() else {
                return Err(refused(lang::get!("The agenda has no room for all these slots")));
            };
            slot.set(AgendaItem::title, title);
            slot.set(AgendaItem::starts_at, starts_at);
        }
        Ok(ActionResult::none())
    }
}

/// Shows `message` under the modal's field.
fn refused(message: String) -> laravel::Error {
    InvalidInput::new().with("lines", message).into()
}
