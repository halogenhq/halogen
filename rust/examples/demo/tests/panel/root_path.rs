//! The Forge's panel at the root of a host of its own, where a page's path has none before it: a browser reads
//! `//posts` as the host `posts`.

use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

const HOST: &str = "http://desk.example.com";

fn at_the_root_of_its_host() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().domain("desk.example.com").path("/"));
            providers.add(app::write::panel());
        })
        .create()
}

fn assert_links_here(page: &TestResponse, path: &str) {
    for start in ["\"//", "&quot;//", "&#34;//", "\"http://desk.example.com//"] {
        if let Some((_, link)) = page.text().split_once(start) {
            let link: String = link.chars().take(60).collect();
            panic!("{path} links to {start}{link}");
        }
    }
    let policy = page.headers()["content-security-policy"].to_str().unwrap();
    assert!(!policy.contains("com//") && !policy.contains(" //"), "{path}: {policy}");
}

#[laravel::test(app = at_the_root_of_its_host)]
async fn a_panel_at_the_root_of_its_host_links_to_no_other_host(app: Application) -> laravel::Result<()> {
    forge().await?;
    let admin: User = staff(Role::Admin).await?;
    let login = app.get(format!("{HOST}/login")).await;
    login.assert_ok();
    assert_links_here(&login, "/login");
    assert_eq!(login.assert_inertia().page().props["panel"]["path"], "");

    for path in [
        "/forge",
        "/forge/posts",
        "/forge/tags",
        "/forge/posts/create",
        "/forge/staff",
        "/forge/profile",
    ] {
        let page = app.get(format!("{HOST}{path}")).acting_as_past_challenge(&admin).await;
        assert_eq!(page.status(), 200, "{path}");
        assert_links_here(&page, path);
    }
    let posts = app
        .get(format!("{HOST}/forge/posts"))
        .acting_as_past_challenge(&admin)
        .await;
    assert_eq!(posts.assert_inertia().page().props["panel"]["path"], "/forge");
    // The catalog, and where an AI client discovers the server of its token.
    for path in ["/lang/en.js", "/.well-known/oauth-protected-resource/mcp"] {
        app.get(format!("{HOST}{path}")).await.assert_ok();
    }
    Ok(())
}
