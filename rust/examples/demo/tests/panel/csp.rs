//! The panel's Content Security Policy: style elements need the response's nonce as scripts do, and
//! the browsers report what it refused to the panel's own route, which the newsroom's log keeps.

use laravel::testing::prelude::*;
use serde_json::json;

/// What a browser with the Reporting API sends for a style element without the nonce.
fn reporting_api_report() -> String {
    json!([{
        "type": "csp-violation",
        "url": "http://localhost/admin/forge/posts",
        "body": {
            "documentURL": "http://localhost/admin/forge/posts?search=draft",
            "effectiveDirective": "style-src-elem",
            "blockedURL": "inline",
            "sourceFile": "http://localhost/build/halogen-extensions/extensions.js",
            "lineNumber": 4,
            "disposition": "enforce",
        },
    }])
    .to_string()
}

#[laravel::test]
async fn style_elements_need_the_nonce_and_reports_go_to_the_panel(app: Application) {
    let login = app.get("/admin/login").await;
    login.assert_ok();
    let policy = login.header("content-security-policy").unwrap_or_default().to_owned();
    let nonce = policy
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("the policy's nonce");
    assert!(
        policy.contains(&format!(
            "; style-src-elem 'self' 'nonce-{nonce}'; style-src-attr 'unsafe-inline';"
        )),
        "{policy}"
    );
    // The venue's map picker draws OpenStreetMap's tiles.
    assert!(
        policy.contains("; img-src 'self' data: blob: https://tile.openstreetmap.org;"),
        "{policy}"
    );
    assert!(
        policy.ends_with("; report-uri http://localhost/admin/csp-reports; report-to halogen-csp"),
        "{policy}"
    );
    login.assert_header(
        "reporting-endpoints",
        r#"halogen-csp="http://localhost/admin/csp-reports""#,
    );
}

#[laravel::test]
async fn the_panel_logs_both_kinds_of_report_without_a_session(app: Application) {
    // No CSRF token: browsers send the reports without the page's cookies.
    app.post("/admin/csp-reports")
        .header("content-type", "application/reports+json")
        .body(reporting_api_report())
        .await
        .assert_status(204);
    let report_uri = json!({
        "csp-report": {
            "document-uri": "http://localhost/admin",
            "effective-directive": "script-src-elem",
            "blocked-uri": "https://cdn.example.com/widget.js",
            "disposition": "enforce",
        },
    });
    app.post("/admin/csp-reports")
        .header("content-type", "application/csp-report")
        .body(report_uri.to_string())
        .await
        .assert_status(204);
    app.post("/admin/csp-reports")
        .header("content-type", "application/csp-report")
        .body("not a report")
        .await
        .assert_status(400);
}

#[laravel::test]
async fn each_address_sends_at_most_sixty_reports_a_minute(app: Application) {
    for _ in 0..60 {
        app.post("/admin/csp-reports")
            .header("content-type", "application/reports+json")
            .body(reporting_api_report())
            .await
            .assert_status(204);
    }
    app.post("/admin/csp-reports")
        .header("content-type", "application/reports+json")
        .body(reporting_api_report())
        .await
        .assert_status(429);
    app.post("/admin/csp-reports")
        .header("content-type", "application/reports+json")
        .body(vec![b' '; 65 * 1024])
        .with_ip([10, 0, 0, 2])
        .await
        .assert_status(413);
}
