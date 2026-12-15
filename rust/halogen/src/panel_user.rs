use laravel::auth::Authenticatable;
use serde::Serialize;

/// A user of a panel: the host's authenticatable model, which the panel shares with its pages. Every
/// type that is `Authenticatable` and `Serialize` is one, so that a plugin or a helper generic over
/// the panel's users bounds its user type with `U: PanelUser`.
pub trait PanelUser: Authenticatable + Serialize {}

impl<U: Authenticatable + Serialize> PanelUser for U {}
