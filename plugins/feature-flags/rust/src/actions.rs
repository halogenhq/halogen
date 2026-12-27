use std::marker::PhantomData;

use halogen::events::ActionChange;
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, action};
use laravel::OrAbort;
use laravel::auth::Access;
use laravel::feature::{self, Global, HasFeatures};
use laravel::lang;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::flags::Flag;
use crate::scopes::{Holder, MOST_FOUND, Switch};
use crate::state::{State, logged};
use crate::store::state_for;
use crate::values::StoredValue;
use crate::{FeatureFlags, FeatureFlagsPolicy, FeatureFlagsUser};

/// The record to turn a flag on or off for.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct PickedInput {
    pub holder: String,
}

// An action stores the state that it switches to, or forgets what is stored for none.
macro_rules! switches {
    ($(
        $(#[$doc:meta])*
        $name:ident<$model:ty, $input:ty>: $handle:ident($to:expr), |$definition:ident| $drawn:expr;
    )*) => {$(
        $(#[$doc])*
        #[derive(Action)]
        pub struct $name<U>(PhantomData<fn() -> U>);

        impl<U: FeatureFlagsUser> Action for $name<U> {
            type Model = $model;
            type User = U;
            type Input = $input;

            fn definition($definition: ActionDefinition<$model, $input>) -> ActionDefinition<$model, $input> {
                $drawn
            }

            async fn authorize(user: &U, _record: &$model) -> laravel::Result<Access> {
                Ok(FeatureFlagsPolicy::manage(user))
            }

            async fn handle(record: &mut $model, user: &U, input: $input) -> laravel::Result<ActionResult> {
                $handle(record, user, input, $to).await
            }
        }
    )*};
}

switches! {
    /// Stores that the flag is on for the record that the user picks.
    TurnOnFor<Flag, PickedInput>: switch_one(Some(State::On)), |definition| {
        picker::<U>(definition, State::On).label("Turn on for…").color(Color::Primary)
    };

    /// Stores that the flag is off for the record that the user picks.
    TurnOffFor<Flag, PickedInput>: switch_one(Some(State::Off)), |definition| {
        picker::<U>(definition, State::Off).label("Turn off for…")
    };

    /// Turns every stored value of the flag on. Laravel leaves whoever hasn't checked it to its rule.
    TurnOnStored<Flag, ()>: switch_stored(Some(State::On)), |definition| {
        stored(definition, Some(State::On)).label("Turn on for all stored")
    };

    /// Turns every stored value of the flag off. Laravel leaves whoever hasn't checked it to its rule.
    TurnOffStored<Flag, ()>: switch_stored(Some(State::Off)), |definition| {
        stored(definition, Some(State::Off)).label("Turn off for all stored")
    };

    /// Forgets every stored value of the flag.
    ForgetStored<Flag, ()>: switch_stored(None), |definition| {
        stored(definition, None).label("Forget for all stored")
    };

    /// Turns a flag of the whole application on.
    TurnOn<Flag, ()>: switch_application(Some(State::On)), |definition| {
        application(definition, Some(State::On)).color(Color::Primary)
    };

    /// Turns a flag of the whole application off.
    TurnOff<Flag, ()>: switch_application(Some(State::Off)), |definition| application(definition, Some(State::Off));

    /// Forgets the value of a flag of the whole application.
    Forget<Flag, ()>: switch_application(None), |definition| application(definition, None);

    /// Turns one stored value on.
    TurnValueOn<StoredValue, ()>: switch_value(Some(State::On)), |definition| value(definition, Some(State::On));

    /// Turns one stored value off.
    TurnValueOff<StoredValue, ()>: switch_value(Some(State::Off)), |definition| value(definition, Some(State::Off));

    /// Forgets one stored value.
    ForgetValue<StoredValue, ()>: switch_value(None), |definition| value(definition, None);
}

fn drawn<M: 'static, I: 'static>(definition: ActionDefinition<M, I>, to: Option<State>) -> ActionDefinition<M, I> {
    match to {
        Some(State::On) => definition
            .label("Turn on")
            .past_label("Turned on")
            .icon(Icon::ToggleRight),
        Some(_) => definition
            .label("Turn off")
            .past_label("Turned off")
            .icon(Icon::ToggleLeft),
        None => definition
            .label("Forget")
            .past_label("Forgotten")
            .icon(Icon::Eraser)
            .color(Color::Danger)
            .destructive(),
    }
}

fn heading(to: Option<State>, flag: &str) -> String {
    let verb = match to {
        Some(State::On) => lang::get!("Turn on"),
        Some(_) => lang::get!("Turn off"),
        None => lang::get!("Forget"),
    };
    format!("{verb} {flag}")
}

fn picker<U: FeatureFlagsUser>(
    definition: ActionDefinition<Flag, PickedInput>,
    to: State,
) -> ActionDefinition<Flag, PickedInput> {
    drawn(definition, Some(to))
        .schema((Select::new(PickedInput::holder)
            .label("For")
            .required()
            .search_results_with(search::<U>)
            .option_label_with(label_of::<U>),))
        .modal_heading_with(move |flag: &Flag| heading(Some(to), &flag.name))
        .modal_description("This stores a value, so the flag's rule isn't asked for them any more.")
        .modal_submit_action_label(if to == State::On { "Turn on" } else { "Turn off" })
        .visible_with(|flag: &Flag| flag.is_changeable && flag.has_holders)
}

fn stored(definition: ActionDefinition<Flag, ()>, to: Option<State>) -> ActionDefinition<Flag, ()> {
    drawn(definition, to)
        .requires_confirmation()
        .modal_heading_with(move |flag: &Flag| heading(to, &flag.name))
        .modal_description_with(move |flag: &Flag| {
            let says = match to {
                Some(_) => lang::get!("Anyone who hasn't been checked yet still gets the flag's rule."),
                None => lang::get!("The flag's rule decides again at the next check."),
            };
            match flag.stored() {
                Some(count) => format!("{} {says}", lang::get!("Stored values: :count.", count = count)),
                None => says,
            }
        })
        .visible_with(move |flag: &Flag| {
            let changes = match to {
                Some(State::On) => flag.off,
                Some(_) => flag.on,
                None => flag.stored(),
            };
            flag.is_changeable && flag.has_holders && changes.is_none_or(|count| count > 0)
        })
}

fn application(definition: ActionDefinition<Flag, ()>, to: Option<State>) -> ActionDefinition<Flag, ()> {
    drawn(definition, to)
        .requires_confirmation()
        .modal_heading_with(move |flag: &Flag| heading(to, &flag.name))
        .modal_description(match to {
            Some(_) => "This is for everyone who uses the application.",
            None => "The flag's rule decides again at the next check.",
        })
        .visible_with(move |flag: &Flag| {
            let changes = match to {
                Some(to) => flag.state != to,
                None => flag.stored().is_none_or(|count| count > 0),
            };
            flag.is_changeable && !flag.has_holders && changes
        })
}

fn value(definition: ActionDefinition<StoredValue, ()>, to: Option<State>) -> ActionDefinition<StoredValue, ()> {
    drawn(definition, to)
        .requires_confirmation()
        .modal_heading_with(move |value: &StoredValue| heading(to, &value.flag))
        .modal_description_with(move |value: &StoredValue| match to {
            Some(_) => lang::get!("For :holder alone.", holder = value.holder),
            None => lang::get!(
                "For :holder, the flag's rule decides again at the next check.",
                holder = value.holder
            ),
        })
        .visible_with(move |value: &StoredValue| value.is_changeable && Some(value.state) != to)
}

async fn switch_one<U: FeatureFlagsUser>(
    flag: &Flag,
    user: &U,
    input: PickedInput,
    to: Option<State>,
) -> laravel::Result<ActionResult> {
    let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
    let Some((at, holder)) = plugin.picked(user, &input.holder).await? else {
        return Err(refused(lang::get!("Pick one from the list.")));
    };
    let defined = flag.defined()?;
    if plugin.scope_of(&defined) != Some(at) {
        return Err(refused(lang::get!(
            "The flag is for: :scopes.",
            scopes = flag.scopes.join(", ")
        )));
    }
    let before = state_for(&flag.name, &holder.stored).await?;
    holder.record.switch(defined, to).await?;
    let title = &holder.link.title;
    action::changed(ActionChange::new("value", title, logged(before), logged(to)))?;
    Ok(ActionResult::success(is_for(to, &flag.name, title)))
}

async fn switch_stored<U: FeatureFlagsUser>(
    flag: &Flag,
    _user: &U,
    _input: (),
    to: Option<State>,
) -> laravel::Result<ActionResult> {
    let defined = flag.defined()?;
    let everyone = feature::everyone();
    match to {
        Some(State::On) => everyone.activate(defined).await?,
        Some(_) => everyone.deactivate(defined).await?,
        None => everyone.forget(defined).await?,
    }
    if let (Some(on), Some(off)) = (flag.on, flag.off) {
        let after = |state| if to == Some(state) { on + off } else { 0 };
        action::changed(ActionChange::new("on", "On", on, after(State::On)))?;
        action::changed(ActionChange::new("off", "Off", off, after(State::Off)))?;
    }
    Ok(ActionResult::success(match to {
        Some(State::On) => lang::get!(":flag is on for all stored.", flag = flag.name),
        Some(_) => lang::get!(":flag is off for all stored.", flag = flag.name),
        None => lang::get!("The values are forgotten."),
    }))
}

async fn switch_application<U: FeatureFlagsUser>(
    flag: &Flag,
    _user: &U,
    _input: (),
    to: Option<State>,
) -> laravel::Result<ActionResult> {
    let before = state_for(&flag.name, Global.feature_key().as_str()).await?;
    Global.switch(flag.defined()?, to).await?;
    action::changed(ActionChange::new(
        "value",
        "The whole application",
        logged(before),
        logged(to),
    ))?;
    Ok(ActionResult::success(match to {
        Some(State::On) => lang::get!(":flag is on.", flag = flag.name),
        Some(_) => lang::get!(":flag is off.", flag = flag.name),
        None => lang::get!("The value is forgotten."),
    }))
}

async fn switch_value<U: FeatureFlagsUser>(
    value: &StoredValue,
    user: &U,
    _input: (),
    to: Option<State>,
) -> laravel::Result<ActionResult> {
    let defined = feature::find(&value.flag).or_abort(404)?;
    if value.is_for_application() {
        Global.switch(defined, to).await?;
    } else {
        let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
        let mut named = plugin.named(user, std::slice::from_ref(&value.scope)).await?;
        let Some((_, holder)) = named.remove(&value.scope) else {
            return Ok(ActionResult::danger(lang::get!("The record is gone.")));
        };
        holder.record.switch(defined, to).await?;
    }
    action::changed(ActionChange::new(
        "value",
        &value.flag,
        logged(Some(value.state)),
        logged(to),
    ))?;
    Ok(ActionResult::success(is_for(to, &value.flag, &value.holder)))
}

fn is_for(to: Option<State>, flag: &str, holder: &str) -> String {
    match to {
        Some(State::On) => lang::get!(":flag is on for :holder.", flag = flag, holder = holder),
        Some(_) => lang::get!(":flag is off for :holder.", flag = flag, holder = holder),
        None => lang::get!("The value is forgotten."),
    }
}

fn refused(message: String) -> laravel::Error {
    InvalidInput::new().with("holder", message).into()
}

// The records that the user finds by a scope's column.
async fn search<U: FeatureFlagsUser>(text: String) -> laravel::Result<Vec<(String, String)>> {
    let user = halogen::user::<U>().await?;
    let panel = halogen::panel::<U>().await?;
    let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
    let mut options = Vec::new();
    for (at, scope) in plugin.scopes.iter().enumerate() {
        let found = scope.search(&panel, &user, &text).await?;
        options.extend(found.iter().map(|holder| option(&plugin, at, holder)));
    }
    options.truncate(usize::try_from(MOST_FOUND)?);
    Ok(options)
}

async fn label_of<U: FeatureFlagsUser>(value: String) -> laravel::Result<Option<String>> {
    let user = halogen::user::<U>().await?;
    let plugin = halogen::plugin::<FeatureFlags<U>>().await?;
    let picked = plugin.picked(&user, &value).await?;
    Ok(picked.map(|(at, holder)| option(&plugin, at, &holder).1))
}

fn option<U>(plugin: &FeatureFlags<U>, at: usize, holder: &Holder) -> (String, String) {
    let label = if plugin.scopes.len() > 1 {
        // Several models can have a record of the same title.
        format!("{} ({})", holder.link.title, holder.link.model_label)
    } else {
        holder.link.title.clone()
    };
    (format!("{at}|{}", holder.key), label)
}
