use app::*;
//#region upgrade/0-4/schema-page-before
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct StoreName {
    pub store_name: String,
}

#[halogen::page(policy = AdminPolicy::view_panel)]
impl StoreNamePage {
    fn components(form: Form<StoreName>) -> Form<StoreName> {
        form.components((TextInput::new(StoreName::store_name).required(),))
    }

    async fn mount(_user: &User) -> laravel::Result<StoreName> {
        let setting = Setting::current().await?;
        Ok(StoreName {
            store_name: setting.store_name,
        })
    }

    fn authorize_submit(user: &User) -> Access {
        user.is_admin().into()
    }

    async fn submit(_user: &User, input: StoreName) -> laravel::Result<ActionResult> {
        Setting::current()
            .await?
            .update()
            .store_name(input.store_name)
            .await?;
        Ok(ActionResult::none())
    }
}
//#endregion upgrade/0-4/schema-page-before

fn main() {}
