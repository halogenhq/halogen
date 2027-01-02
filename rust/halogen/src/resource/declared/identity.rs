use std::any::TypeId;
use std::borrow::Cow;
use std::sync::Arc;

use serde_json::Value;

use super::DeclaredResource;
#[cfg(feature = "dev-mcp")]
use super::ResourceDevelopment;
use super::{ResourceIdentity, ResourceNavigation, ResourceTenancy};
use crate::cluster::ClusterInfo;
use crate::form::TranslationDriver;
use crate::i18n::Label;
use crate::navigation::{Badge, NavigationParent};
use crate::page::SubNavigationPage;
use crate::resource::{BoxFuture, ErasedRecord, LensSpec, lens_path};
use crate::schema::{self, Icon};
use crate::table::option_text;
use crate::tenancy::TenantOwnership;
use crate::{PanelUser, Resource, ResourcePage};

impl<U: PanelUser> ResourceIdentity<U> for DeclaredResource<'_, U> {
    fn slug(&self) -> &str {
        DeclaredResource::slug(self)
    }

    fn list_path(&self) -> Cow<'_, str> {
        match self.shown_lens() {
            Some(lens) => Cow::Owned(lens_path(self.slug(), lens.name())),
            None => Cow::Borrowed(self.slug()),
        }
    }

    fn model_label(&self) -> String {
        self.parts.labels.model_label.text()
    }

    fn plural_model_label(&self) -> String {
        self.parts.labels.plural_model_label.text()
    }

    fn model(&self) -> TypeId {
        self.parts.record.record
    }

    fn morph_name(&self) -> Option<&'static str> {
        self.parts.record.morph
    }

    fn record_route_key_name(&self) -> &'static str {
        self.parts.record.route_key
    }

    fn record_key_name(&self) -> &'static str {
        self.parts.record.key
    }

    fn record_title_attribute(&self) -> Option<&'static str> {
        self.parts.facts.title_attribute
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
        let facts = &self.parts.record;
        if let Some(attribute) = self.parts.facts.title_attribute
            && let Some(title) = self.translated(record, attribute)?
        {
            return Ok(title);
        }
        let title = facts.attribute(record, self.parts.facts.title_attribute.unwrap_or(facts.route_key))?;
        Ok(option_text(&title).unwrap_or_default())
    }

    fn translated(&self, record: &ErasedRecord<'_>, column: &str) -> laravel::Result<Option<String>> {
        DeclaredResource::translated(self, record, column)
    }

    fn translation_driver(&self) -> Option<Arc<dyn TranslationDriver>> {
        DeclaredResource::translation_driver(self)
    }

    fn translate_with(&self, driver: &Arc<dyn TranslationDriver>) {
        let _ = self.translations.set(Arc::clone(driver));
    }

    fn reach_through(&self, parents: &Arc<dyn Resource<U>>) {
        if let Some(typed) = self.typed.under_any(parents) {
            let _ = self.under_any.set(typed);
        }
    }

    fn has_own_title(&self) -> bool {
        self.typed.has_own_title()
    }

    fn narrows_query(&self) -> bool {
        self.typed.narrows_query()
    }

    fn record_key(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        if self.related_resource().is_some() {
            return Err(laravel::Error::msg(format!(
                "the resource gives no key of the records of `{}`",
                record.resource()
            )));
        }
        self.parts.record.key_of(record)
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

    fn has_pages(&self) -> bool {
        self.parts.facts.has_pages
    }

    fn default_registration_slug(&self) -> Option<String> {
        self.parts.facts.default_registration_slug.clone()
    }
}

impl<U: PanelUser> ResourceNavigation<U> for DeclaredResource<'_, U> {
    fn declared_slug(&self) -> &str {
        &self.parts.labels.slug
    }

    fn lens(&self) -> Option<&LensSpec> {
        self.shown_lens()
    }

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

    fn has_navigation_badge(&self) -> bool {
        self.parts.facts.navigation.badge
    }

    fn navigation_parent_item(&self) -> Option<NavigationParent> {
        self.parts.facts.navigation.parent_item
    }

    fn navigation_active_icon(&self) -> Option<Icon> {
        self.parts.facts.navigation.active_icon
    }

    fn has_record_navigation(&self) -> bool {
        self.related_resource().is_none() && self.parts.model.is_some() && !self.parts.facts.without_record_navigation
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

    fn tenant_condition(&self) -> Option<laravel::db::Condition> {
        self.parts.facts.tenant_condition.map(|condition| condition())
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        self.parts.facts.requires_tenant_subscription
    }
}

#[cfg(feature = "dev-mcp")]
impl<U: PanelUser> ResourceDevelopment<U> for DeclaredResource<'_, U> {
    fn model_name(&self) -> &'static str {
        self.parts.record.name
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
        let actions = crate::records::ExposedActions {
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
