use std::any::TypeId;

use serde_json::Value;

use super::DeclaredResource;
#[cfg(feature = "dev-mcp")]
use super::ResourceDevelopment;
use super::{ResourceIdentity, ResourceNavigation, ResourceTenancy};
use crate::cluster::ClusterInfo;
use crate::console::doctor::Inspection;
use crate::i18n::Label;
use crate::model_database::transaction_on;
use crate::navigation::{Badge, NavigationParent};
use crate::page::SubNavigationPage;
use crate::resource::{BoxFuture, ErasedRecord, Labels, LensSpec};
use crate::schema::{self, Icon};
use crate::table::option_text;
use crate::tenancy::TenantOwnership;
use crate::{PanelUser, ResourcePage};

impl<U: PanelUser> ResourceIdentity<U> for DeclaredResource<'_, U> {
    fn slug(&self) -> &str {
        DeclaredResource::slug(self)
    }

    fn lens(&self) -> Option<&LensSpec> {
        self.shown_lens()
    }

    fn labels(&self) -> &Labels {
        &self.parts.labels
    }

    fn model(&self) -> TypeId {
        self.parts.model.model
    }

    fn record_route_key_name(&self) -> &'static str {
        self.parts.model.route_key
    }

    fn record_title_attribute(&self) -> Option<&'static str> {
        self.parts.facts.title_attribute
    }

    fn problems(&self) -> &[String] {
        &self.parts.problems
    }

    fn doctor<'a>(&'a self) -> Option<BoxFuture<'a, Inspection>> {
        self.typed.doctor(self)
    }

    fn relationships(&self) -> Vec<(&'static str, TypeId)> {
        self.parts.facts.relationships.clone()
    }

    fn entry_relations(&self) -> Vec<(&'static str, TypeId)> {
        self.parts.facts.entry_relations.clone()
    }

    fn foreign_keys(&self) -> Vec<(&'static str, &'static str)> {
        self.parts.model.foreign_keys()
    }

    fn related_links(&self) -> Vec<(&'static str, TypeId)> {
        crate::resource::engine::relations::related_links(self.table(), self.parts.model)
    }

    fn route_key_of<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>> {
        crate::resource::engine::finders::route_key_by_key(self.engine(Some(user)), key)
    }

    fn record_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<String> {
        if self.related_resource().is_some() {
            return Err(laravel::Error::msg(format!(
                "the resource gives no title of the records of `{}`",
                record.resource()
            )));
        }
        if let Some(title) = self.typed.own_title(record)? {
            return Ok(title);
        }
        let model = self.parts.model;
        let title = model.attribute(record, self.parts.facts.title_attribute.unwrap_or(model.route_key))?;
        Ok(option_text(&title).unwrap_or_default())
    }

    fn record_key(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        if self.related_resource().is_some() {
            return Err(laravel::Error::msg(format!(
                "the resource gives no key of the records of `{}`",
                record.resource()
            )));
        }
        self.parts.model.key_of(record)
    }

    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()> {
        Box::pin(async move { transaction_on(&self.parts.model.connection()?, write).await })
    }

    fn parent_model(&self) -> Option<TypeId> {
        self.parts.facts.parent_model
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.parts.facts.cluster
    }

    fn is_simple(&self) -> bool {
        self.parts.facts.is_simple
    }

    fn default_registration_slug(&self) -> Option<String> {
        self.parts.facts.default_registration_slug.clone()
    }
}

impl<U: PanelUser> ResourceNavigation<U> for DeclaredResource<'_, U> {
    fn navigation_label(&self) -> String {
        self.parts.labels.navigation_label.text()
    }

    fn navigation_icon(&self) -> Option<Icon> {
        self.parts.facts.navigation.icon
    }

    fn navigation_group(&self) -> Option<Label> {
        self.parts.facts.navigation.group.clone()
    }

    fn navigation_sort(&self) -> Option<i32> {
        self.parts.facts.navigation.sort
    }

    fn should_register_navigation(&self) -> bool {
        self.parts.facts.navigation.should_register
    }

    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.typed.navigation_badge(user)
    }

    fn navigation_parent_item(&self) -> Option<NavigationParent> {
        self.parts.facts.navigation.parent_item
    }

    fn navigation_active_icon(&self) -> Option<Icon> {
        self.parts.facts.navigation.active_icon
    }

    fn lenses(&self) -> &[LensSpec] {
        &self.parts.lenses
    }

    fn sub_navigation(&self) -> &[SubNavigationPage<U>] {
        &self.parts.sub_navigation
    }

    fn page_heading<'a>(
        &'a self,
        user: &'a U,
        page: ResourcePage<'a, ErasedRecord<'a>>,
    ) -> BoxFuture<'a, schema::PageHeading> {
        if let (Some(lens), ResourcePage::Index) = (self.shown_lens(), page) {
            let label = lens.label();
            return Box::pin(async {
                Ok(schema::PageHeading {
                    title: Some(label.clone()),
                    breadcrumb: Some(label),
                    ..schema::PageHeading::default()
                })
            });
        }
        self.typed
            .page_heading(user, page)
            .unwrap_or_else(|| Box::pin(async { Ok(schema::PageHeading::default()) }))
    }

    fn has_record_headings(&self) -> bool {
        self.parts.facts.has_record_headings
    }
}

impl<U: PanelUser> ResourceTenancy for DeclaredResource<'_, U> {
    fn tenant_ownership(&self) -> TenantOwnership {
        self.parts.facts.tenant_ownership
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        self.parts.facts.requires_tenant_subscription
    }
}

#[cfg(feature = "dev-mcp")]
impl<U: PanelUser> ResourceDevelopment<U> for DeclaredResource<'_, U> {
    fn model_name(&self) -> &'static str {
        self.parts.model.name
    }

    fn policy(&self) -> Vec<(&'static str, String)> {
        crate::dev_mcp::policy_methods(&crate::resource::ResourceAuthorization::abilities(self))
    }

    fn declaration(&self) -> crate::dev_mcp::ResourceDeclaration {
        let records = [
            &self.parts.record_actions,
            &self.parts.index_actions,
            &self.parts.create_actions,
            &self.parts.edit_actions,
            &self.parts.view_actions,
        ];
        let actions = crate::resource::ExposedActions {
            records: &records,
            toolbar: &self.parts.toolbar_actions,
        };
        crate::dev_mcp::resource_declaration(
            &self.parts.form,
            &self.parts.table,
            self.parts.infolist.as_ref(),
            actions,
            self.parts.facts.title_attribute,
        )
    }

    fn find_user<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<U>> {
        self.typed.find_user(key)
    }
}
