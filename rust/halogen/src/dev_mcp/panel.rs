use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::tools::{Failure, Outcome};
use super::{ComponentAbility, JsonSchemas};
use crate::ai::Operation;
use crate::form::FieldAccess;
use crate::panel::AnyPanel;
use crate::redaction::{redact, redact_user_defaults};
use crate::resource::Exposure;
use crate::resource::ResourceDevelopment;
use crate::resource::{PageAnswer, PageForm, RecordLessPage};
use crate::schema::ActionItem;
use crate::tenancy::Identified;
use crate::workplace::Workplace;
use crate::{PanelUser, Resource, i18n, schema};

/// A panel as the development server reads it, whatever its users' type.
pub(crate) trait DevelopmentPanel: Send + Sync {
    fn id(&self) -> &'static str;

    fn summary(&self) -> PanelSummary;

    fn describe(&self, resource: &str) -> Outcome<Value>;

    fn page_schema<'a>(&'a self, resource: &'a str, page: ResourcePageName, user: &'a str) -> PageSchemaFuture<'a>;
}

type PageSchemaFuture<'a> = Pin<Box<dyn Future<Output = Outcome<Value>> + Send + 'a>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ResourcePageName {
    Index,
    Create,
    Edit,
    View,
}

impl ResourcePageName {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::Create => "create",
            Self::Edit => "edit",
            Self::View => "view",
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct PanelSummary {
    id: &'static str,
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    renderer: Option<&'static str>,
    tenancy: bool,
    plugins: Vec<PluginSummary>,
    resources: Vec<ResourceSummary>,
}

#[derive(Debug, Serialize)]
struct PluginSummary {
    id: &'static str,
    name: &'static str,
    version: Option<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResourceSummary {
    slug: String,
    model: &'static str,
    label: String,
    pages: Vec<ResourcePageName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parent: Option<String>,
    relation_managers: Vec<RelationManagerSummary>,
    policy: Vec<PolicyMethod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ai_access: Option<Access>,
    #[serde(skip_serializing_if = "Option::is_none")]
    api_access: Option<Access>,
}

#[derive(Debug, Serialize)]
struct RelationManagerSummary {
    name: &'static str,
    label: String,
}

#[derive(Debug, Serialize)]
struct PolicyMethod {
    ability: &'static str,
    method: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Access {
    operations: Vec<&'static str>,
    actions: Vec<&'static str>,
    bulk_actions: Vec<&'static str>,
    relation_managers: Vec<&'static str>,
    excluded_fields: Vec<&'static str>,
}

impl Access {
    fn of(exposure: &Exposure) -> Option<Self> {
        let operations = [
            (Operation::Read, "read"),
            (Operation::Create, "create"),
            (Operation::Update, "update"),
            (Operation::Delete, "delete"),
        ];
        exposure.is_open().then(|| Self {
            operations: operations
                .into_iter()
                .filter(|(operation, _)| exposure.allows(operation))
                .map(|(_, name)| name)
                .collect(),
            actions: exposure.actions().to_vec(),
            bulk_actions: exposure.bulk_actions().to_vec(),
            relation_managers: exposure.relation_managers().to_vec(),
            excluded_fields: exposure.excluded_fields().to_vec(),
        })
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResourceDescription {
    panel: &'static str,
    resource: ResourceSummary,
    schema: schema::Resource,
    header_actions: HeaderActions,
    widgets: Vec<WidgetSummary>,
    abilities: Vec<ComponentAbility>,
    json_schemas: JsonSchemas,
}

#[derive(Debug, Serialize)]
struct HeaderActions {
    index: Vec<ActionItem>,
    create: Vec<ActionItem>,
    edit: Vec<ActionItem>,
    view: Vec<ActionItem>,
}

#[derive(Debug, Serialize)]
struct WidgetSummary {
    name: String,
    component: &'static str,
    place: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageSchema<'a> {
    panel: &'static str,
    resource: &'a str,
    page: ResourcePageName,
    schema: schema::Resource,
    header_actions: Vec<ActionItem>,
}

impl<U: PanelUser> DevelopmentPanel for AnyPanel<U> {
    fn id(&self) -> &'static str {
        self.id.id
    }

    fn summary(&self) -> PanelSummary {
        self.enter();
        PanelSummary {
            id: self.id.id,
            path: self.path.to_string(),
            domain: self.domain.as_deref().map(str::to_owned),
            renderer: self.renderer(),
            tenancy: self.has_tenancy(),
            plugins: self
                .installed_plugins
                .iter()
                .map(|plugin| PluginSummary {
                    id: plugin.id,
                    name: plugin.name,
                    version: plugin.version,
                })
                .collect(),
            resources: self
                .resources
                .iter()
                .filter_map(|resource| Some(self.resource_summary(&**resource, resource.development()?)))
                .collect(),
        }
    }

    fn describe(&self, slug: &str) -> Outcome<Value> {
        self.enter();
        let (resource, development) = self.developed(slug)?;
        let declaration = development.declaration();
        let mut declared = resource.schema().declared();
        // A plugin's columns follow the resource's own, which `declared` lists without those that only some users see.
        let added = declared
            .table
            .columns
            .into_iter()
            .filter(|column| declaration.table.columns.iter().all(|own| own.name != column.name));
        let columns = declaration.table.columns.iter().cloned().chain(added).collect();
        declared.table = schema::Table {
            columns,
            record_actions: declared.table.record_actions,
            toolbar_actions: declared.table.toolbar_actions,
            importer: declared.table.importer,
            exporter: declared.table.exporter,
            ..declaration.table
        };
        let headers = resource.schema().page_headers();
        let widgets = |place, widgets: &[crate::widgets::WidgetConfiguration<U>]| -> Vec<WidgetSummary> {
            widgets
                .iter()
                .map(|widget| WidgetSummary {
                    name: widget.name().to_owned(),
                    component: widget.component(),
                    place,
                })
                .collect()
        };
        let mut placed = widgets("header", resource.schema().header_widgets());
        placed.extend(widgets("footer", resource.schema().footer_widgets()));
        let lenses = resource.navigation().lenses().iter().filter_map(|lens| {
            let ability = lens.visible_ability::<U>()?.ability()?;
            Some(ComponentAbility::lens(lens.name(), ability))
        });
        shown(&ResourceDescription {
            panel: self.id.id,
            resource: self.resource_summary(resource, development),
            schema: declared,
            header_actions: HeaderActions {
                index: headers.index,
                create: headers.create,
                edit: headers.edit,
                view: headers.view,
            },
            widgets: placed,
            abilities: declaration.abilities.into_iter().chain(lenses).collect(),
            json_schemas: declaration.json_schemas,
        })
    }

    fn page_schema<'a>(&'a self, slug: &'a str, page: ResourcePageName, key: &'a str) -> PageSchemaFuture<'a> {
        Box::pin(self.page_schema_as(slug, page, key))
    }
}

impl<U: PanelUser> AnyPanel<U> {
    // Labels are in the panel's locale: its `locale_with` reads a request.
    fn enter(&self) {
        Workplace::of(self, None).enter();
        i18n::set_locale(self.locale());
        i18n::share_attributes(&self.localization.translator, self.locale());
    }

    fn developed(&self, slug: &str) -> Outcome<(&dyn Resource<U>, &dyn ResourceDevelopment<U>)> {
        let named = || {
            self.resources
                .iter()
                .filter(|resource| resource.identity().slug() == slug)
        };
        named()
            .find(|resource| resource.identity().parent_model().is_none())
            .or_else(|| named().next())
            .and_then(|resource| Some((&**resource, resource.development()?)))
            .ok_or_else(|| {
                Failure::Refused(format!(
                    "The panel `{}` has no resource `{slug}`. Find one with `list-resources`.",
                    self.id.id
                ))
            })
    }

    fn resource_summary(
        &self,
        resource: &dyn Resource<U>,
        development: &dyn ResourceDevelopment<U>,
    ) -> ResourceSummary {
        let managers = resource.schema().relation_managers().iter().map(|manager| {
            let manager = manager.manager();
            RelationManagerSummary {
                name: manager.relationship(),
                label: manager.title(),
            }
        });
        ResourceSummary {
            slug: resource.identity().slug().to_owned(),
            model: development.model_name(),
            label: resource.navigation().navigation_label(),
            pages: pages(resource),
            parent: self
                .parent_of(resource)
                .map(|parent| parent.identity().slug().to_owned()),
            relation_managers: managers.collect(),
            policy: development
                .policy()
                .into_iter()
                .map(|(ability, method)| PolicyMethod { ability, method })
                .collect(),
            ai_access: Access::of(resource.schema().ai_access()),
            api_access: Access::of(resource.schema().api_access()),
        }
    }

    async fn find_user(&self, key: &str) -> laravel::Result<Option<U>> {
        for development in self.resources.iter().filter_map(|resource| resource.development()) {
            if let Some(user) = development.find_user(key).await? {
                return Ok(Some(user));
            }
        }
        Ok(None)
    }

    async fn page_schema_as(&self, slug: &str, page: ResourcePageName, key: &str) -> Outcome<Value> {
        self.enter();
        let id = self.id.id;
        let (resource, _) = self.developed(slug)?;
        let pages = pages(resource);
        if !pages.contains(&page) {
            let pages: Vec<_> = pages.into_iter().map(ResourcePageName::as_str).collect();
            return Err(Failure::Refused(format!(
                "The resource `{slug}` has no `{}` page. Its pages: {}.",
                page.as_str(),
                pages.join(", ")
            )));
        }
        let Some(user) = self.find_user(key).await? else {
            return Err(Failure::Refused(format!(
                "The panel `{id}` has no user with the key `{key}`."
            )));
        };
        if !self.access.rule.check(&user).await?.allowed() {
            return Err(Failure::Refused(format!(
                "The panel `{id}` doesn't let the user `{key}` in."
            )));
        }
        if let Some(tenant) = self.default_tenant(&user).await? {
            let Some(tenant) = tenant else {
                return Err(Failure::Refused(format!(
                    "The user `{key}` has no tenant in the panel `{id}`."
                )));
            };
            tenant.enter();
        }
        let authorization = resource.authorization();
        let opens = match page {
            ResourcePageName::Index => authorization.can_view_any(Some(&user)).await?,
            ResourcePageName::Create => authorization.can_create(&user).await?,
            ResourcePageName::Edit | ResourcePageName::View => true,
        };
        if !opens {
            return Err(Failure::Refused(format!(
                "The resource's policy doesn't let the user `{key}` open its `{}` page.",
                page.as_str()
            )));
        }
        let access = resource.schema().form_access(&user).await?;
        let form = PageForm::Seen(Box::new(FieldAccess::clone(&access)));
        let sent = PageAnswer::of(resource, Some(&user), Some(form), None).await?;
        let header = match page {
            ResourcePageName::Index => {
                resource
                    .schema()
                    .page_header_for(&user, RecordLessPage::Index)
                    .await?
                    .actions
            }
            ResourcePageName::Create => {
                resource
                    .schema()
                    .page_header_for(&user, RecordLessPage::Create)
                    .await?
                    .actions
            }
            ResourcePageName::Edit => resource.schema().page_headers().edit,
            ResourcePageName::View => resource.schema().page_headers().view,
        };
        let mut answer = shown(&PageSchema {
            panel: id,
            resource: slug,
            page,
            schema: sent.in_panel(self, resource).schema(resource),
            header_actions: header,
        })?;
        redact_user_defaults(&mut answer["schema"]["form"], &access.defaults());
        Ok(answer)
    }

    async fn default_tenant(&self, user: &U) -> laravel::Result<Option<Option<Identified>>> {
        let Some(members) = self.tenancy.members() else {
            return Ok(None);
        };
        members.default_tenant(user, self.tenancy.attribute()).await.map(Some)
    }
}

fn pages<U>(resource: &dyn Resource<U>) -> Vec<ResourcePageName> {
    let is_simple = resource.identity().is_simple();
    let pages = [
        (ResourcePageName::Index, resource.identity().has_pages()),
        (
            ResourcePageName::Create,
            !is_simple && resource.authorization().has_create_page(),
        ),
        (
            ResourcePageName::Edit,
            !is_simple && resource.authorization().has_edit_page(),
        ),
        (ResourcePageName::View, resource.authorization().has_view_page()),
    ];
    pages
        .into_iter()
        .filter(|(_, has)| *has)
        .map(|(page, _)| page)
        .collect()
}

// Redacted as a schema snapshot is, and without the icons' drawings, which tell an agent nothing.
fn shown(answer: &impl Serialize) -> Outcome<Value> {
    let mut answer = serde_json::to_value(answer)?;
    without_icon_nodes(&mut answer);
    redact(&mut answer, laravel::config().app.url.trim_end_matches('/'));
    Ok(answer)
}

fn without_icon_nodes(value: &mut Value) {
    match value {
        Value::Object(object) => {
            object.remove("iconNodes");
            object.values_mut().for_each(without_icon_nodes);
        }
        Value::Array(values) => values.iter_mut().for_each(without_icon_nodes),
        _ => {}
    }
}
