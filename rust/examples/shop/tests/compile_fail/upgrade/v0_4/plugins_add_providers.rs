//#region upgrade/0-4/plugin-providers-before
use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;

/// How long a link has to answer, which the deploy sets.
#[derive(Clone, Section)]
pub struct LinkCheckerConfig {
    #[env("LINK_CHECKER_TIMEOUT", default = 5)]
    pub timeout: u64,
}

#[derive(Default)]
pub struct LinkChecker;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for LinkChecker {
    const ID: &'static str = "link-checker";
    const SCHEMA: u32 = 1;
    type Config = LinkCheckerConfig;

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn services(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }

    fn register(&self, panel: Panel<U, P>, _config: &LinkCheckerConfig) -> Panel<U, P> {
        panel
    }
}
//#endregion upgrade/0-4/plugin-providers-before

fn main() {}
