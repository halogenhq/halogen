//! Who works under which title: a writer of The Forge alone finds no trace of The Anvil, whose every page and write
//! answers them as a title that doesn't exist would, and the admins run every title without being
//! listed. The cases of `tenancy/` have the menu of titles and the registration of another.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn a_writer_of_the_forge_alone_finds_no_trace_of_the_anvil(app: Application) -> laravel::Result<()> {
    let anvil = anvil().await?;
    let writer = staff(Role::Author).await?;
    let theirs = create!(Post::factory() { publication: &anvil, user: &writer, title: "Rust on the RP2350" }).await?;

    // Every route under a title, with The Anvil's slug, and The Anvil's own post wherever the route names a record:
    // the panel answers each as it answers a title that doesn't exist.
    let routes: Vec<(Method, String)> = app
        .routes()
        .iter()
        .filter(|route| route.uri.starts_with("/admin/{tenant"))
        .flat_map(|route| {
            let path = route
                .uri
                .split('/')
                .map(|segment| match segment {
                    segment if segment.starts_with("{tenant") => anvil.slug.clone(),
                    segment if segment.starts_with('{') => theirs.id.to_string(),
                    segment => segment.to_owned(),
                })
                .collect::<Vec<_>>()
                .join("/");
            route
                .methods
                .iter()
                .filter(|method| *method != "HEAD")
                .map(move |method| {
                    let method = match method.as_str() {
                        "ANY" => Method::GET,
                        method => Method::from_bytes(method.as_bytes()).expect("an HTTP method"),
                    };
                    (method, path.clone())
                })
        })
        .collect();
    assert!(routes.len() > 50, "the panel's routes under a title: {}", routes.len());
    // MCP and the API ignore the panel session. The writer's token reaches no further than the writer.
    let token = app.halogen().access_token(&writer).scopes(Scope::ALL).create().await?;
    let api = format!("/admin/{}/api", anvil.slug);
    let mcp = format!("/admin/{}/mcp", anvil.slug);
    for (method, path) in routes {
        let request = app.request(method.clone(), &path).header("accept", "application/json");
        let response = if path == mcp || path.starts_with(&api) {
            request.token(&token).await
        } else {
            request.acting_as_past_challenge(&writer).await
        };
        // MCP's endpoint takes a `POST` alone, under any title.
        let expected = if path == mcp && method != Method::POST {
            405
        } else {
            404
        };
        assert_eq!(response.status(), expected, "{method} {path}");
    }
    app.get("/admin/press/meetups")
        .acting_as_past_challenge(&writer)
        .await
        .assert_not_found();
    app.get("/write/anvil/meetups")
        .acting_as(&writer)
        .await
        .assert_not_found();
    assert_eq!(Post::find_or_fail(theirs.id).await?.title, "Rust on the RP2350");
    Ok(())
}

#[laravel::test]
async fn mcp_and_the_api_answer_an_unreachable_title_as_a_missing_one(app: Application) -> laravel::Result<()> {
    let anvil = anvil().await?;
    let writer = staff(Role::Author).await?;
    let token = app.halogen().access_token(&writer).create().await?;

    for (method, route) in [(Method::POST, "mcp"), (Method::GET, "api/posts")] {
        let request = |slug: &str| {
            app.request(method.clone(), format!("/admin/{slug}/{route}"))
                .header("accept", "application/json")
        };
        for slug in [anvil.slug.as_str(), "press"] {
            request(slug)
                .acting_as_past_challenge(&writer)
                .await
                .assert_status(401)
                .assert_header_contains("www-authenticate", "Bearer ");
        }
        let hidden = request(&anvil.slug).token(&token).await;
        let missing = request("press").token(&token).await;
        hidden.assert_not_found();
        missing.assert_not_found();
        assert_eq!(hidden.text(), missing.text(), "{route}");
    }
    Ok(())
}

#[laravel::test]
async fn an_admin_runs_every_title_without_being_listed(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    // An admin whom no title lists.
    let admin = User::factory().role(Role::Admin).create().await?;

    for title in [&forge, &anvil] {
        app.halogen()
            .tenant(title)
            .index::<PostResource>()
            .acting_as_past_challenge(&admin)
            .await
            .assert_ok();
    }
    app.get("/admin/press")
        .acting_as_past_challenge(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn an_admin_without_a_title_lands_on_registration(app: Application) -> laravel::Result<()> {
    let admin = User::factory().role(Role::Admin).create().await?;
    app.get("/admin")
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect_to("/admin/new");
    app.get("/admin/new").acting_as_past_challenge(&admin).await.assert_ok();
    Ok(())
}
