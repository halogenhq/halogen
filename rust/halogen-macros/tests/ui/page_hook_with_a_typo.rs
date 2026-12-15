mod support;

use halogen::form::Form;
use support::{PostPolicy, User};

// `mout` is a typo of `mount`, which isn't a hook of `Page`: the compiler rejects it, where the page
// would otherwise start from its fields' defaults.
#[halogen::page(policy = PostPolicy::view_any, user = User)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    async fn mout(_user: &User) -> laravel::Result<Option<()>> {
        Ok(None)
    }
}

fn main() {}
