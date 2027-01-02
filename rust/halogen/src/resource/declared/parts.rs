use std::any::TypeId;
use std::fmt;

use laravel::db::Condition;
use serde_json::Value;

use super::Policy;
use crate::action::actions::ActionsSpec;
use crate::action::bulk::BulkActionsSpec;
use crate::cluster::ClusterInfo;
use crate::dialog_options::OptionsForm;
use crate::entries::infolist::InfolistSpec;
use crate::export::ExportSpec;
use crate::form::FormSpec;
use crate::i18n::Label;
use crate::import::Importer;
use crate::model_type::ModelType;
use crate::navigation::NavigationParent;
use crate::page::SubNavigationPage;
use crate::panel::AbilityList;
use crate::relation_manager::RelationManager;
use crate::resource::engine::facts::RecordFacts;
use crate::resource::engine::model::ModelFacts;
use crate::resource::engine::writes::WriteFacts;
use crate::resource::{Exposure, Labels, LensSpec, Revisions};
use crate::schema::{BuiltinActionName, Icon, Width};
use crate::site::Site;
use crate::table::spec::TableSpec;
use crate::tenancy::TenantOwnership;
use crate::widgets::WidgetConfiguration;

/// What `#[halogen::resource]` and `#[halogen::relation_manager]` declare of a resource, built once at
/// boot: its builders, its actions and the facts of its model and its declaration, which the panel reads
/// with no type of the host's.
pub struct ResourceParts<U> {
    /// The form.
    pub form: FormSpec,
    /// The View page's infolist, when it has one.
    pub infolist: Option<InfolistSpec>,
    /// The list's table.
    pub table: TableSpec,
    /// Its lenses.
    pub lenses: Vec<LensSpec>,
    /// The export, when it has one.
    pub export: Option<ExportSpec>,
    /// The import, when it has one.
    pub import: Option<Importer>,
    /// The slug and the names of its records.
    pub labels: Labels,
    /// What the boot check reports of the declaration.
    pub problems: Vec<String>,
    /// The line that declares it.
    pub site: Site,
    /// The revisions of its schema, by panel and locale.
    pub revisions: Revisions,
    /// The actions of a row.
    pub record_actions: ActionsSpec<U>,
    /// The actions of the selected rows.
    pub toolbar_actions: BulkActionsSpec<U>,
    /// The list page's header actions.
    pub index_actions: ActionsSpec<U>,
    /// The create page's header actions.
    pub create_actions: ActionsSpec<U>,
    /// The edit page's header actions.
    pub edit_actions: ActionsSpec<U>,
    /// The View page's header actions.
    pub view_actions: ActionsSpec<U>,
    /// The actions that run on a record without a place on its pages.
    pub hidden_actions: ActionsSpec<U>,
    /// The relation managers of a record's pages.
    pub relation_managers: Vec<RelationManager<U>>,
    /// The widgets above the list.
    pub header_widgets: Vec<WidgetConfiguration<U>>,
    /// The widgets below the list.
    pub footer_widgets: Vec<WidgetConfiguration<U>>,
    /// The pages of a record's sub-navigation.
    pub sub_navigation: Vec<SubNavigationPage<U>>,
    /// What AI may do with its records.
    pub ai: Exposure,
    /// What the API opens.
    pub api: Exposure,
    /// What the application's own code reaches: everything, as the records of a resource without pages read and take
    /// them.
    pub program: Exposure,
    /// The attributes that the edit page reads of a record, or `None` for all of them.
    pub edit_attributes: Option<Vec<&'static str>>,
    /// How its records read, whatever holds them.
    pub record: RecordFacts,
    /// Its model, or `None` for records that a store holds.
    pub model: Option<&'static ModelFacts>,
    /// How its writes go.
    pub writes: &'static WriteFacts,
    /// The resource's policy. A relation manager has none, and asks its related resource.
    pub policy: Option<Policy<U>>,
    /// The facts of its declaration.
    pub facts: ResourceFacts,
}

impl<U: Send + Sync + 'static> ResourceParts<U> {
    /// Lists in `list` what its parts check beside its policy: its record pages' `policy`, its actions' own
    /// `authorize`, and the abilities of its form, table, infolist, lenses, modals, widgets and relation managers, each
    /// manager's export and import among them.
    pub fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        self.form.list_abilities(list);
        self.table.list_abilities(list);
        if let Some(infolist) = &self.infolist {
            infolist.list_abilities(list);
        }
        for lens in &self.lenses {
            list.ability(lens.visible_ability::<U>());
            lens.table.list_abilities(list);
        }
        for actions in self.action_lists().chain([&self.hidden_actions]) {
            actions.list_abilities(list);
        }
        self.toolbar_actions.list_abilities(list);
        for (_, form) in self.modal_forms() {
            form.list_abilities(list);
        }
        for widget in self.header_widgets.iter().chain(&self.footer_widgets) {
            widget.list_abilities(list);
        }
        for page in &self.sub_navigation {
            page.list_abilities(list);
        }
        for manager in &self.relation_managers {
            list.relation_manager(manager.manager());
        }
    }

    /// The lists of the actions that show on a record: a row's, those of the headers of its edit and View pages, and
    /// those that its other pages and its relation managers' headers show.
    pub(crate) fn lists_on_record(&self) -> impl Iterator<Item = &ActionsSpec<U>> {
        [&self.record_actions, &self.edit_actions, &self.view_actions]
            .into_iter()
            .chain(self.placed_lists().map(|(_, actions)| actions))
    }

    /// The lists of the actions that it shows, but the toolbar's.
    pub(crate) fn action_lists(&self) -> impl Iterator<Item = &ActionsSpec<U>> {
        [
            &self.record_actions,
            &self.index_actions,
            &self.create_actions,
            &self.edit_actions,
            &self.view_actions,
        ]
        .into_iter()
        .chain(self.placed_lists().map(|(_, actions)| actions))
    }

    /// The actions in the headers of its record pages and its relation managers, each with what its boot problems call
    /// the place.
    pub(crate) fn placed_lists(&self) -> impl Iterator<Item = (String, &ActionsSpec<U>)> {
        let pages = self.sub_navigation.iter().filter_map(|page| {
            Some((
                format!("record page `{}`", page.record_page()?.slug()),
                page.header_actions()?,
            ))
        });
        pages.chain(self.relation_managers.iter().filter_map(|registered| {
            let manager = registered.manager();
            Some((
                format!("relation manager `{}`", manager.relationship()),
                manager.owner_actions()?,
            ))
        }))
    }

    /// The forms of the modals of the actions that it places, their footer actions' included, by the
    /// action's name.
    pub fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        let mut forms = self.toolbar_actions.modal_forms();
        for actions in self.action_lists().chain([&self.hidden_actions]) {
            forms.extend(actions.modal_forms());
        }
        for action in [BuiltinActionName::Export, BuiltinActionName::Import] {
            forms.extend(self.options_form(action).map(|form| (action.as_str(), form)));
        }
        forms
    }

    /// The form of the options that the dialog of the export or the import asks for, if any.
    pub fn options_form(&self, action: BuiltinActionName) -> Option<&FormSpec> {
        match action {
            BuiltinActionName::Export => self.export.as_ref()?.options_form(),
            BuiltinActionName::Import => self.import.as_ref()?.options_form(),
            _ => None,
        }
        .map(OptionsForm::form)
    }
}

/// The facts of a resource's declaration that its arguments and its model give.
#[derive(Debug, Clone)]
pub struct ResourceFacts {
    /// The column that titles a record.
    pub title_attribute: Option<&'static str>,
    /// The widest that its pages' content grows.
    pub max_content_width: Option<Width>,
    /// Whether the form's actions stick to the bottom of the page.
    pub form_actions_are_sticky: bool,
    /// Whether a record's pages lead to no previous or next record of the list.
    pub without_record_navigation: bool,
    /// The delay, in milliseconds, after which the edit page saves a change.
    pub autosave: Option<u32>,
    /// The columns that a create must fill, which a form that creates records must have.
    pub required: Vec<&'static str>,
    /// The relationships of the form's selects, its links and its children, each with its related model.
    pub relationships: Vec<(&'static str, ModelType)>,
    /// The relations that the infolist's entries read, each with its related model.
    pub entry_relations: Vec<(&'static str, ModelType)>,
    /// The table's relationship filters.
    pub relation_filters: Vec<&'static str>,
    /// Its place in the navigation.
    pub navigation: NavigationFacts,
    /// The cluster that it belongs to.
    pub cluster: Option<ClusterInfo>,
    /// Whether its records are created and edited in a modal of the list.
    pub is_simple: bool,
    /// Whether the resource creates records, as its configuration says.
    pub creates: bool,
    /// Whether it has a create page.
    pub has_create_page: bool,
    /// The slug of the registration that its configuration replaces.
    pub default_registration_slug: Option<String>,
    /// How a tenant owns its records.
    pub tenant_ownership: TenantOwnership,
    /// The condition of the request's tenant's records, of a resource that tenants own.
    pub tenant_condition: Option<fn() -> Condition>,
    /// Whether its pages need the tenant's subscription, unless the panel says.
    pub requires_tenant_subscription: Option<bool>,
    /// Whether it words the heading of a record's pages.
    pub has_record_headings: bool,
    /// The model of the resource that it nests under.
    pub parent_model: Option<TypeId>,
    /// Whether the global search looks in its records.
    pub has_global_search: bool,
    /// Whether its records' activity is shown.
    pub has_activity_log: bool,
    /// Whether its records have discussions.
    pub has_discussions: bool,
    /// Whether Restore puts back the values that its records' timelines kept.
    pub is_restorable: bool,
    /// Whether the development server describes it.
    pub has_development: bool,
    /// Reads the value that the create page's URL fills in a field, as its column's.
    pub decode: fn(&str, Value) -> Option<Value>,
    /// What a record has beside its row in the list.
    pub record_pages: RecordPages,
    /// Whether it has pages: a resource that declares no form and no table has none, and reaches its users through
    /// the HTTP API, the MCP server and the application's code alone.
    pub has_pages: bool,
}

/// What a resource's record has beside its row in the list, which the abilities that a page shows follow. A resource
/// may leave out a page, and a store the write that it can't serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordPages {
    /// Its View page.
    pub view: bool,
    /// Its edit page.
    pub edit: bool,
    /// Its update, which an editable column runs without the edit page.
    pub update: bool,
    /// Its delete.
    pub delete: bool,
}

/// Where the resource stands in the panel's navigation.
#[derive(Debug, Clone, Default)]
pub struct NavigationFacts {
    /// The icon.
    pub icon: Option<Icon>,
    /// The group.
    pub group: Option<Label>,
    /// The place among the group's items.
    pub sort: Option<i32>,
    /// The item that it stands under.
    pub parent_item: Option<NavigationParent>,
    /// The icon while its pages are open.
    pub active_icon: Option<Icon>,
    /// Whether it has an item.
    pub should_register: bool,
    /// Whether its item has a badge.
    pub badge: bool,
}

impl<U> fmt::Debug for ResourceParts<U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResourceParts")
            .field("slug", &self.labels.slug)
            .field("facts", &self.facts)
            .finish_non_exhaustive()
    }
}
