//#region extending/render-hooks/1
use halogen::HookComponent;
use serde::Serialize;

/// What the note under the login form receives.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginHelpProps {
    /// Where a member of the team asks for an account.
    pub contact: String,
}

pub struct LoginHelp;

impl HookComponent for LoginHelp {
    const COMPONENT: &'static str = "LoginHelp";
    type Props = LoginHelpProps;
}
//#endregion extending/render-hooks/1
