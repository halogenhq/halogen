use std::path::Path;

use laravel::console::{Console, command};
use laravel::str::Str;

use super::edit;
use super::project::{Flags, Note, Project, report};
use super::stubs::render;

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
    project.write(&file, &render(&project.stub("cluster.rs.stub"), &values))?;
    let mut notes = vec![Note::Done(format!("Created {file}."))];

    let clusters = "src/admin/clusters/mod.rs";
    let source = project.read(clusters).unwrap_or_default();
    project.write(clusters, &edit::add_module(&source, &snake, &cluster))?;
    let admin = "src/admin/mod.rs";
    if let Ok(source) = project.read(admin) {
        project.write(admin, &edit::add_public_module(&source, "clusters"))?;
    }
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
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("halogen-make-cluster-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join("src/admin")).unwrap();
            fs::write(
                dir.join("src/admin/mod.rs"),
                "pub mod pages;\n\nuse halogen::Panel;\n\npub fn panel() -> Panel<User> {\n    \
                 Panel::new(AdminPolicy::view_panel)\n}\n",
            )
            .unwrap();
            Self(dir)
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.0.join(file)).unwrap()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_cluster_is_declared_in_the_clusters_module() {
        let project = Scratch::new("declare");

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
