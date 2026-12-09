//! Halogen's guide, `crates/halogen/docs`, its READMEs and the agent skill that `halogen:install --agents`
//! writes, whose code samples compile here as doctests against The Forge's models: `halogen` builds
//! without a database driver, so its own doctests can't declare a model. `crates/halogen/tests/docs.rs`
//! checks that every page is listed.

macro_rules! pages {
    ($($page:ident = $file:literal,)*) => {
        $(
            #[doc = include_str!(concat!("../../../", $file))]
            pub struct $page;
        )*
    };
}

pages! {
    Readme = "README.md",
    CrateReadme = "crates/halogen/README.md",
    Index = "crates/halogen/docs/README.md",
    Installation = "crates/halogen/docs/installation.md",
    Resources = "crates/halogen/docs/resources.md",
    Fields = "crates/halogen/docs/fields.md",
    Columns = "crates/halogen/docs/columns.md",
    Filters = "crates/halogen/docs/filters.md",
    Actions = "crates/halogen/docs/actions.md",
    Entries = "crates/halogen/docs/entries.md",
    Panel = "crates/halogen/docs/panel.md",
    ActivityLog = "crates/halogen/docs/activity-log.md",
    Discussions = "crates/halogen/docs/discussions.md",
    AiAccess = "crates/halogen/docs/ai-access.md",
    Plugins = "crates/halogen/docs/plugins.md",
    Renderers = "crates/halogen/docs/renderers.md",
    Testing = "crates/halogen/docs/testing.md",
    Security = "crates/halogen/docs/security.md",
    Deployment = "crates/halogen/docs/deployment.md",
    Upgrade = "crates/halogen/docs/upgrade.md",
    VersionSupport = "crates/halogen/docs/version-support.md",
    Contributing = "crates/halogen/docs/contributing.md",
    Positioning = "crates/halogen/docs/positioning.md",
    AgentSkill = "crates/halogen/resources/agents/halogen/SKILL.md",
}
