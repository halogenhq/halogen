//! The `halogen:install` and `halogen:stubs` commands and the `make:halogen-*` generators, which
//! `HalogenServiceProvider` and the panel register, and `halogen:prune`, which needs the panel.

mod edit;
mod install;
mod make_action;
mod make_component;
mod make_exporter;
mod make_importer;
mod make_page;
mod make_plugin;
mod make_relation_manager;
mod make_resource;
mod make_widget;
mod model;
mod project;
mod prune;
mod stub;
mod stubs;

pub(crate) use prune::PanelFiles;
