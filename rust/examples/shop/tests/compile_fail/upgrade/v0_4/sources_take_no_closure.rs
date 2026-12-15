use app::*;
//#region upgrade/0-4/content-security-policy-before
use halogen::Panel;
use halogen::csp::Directive;

use crate::models::User;

pub fn allow_the_cdn(panel: Panel<User>) -> Panel<User> {
    panel.content_security_policy(|csp| {
        csp.add(Directive::ImgSrc, ["https://cdn.shop.example.com"])
            .report_to_panel()
    })
}
//#endregion upgrade/0-4/content-security-policy-before

fn main() {}
