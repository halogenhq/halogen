//! Halogen's commands: `halogen:doctor`, `halogen:prune`, `halogen:forget-user` and `halogen:openapi`, which need
//! the panel, `halogen:lang`, `halogen:down` and `halogen:up`, with the `dev-mcp` feature, `halogen:mcp`, and, with the
//! `generators` feature, the `halogen:install` and `halogen:stubs` commands and the `make:halogen-*`
//! generators, which `HalogenServiceProvider` and the panel register.

pub(crate) mod default_order;
pub(crate) mod doctor;
mod down;
#[cfg(feature = "generators")]
mod edit;
mod forget_user;
#[cfg(feature = "generators")]
mod install;
mod lang;
#[cfg(feature = "generators")]
mod make_action;
#[cfg(feature = "generators")]
mod make_cluster;
#[cfg(feature = "generators")]
mod make_component;
#[cfg(feature = "generators")]
mod make_dashboard;
#[cfg(feature = "generators")]
mod make_exporter;
#[cfg(feature = "generators")]
mod make_icon_set;
#[cfg(feature = "generators")]
mod make_importer;
#[cfg(feature = "generators")]
mod make_page;
#[cfg(feature = "generators")]
mod make_panel;
#[cfg(feature = "generators")]
mod make_plugin;
#[cfg(feature = "generators")]
mod make_relation_manager;
#[cfg(feature = "generators")]
mod make_resource;
#[cfg(feature = "generators")]
mod make_theme;
#[cfg(feature = "generators")]
mod make_widget;
#[cfg(feature = "dev-mcp")]
mod mcp;
#[cfg(feature = "generators")]
mod model;
mod openapi;
#[cfg(feature = "generators")]
mod package_scripts;
#[cfg(feature = "generators")]
mod project;
mod prune;
#[cfg(all(test, feature = "generators"))]
mod scratch;
mod ssr;
#[cfg(feature = "generators")]
mod stub;
#[cfg(feature = "generators")]
mod unreleased;
mod up;

pub(crate) use doctor::PanelDoctor;
pub(crate) use prune::PanelFiles;
pub(crate) use ssr::PanelSsr;
