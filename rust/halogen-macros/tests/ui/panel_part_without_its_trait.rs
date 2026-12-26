mod support;

use halogen::{Panel, RenderHook, any_user};
use support::{Category, Post, User};

pub struct Write;

// Each part of a panel is a type that implements the part's trait.
fn main() {
    let panel = || Panel::new(any_user::<User>);
    let _ = Panel::new(any_user::<Category>);
    let _ = panel().id::<Write>();
    let _ = panel().login::<Write>();
    let _ = panel().theme_preset::<Write>();
    let _ = panel().icon_set::<Write>();
    let _ = panel().tenant::<Post>();
    let _ = panel().tenant_billing_provider::<Post, _>(Write);
    let _ = panel().translation_driver(Write);
    let _ = panel().global_search_provider(Write);
    let _ = panel().render_hook::<Write>(RenderHook::PageHeaderHeadingAfter, ());
}
