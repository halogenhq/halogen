use halogen::Page;
use halogen::testing::{AssertableHalogenPage, PageOf};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Settings {
    pub site_name: String,
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
}

fn assert<P: Page<Data = Settings>>(page: &AssertableHalogenPage<PageOf<P>>) {
    page.assert_has_form_errors([Settings::site_name]);
    page.assert_has_form_errors([Profile::name]);
}

fn main() {}
