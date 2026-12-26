use laravel::config::app::Environment;
use laravel::inertia::Props;
use laravel::str::Str;

use crate::PanelUser;
use crate::http::policy_method;
use crate::navigation::has_place;
use crate::panel::AnyPanel;
use crate::schema::props::{HiddenResource, HomeGuide};

/// What the home of a panel without a dashboard says beside the menu that every page has.
pub(super) async fn props<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Props> {
    let app = &laravel::config().app;
    if is_empty(panel) {
        return Ok(Props::new().with("guide", guide(panel.id(), matches!(app.env, Environment::Local))));
    }
    let hidden = if app.debug {
        hidden_resources(panel, user).await?
    } else {
        Vec::new()
    };
    Ok(if hidden.is_empty() {
        Props::new()
    } else {
        Props::new().with("hiddenResources", hidden)
    })
}

// The profile and a tenant's pages belong to an account, so a panel that has them alone is empty.
fn is_empty<U: PanelUser>(panel: &AnyPanel<U>) -> bool {
    let belongs_to_account = |page| panel.is_profile(page) || panel.tenancy.is_tenant_page(page);
    panel.resources.is_empty() && panel.pages.iter().all(|page| belongs_to_account(page.page_type()))
}

fn guide(panel: &str, is_local: bool) -> HomeGuide {
    let option = if panel == "admin" {
        String::new()
    } else {
        format!(" --panel {}", panel.studly())
    };
    HomeGuide {
        resource_command: format!("laravel make:halogen-resource Product{option}"),
        dashboard_command: format!("laravel make:halogen-dashboard Overview --home{option}"),
        // `halogen:install` writes the admin panel's rule, and `make:halogen-panel` leaves another's to its own module.
        access_file: if panel == "admin" {
            "src/policies/admin.rs".to_owned()
        } else {
            format!("src/{}/mod.rs", panel.replace('-', "_"))
        },
        is_local,
        docs_url: "https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart".to_owned(),
    }
}

async fn hidden_resources<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<Vec<HiddenResource>> {
    let mut hidden = Vec::new();
    for resource in &panel.resources {
        let resource = &**resource;
        if !has_place(panel, user, resource).await? || resource.authorization().can_view_any(Some(user)).await? {
            continue;
        }
        hidden.push(HiddenResource {
            label: resource.navigation().navigation_label(),
            policy_method: policy_method(resource, "view_any"),
        });
    }
    Ok(hidden)
}

#[cfg(test)]
mod tests {
    use super::guide;

    #[test]
    fn the_guide_says_when_the_application_runs_locally() {
        assert!(guide("admin", true).is_local);
        assert!(!guide("admin", false).is_local);
    }

    #[test]
    fn the_guide_names_the_file_that_the_panels_own_generator_wrote() {
        assert_eq!(guide("admin", false).access_file, "src/policies/admin.rs");
        assert_eq!(guide("back-office", false).access_file, "src/back_office/mod.rs");
    }

    #[test]
    fn the_guide_names_a_panel_beside_the_admin_panel_in_its_commands() {
        assert_eq!(
            guide("admin", false).resource_command,
            "laravel make:halogen-resource Product"
        );
        let guide = guide("back-office", false);
        assert_eq!(
            guide.resource_command,
            "laravel make:halogen-resource Product --panel BackOffice"
        );
        assert_eq!(
            guide.dashboard_command,
            "laravel make:halogen-dashboard Overview --home --panel BackOffice"
        );
    }
}
