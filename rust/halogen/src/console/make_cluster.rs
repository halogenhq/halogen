use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::project::{Flags, Note, PANEL, Project, report};

/// Create a cluster, which resources and pages join with `cluster = ..` to share one navigation item,
/// a path, a breadcrumb and a sub-navigation.
#[command("make:halogen-cluster")]
pub(super) async fn make_cluster(
    /// The cluster, such as `Website` or `WebsiteCluster`.
    name: String,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = flags
        .without_model("make:halogen-cluster")
        .and_then(|()| make(&base, &name, flags.force));
    report(console, made)
}

/// Writes `src/admin/clusters/<name>.rs` under the project at `base` and declares it in
/// `src/admin/clusters/mod.rs`. A cluster needs no registration: the panel finds it through the
/// resources and pages that join it.
pub(crate) fn make(base: &Path, name: &str, force: bool) -> Result<Vec<Note>, String> {
    let studly = name.studly();
    let base_name = studly
        .strip_suffix("Cluster")
        .filter(|base| !base.is_empty())
        .unwrap_or(&studly);
    let (cluster, snake, slug) = (format!("{base_name}Cluster"), base_name.snake(), base_name.kebab());
    let project = Project { base };
    let file = format!("src/admin/clusters/{snake}.rs");
    project.refuse_existing(&file, force)?;

    let title = base_name.headline();
    let values = [("cluster", cluster.as_str()), ("slug", &slug), ("title", &title)];
    project.write(&file, &project.render("cluster.rs.stub", &values))?;
    let mut notes = vec![Note::Done(format!("Created {file}."))];

    project.export("src/admin/clusters/mod.rs", &snake, &[&cluster], &mut notes)?;
    project.declare(PANEL, "clusters", &mut notes)?;
    notes.push(Note::Snippet(
        format!("Join {cluster} from a resource, a page, or the `PanelPage` of a custom page or a dashboard"),
        format!(
            "#[halogen::resource(model = .., policy = .., cluster = {cluster})]\n\
             #[halogen::page(policy = .., cluster = {cluster})]\n\
             const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<{cluster}>());"
        ),
    ));
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::scratch::Scratch;

    #[test]
    fn a_cluster_is_declared_in_the_clusters_module() {
        let project = Scratch::new(&[(
            "src/admin/mod.rs",
            "pub mod pages;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
             Panel::new(AdminPolicy::view_panel)\n}\n",
        )]);

        let notes = make(&project.0, "SiteSettings", false).unwrap();

        let cluster = project.read("src/admin/clusters/site_settings.rs");
        assert!(
            cluster.contains("#[derive(halogen::Cluster)]\n#[cluster(navigation_icon = Icon::LayoutGrid)]"),
            "{cluster}"
        );
        assert!(cluster.contains("pub struct SiteSettingsCluster;"), "{cluster}");
        assert!(cluster.contains("`/site-settings`"), "{cluster}");
        assert_eq!(
            project.read("src/admin/clusters/mod.rs"),
            "mod site_settings;\n\npub use site_settings::SiteSettingsCluster;\n"
        );
        assert!(project.read("src/admin/mod.rs").contains("pub mod clusters;"));
        assert!(
            notes
                .iter()
                .any(|note| matches!(note, Note::Snippet(_, code) if code.contains("cluster = SiteSettingsCluster"))),
            "{notes:?}"
        );
        assert!(
            notes.iter().any(|note| matches!(
                note,
                Note::Snippet(_, code) if code.contains("Some(ClusterInfo::of::<SiteSettingsCluster>())")
            )),
            "{notes:?}"
        );

        // The name may end with `Cluster`, and a second run refuses to overwrite it.
        let error = make(&project.0, "SiteSettingsCluster", false).unwrap_err();
        assert!(error.contains("site_settings.rs"), "{error}");
        make(&project.0, "SiteSettingsCluster", true).unwrap();
        assert_eq!(
            project
                .read("src/admin/clusters/mod.rs")
                .matches("SiteSettingsCluster")
                .count(),
            1
        );
    }
}
