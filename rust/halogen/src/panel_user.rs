use laravel::auth::Authenticatable;
use serde::Serialize;

/// A user of a panel: the host's authenticatable model, which the panel shares with its pages. Every
/// type that is `Authenticatable` and `Serialize` is one, so that a plugin or a helper generic over
/// the panel's users bounds its user type with `U: PanelUser`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be the user of a panel",
    label = "a panel's user implements `laravel::auth::Authenticatable` and `serde::Serialize`",
    note = "write `{Self}` with `#[model]` and `#[derive(laravel::auth::Authenticatable)]`, or implement both traits"
)]
pub trait PanelUser: Authenticatable + Serialize {}

#[diagnostic::do_not_recommend]
impl<U: Authenticatable + Serialize> PanelUser for U {}
