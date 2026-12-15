//#region tenancy/tenant-pages/5
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::{Store, StorePolicy, User};

/// What the profile edits of the current store.
#[derive(Input, Serialize, Deserialize)]
pub struct StoreProfile {
    pub name: String,
}

#[halogen::page(slug = "store", title = "Store profile", policy = StorePolicy::update)]
impl halogen::Page for EditStoreProfilePage {
    fn components(form: Form<StoreProfile>) -> Form<StoreProfile> {
        form.components((TextInput::new(StoreProfile::name)
            .required()
            .max_length(255),))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<StoreProfile>> {
        let store = current().await?;
        Ok(Some(StoreProfile { name: store.name }))
    }

    async fn submit(
        _user: &User,
        profile: StoreProfile,
    ) -> laravel::Result<ActionResult> {
        let mut store = current().await?;
        store.update().name(profile.name).await?;
        Ok(ActionResult::success("Saved."))
    }
}

/// The store that the request's URL names, which the panel checked the user belongs to.
async fn current() -> laravel::Result<Store> {
    let key = halogen::tenancy::key::<Store>()?;
    Store::find(key).await?.ok_or_else(|| laravel::abort(404))
}
//#endregion tenancy/tenant-pages/5
