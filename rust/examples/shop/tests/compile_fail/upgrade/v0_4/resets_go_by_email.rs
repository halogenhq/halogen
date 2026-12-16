use app::*;
//#region upgrade/0-4/password-resets-before
use halogen::auth::{ResetPassword, ResetPasswordFields};
use halogen::form::Form;

use crate::models::User;

pub struct NewPassword;

impl ResetPassword for NewPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: ResetPasswordFields<()>) -> Form<()> {
        form.components((
            fields.login,
            fields.password.helper_text("Choose a strong password."),
            fields.password_confirmation,
        ))
    }
}
//#endregion upgrade/0-4/password-resets-before

fn main() {}
