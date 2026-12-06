//! The panel's login pages as types: [`Login`], [`RequestPasswordReset`] and [`ResetPassword`],
//! whose forms and checks a host overrides, and which [`Panel::login`](crate::Panel::login) and
//! [`Panel::password_reset_pages`](crate::Panel::password_reset_pages) register.

mod pages;

pub(crate) use self::pages::{AuthRoutes, AuthSlugs, validate};
pub use self::pages::{
    Login, LoginFields, PanelLogin, PanelRequestPasswordReset, PanelResetPassword, RequestPasswordReset,
    RequestPasswordResetFields, ResetPassword, ResetPasswordFields,
};
