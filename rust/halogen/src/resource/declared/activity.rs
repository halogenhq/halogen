use super::{
    DeclaredResource, RecordMethod, ResourceActivityLog, ResourceDiscussions, ResourceGlobalSearch, discussed,
};
use crate::activity_log::{ActivityReach, key_text};
use crate::discussions::{DiscussionKey, RecordDiscussion};
use crate::global_search::SearchText;
use crate::records::search::FoundRecord;
use crate::resource::engine::writes::transaction;
use crate::resource::{BoxFuture, ErasedRecord, RecordAbility, ResourceIdentity as _, ResourceSchema as _};
use crate::{PanelUser, Resource, schema};

impl<U: PanelUser> ResourceActivityLog<U> for DeclaredResource<'_, U> {
    fn activity_subject<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            if !self.policy()?.view_activity(user, record).await?.allowed() {
                return Ok(None);
            }
            Ok(Some(key_text(&self.parts.record.key_of(record)?)))
        })
    }

    fn activity_reach<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [String],
        parent: Option<&'a dyn Resource<U>>,
    ) -> BoxFuture<'a, Vec<ActivityReach>> {
        self.typed.activity_reach(self, user, keys, parent)
    }

    fn is_restorable(&self) -> bool {
        self.parts.facts.is_restorable
    }
}

impl<U: PanelUser> ResourceDiscussions<U> for DeclaredResource<'_, U> {
    fn discussion<'a>(&'a self, user: &'a U, key: DiscussionKey<'a>) -> BoxFuture<'a, Option<RecordDiscussion>> {
        Box::pin(async move {
            let Some(record) = self.typed.discussed(self.slug(), user, key).await? else {
                return Ok(None);
            };
            self.discussion_of(user, &record).await
        })
    }

    fn discussion_of<'a>(
        &'a self,
        user: &'a U,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, Option<RecordDiscussion>> {
        Box::pin(async move {
            let policy = self.policy()?;
            let mut read = policy.allows(Some(user), record, RecordAbility::View).await?;
            let pages = self.parts.facts.record_pages;
            let can_view = pages.view && read.allowed();
            if !can_view {
                if !pages.edit {
                    return Ok(None);
                }
                read = policy.allows(Some(user), record, RecordAbility::Update).await?;
            }
            if !read.allowed() {
                return Ok(None);
            }
            let can_post = policy.discuss(user, record, read).await?.allowed();
            let can_moderate = policy
                .granted(RecordMethod::ModerateDiscussion, user, record)
                .await?
                .allowed();
            let facts = &self.parts.record;
            Ok(Some(RecordDiscussion {
                key: key_text(&facts.key_of(record)?),
                route_key: facts.route_key_of(record)?,
                title: self.record_title(record)?,
                can_view,
                can_post,
                can_moderate,
            }))
        })
    }

    fn discussion_reads(&self) -> Option<Vec<String>> {
        let columns = self.ai_access().discussion_fields()?;
        Some(discussed::labels(&self.parts, columns))
    }

    fn while_held<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        write: BoxFuture<'a, (String, String)>,
    ) -> BoxFuture<'a, (String, String)> {
        Box::pin(async move {
            let engine = self.engine(Some(user));
            let source = engine.source();
            transaction(source, true, async || {
                source.find(key, true).await?.ok_or_else(|| laravel::abort(404))?;
                write.await
            })
            .await
        })
    }

    fn discussion_values<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Vec<(String, Option<String>)>> {
        Box::pin(async move {
            let record = self
                .typed
                .discussed(self.slug(), user, DiscussionKey::Primary(key))
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            let columns = self.ai_access().discussion_fields().unwrap_or_default();
            discussed::values(&self.parts, columns, &record).await
        })
    }
}

impl<U: PanelUser> ResourceGlobalSearch<U> for DeclaredResource<'_, U> {
    fn global_search_sort(&self) -> Option<i32> {
        self.typed.global_search_sort()
    }

    fn search<'a>(
        &'a self,
        user: &'a U,
        search: SearchText<'a>,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>> {
        self.typed.search(self, user, search)
    }

    fn search_nested<'a>(
        &'a self,
        user: &'a U,
        search: SearchText<'a>,
        parent: &'a dyn Resource<U>,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>> {
        self.typed.search_nested(self, user, search, parent)
    }

    fn search_records<'a>(
        &'a self,
        user: &'a U,
        search: SearchText<'a>,
        withheld: &'a [&'static str],
    ) -> BoxFuture<'a, Vec<FoundRecord>> {
        self.typed.search_records(self, user, search, withheld)
    }
}
