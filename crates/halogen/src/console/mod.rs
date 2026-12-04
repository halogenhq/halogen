//! The `halogen:install`, `make:halogen-resource`, `make:halogen-relation-manager`,
//! `make:halogen-page`, `make:halogen-component`, `make:halogen-widget`, `make:halogen-exporter` and
//! `make:halogen-importer` commands, which `HalogenServiceProvider` and the panel register, and
//! `halogen:prune`, which needs the panel.

mod edit;
mod install;
mod make_component;
mod make_exporter;
mod make_importer;
mod make_page;
mod make_relation_manager;
mod make_resource;
mod make_widget;
mod model;
mod project;
mod prune;
mod stub;

pub(crate) use prune::PanelFiles;
