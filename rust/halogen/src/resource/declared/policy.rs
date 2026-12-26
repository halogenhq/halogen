//! What a resource's policy says. The macro names each method that the policy declares, and what stands for one that
//! it lacks is decided here.

use std::any::TypeId;
use std::fmt;

use laravel::auth::{Ability, Access};

use crate::errors::note_refusal;
use crate::http::user_decisions::{decided_by, decided_once};
use crate::macro_support::hooked;
use crate::resource::decisions::decided_at;
use crate::resource::{BoxFuture, ErasedRecord, RecordAbility, ResourceAbility};
use crate::{PanelUser, PolicyAbility};

/// A method of a policy that takes the user alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserMethod {
    /// `view_any`, which every policy has.
    ViewAny,
    /// `create`, which every policy has.
    Create,
    /// `export`, which every user whom `view_any` allows has by default.
    Export,
    /// `import`, which `create` stands for, or `view_any` for an import that only updates records.
    Import,
    /// `reorder`, which a resource with a reorderable table requires.
    Reorder,
    /// `share_views`, which no user has by default.
    ShareViews,
}

impl UserMethod {
    const fn name(self) -> &'static str {
        match self {
            Self::ViewAny => "view_any",
            Self::Create => "create",
            Self::Export => "export",
            Self::Import => "import",
            Self::Reorder => "reorder",
            Self::ShareViews => "share_views",
        }
    }
}

/// A method of a policy that takes the user and a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordMethod {
    /// `view`, which `update` stands for.
    View,
    /// `update`, which every policy has.
    Update,
    /// `delete`, which every policy has.
    Delete,
    /// `restore`, which a resource that soft-deletes its records requires.
    Restore,
    /// `force_delete`, which a resource that soft-deletes its records requires.
    ForceDelete,
    /// `replicate`, which further limits a copy that `view` and `create` allow.
    Replicate,
    /// `view_activity`, which what stands for `view` stands for.
    ViewActivity,
    /// `discuss`, which a user who reads the record has by default.
    Discuss,
    /// `moderate_discussion`, which no user has by default.
    ModerateDiscussion,
    /// `revoke_ai_access`, which no user has by default.
    RevokeAiAccess,
}

impl RecordMethod {
    const fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Update => "update",
            Self::Delete => "delete",
            Self::Restore => "restore",
            Self::ForceDelete => "force_delete",
            Self::Replicate => "replicate",
            Self::ViewActivity => "view_activity",
            Self::Discuss => "discuss",
            Self::ModerateDiscussion => "moderate_discussion",
            Self::RevokeAiAccess => "revoke_ai_access",
        }
    }
}

type Ask<U> = for<'a> fn(UserMethod, Option<&'a U>) -> Option<BoxFuture<'a, Access>>;

type AskOf<U> =
    for<'a> fn(RecordMethod, Option<&'a U>, &'a ErasedRecord<'a>) -> laravel::Result<Option<BoxFuture<'a, Access>>>;

/// The policy of a resource of the user `U`, through the methods that it declares.
pub struct Policy<U> {
    /// The policy's name, as [`PolicyAbility`] gives it.
    pub name: &'static str,
    /// The resource, which keys what the policy said of a record.
    pub resource: TypeId,
    /// The policy's type, which tells its abilities apart from another policy's of the same name.
    pub policy: TypeId,
    /// Whether the policy declares `view`.
    pub declares_view: bool,
    /// Whether the policy declares the optional method of this name, such as `share_views`.
    pub declares: fn(&str) -> bool,
    /// Whether the resource soft-deletes its records.
    pub has_trash: bool,
    /// Asks a method of the user, or gives `None` for one that the policy lacks.
    pub ask: Ask<U>,
    /// Asks a method of the user and a record, or gives `None` for one that the policy lacks.
    pub ask_of: AskOf<U>,
}

impl<U> Clone for Policy<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for Policy<U> {}

impl<U> fmt::Debug for Policy<U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Policy")
            .field("name", &self.name)
            .field("declares_view", &self.declares_view)
            .finish_non_exhaustive()
    }
}

fn noted(ability: PolicyAbility, check: BoxFuture<'_, Access>) -> BoxFuture<'_, Access> {
    Box::pin(async move {
        let access = check.await?;
        if !access.allowed() {
            note_refusal(ability);
        }
        Ok(access)
    })
}

impl<U: PanelUser> Policy<U> {
    /// What the policy says of `user` in `method`, which the resource requires.
    fn required<'a>(&self, method: UserMethod, user: Option<&'a U>) -> BoxFuture<'a, Access> {
        let check = (self.ask)(method, user).unwrap_or_else(|| answer(Access::from(false)));
        self.decided(method, user, check)
    }

    /// What `check` says of `user` in `method`, after the panel's hooks, once while a request only reads: one answer
    /// for each method, which a field's `visible_for` shares, but for the import, which the resource's own decides
    /// without the method.
    fn decided<'a>(
        &self,
        method: UserMethod,
        user: Option<&'a U>,
        check: BoxFuture<'a, Access>,
    ) -> BoxFuture<'a, Access> {
        let ability = self.ability(method);
        let check = hooked(Some(ability), user, noted(ability, check));
        if method == UserMethod::Import {
            return Box::pin(decided_once(self.resource, method.name(), user, check));
        }
        Box::pin(async move {
            let user = user.map(|user| serde_json::to_string(&user.auth_id())).transpose()?;
            decided_by(ability, user, check).await
        })
    }

    /// What the policy's `view_any` says of `user`, or of a guest.
    pub fn view_any<'a>(&self, user: Option<&'a U>) -> BoxFuture<'a, Access> {
        self.required(UserMethod::ViewAny, user)
    }

    /// What the policy's `create` says of `user`.
    pub fn create<'a>(&self, user: &'a U) -> BoxFuture<'a, Access> {
        self.required(UserMethod::Create, Some(user))
    }

    /// What the policy's `reorder` says of `user`.
    pub(super) fn reorder<'a>(&self, user: &'a U) -> BoxFuture<'a, Access> {
        self.required(UserMethod::Reorder, Some(user))
    }

    /// What the policy says of `ability` for `user`, of an import that only updates records when `is_update_only`.
    pub async fn resource_access(
        &self,
        user: &U,
        ability: ResourceAbility,
        is_update_only: bool,
    ) -> laravel::Result<Access> {
        match ability {
            ResourceAbility::ViewAny => self.view_any(Some(user)).await,
            ResourceAbility::Create => self.create(user).await,
            ResourceAbility::Export => {
                let listed = self.view_any(Some(user)).await?;
                if !listed.allowed() {
                    return Ok(listed);
                }
                let check = (self.ask)(UserMethod::Export, Some(user)).unwrap_or_else(|| answer(Access::allow()));
                self.decided(UserMethod::Export, Some(user), check).await
            }
            ResourceAbility::Import => {
                let check = (self.ask)(UserMethod::Import, Some(user)).unwrap_or_else(|| {
                    if is_update_only {
                        self.view_any(Some(user))
                    } else {
                        self.create(user)
                    }
                });
                self.decided(UserMethod::Import, Some(user), check).await
            }
        }
    }

    /// Whether `user` may share a view of the list, as a user who lists the records may by `share_views`.
    pub(super) async fn can_share_views(&self, user: &U) -> laravel::Result<bool> {
        if !self.view_any(Some(user)).await?.allowed() {
            return Ok(false);
        }
        match (self.ask)(UserMethod::ShareViews, Some(user)) {
            Some(check) => Ok(self.decided(UserMethod::ShareViews, Some(user), check).await?.allowed()),
            None => Ok(false),
        }
    }

    /// What the policy says of `ability` on `record` for `user`, or a guest, which it says once while the record is
    /// being read.
    pub async fn allows(
        &self,
        user: Option<&U>,
        record: &ErasedRecord<'_>,
        ability: RecordAbility,
    ) -> laravel::Result<Access> {
        let ability = match ability {
            RecordAbility::View if !self.declares_view => RecordAbility::Update,
            ability => ability,
        };
        let ask = async {
            let method = match ability {
                RecordAbility::View => RecordMethod::View,
                RecordAbility::Update => RecordMethod::Update,
                RecordAbility::Delete => RecordMethod::Delete,
                RecordAbility::Restore | RecordAbility::ForceDelete if !self.has_trash => {
                    return Ok(Access::deny_as_not_found());
                }
                RecordAbility::Restore => RecordMethod::Restore,
                RecordAbility::ForceDelete => RecordMethod::ForceDelete,
            };
            let check = (self.ask_of)(method, user, record)?.unwrap_or_else(|| answer(Access::from(false)));
            let ability = self.ability_of(method);
            hooked(Some(ability), user, noted(ability, check)).await
        };
        decided_at(self.resource, user, record, ability, ask).await
    }

    /// What the policy says of a copy of `record` by `user`, who reads the record and creates another, unless its
    /// `replicate` refuses.
    pub async fn replicate(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<Access> {
        let viewed = self.allows(Some(user), record, RecordAbility::View).await?;
        if !viewed.allowed() {
            return Ok(viewed);
        }
        let created = self.create(user).await?;
        if !created.allowed() {
            return Ok(created);
        }
        match self.declared_of(RecordMethod::Replicate, user, record)? {
            Some(check) => check.await,
            None => Ok(created),
        }
    }

    /// What the policy's `view_activity` says of `record` for `user`, after the panel's hooks, or what stands for it.
    pub(super) async fn view_activity(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<Access> {
        match self.declared_of(RecordMethod::ViewActivity, user, record)? {
            Some(check) => check.await,
            None => self.allows(Some(user), record, RecordAbility::View).await,
        }
    }

    /// Whether `user` reads the entries of `record` on the Activity page, for which `view` and a declared
    /// `view_activity` both allow it.
    pub(super) async fn reads_activity(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        if !self.allows(Some(user), record, RecordAbility::View).await?.allowed() {
            return Ok(false);
        }
        match self.declared_of(RecordMethod::ViewActivity, user, record)? {
            Some(check) => Ok(check.await?.allowed()),
            None => Ok(true),
        }
    }

    /// What the policy's `discuss` says of `record` for `user`, who `reads` it, after the panel's hooks.
    pub(super) async fn discuss(&self, user: &U, record: &ErasedRecord<'_>, reads: Access) -> laravel::Result<Access> {
        match self.declared_of(RecordMethod::Discuss, user, record)? {
            Some(check) => check.await,
            None => Ok(reads),
        }
    }

    /// What the policy's `method` says of `record` for `user`, who has it by that method alone, after the panel's
    /// hooks.
    pub(super) async fn granted(
        &self,
        method: RecordMethod,
        user: &U,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Access> {
        match self.declared_of(method, user, record)? {
            Some(check) => check.await,
            None => Ok(Access::from(false)),
        }
    }

    // The optional `method` on `record`, after the panel's hooks, or `None` when the policy lacks it, which lists no
    // ability that a hook could answer.
    fn declared_of<'a>(
        &self,
        method: RecordMethod,
        user: &'a U,
        record: &'a ErasedRecord<'a>,
    ) -> laravel::Result<Option<BoxFuture<'a, Access>>> {
        let ability = self.ability_of(method);
        Ok((self.ask_of)(method, Some(user), record)?.map(|check| hooked(Some(ability), Some(user), check)))
    }
}

impl<U> Policy<U> {
    pub(super) const fn ability(&self, method: UserMethod) -> PolicyAbility {
        PolicyAbility::new(self.name, method.name())
    }

    pub(super) const fn ability_of(&self, method: RecordMethod) -> PolicyAbility {
        PolicyAbility::of_record(self.name, method.name())
    }

    /// The abilities that the resource's pages ask of a record, and of the user alone before them.
    pub(super) fn abilities(&self) -> Vec<PolicyAbility> {
        let mut abilities = vec![self.ability(UserMethod::ViewAny), self.ability(UserMethod::Create)];
        if self.declares_view {
            abilities.push(self.ability_of(RecordMethod::View));
        }
        abilities.extend([RecordMethod::Update, RecordMethod::Delete].map(|method| self.ability_of(method)));
        if self.has_trash {
            abilities.extend([RecordMethod::Restore, RecordMethod::ForceDelete].map(|method| self.ability_of(method)));
        }
        abilities
    }

    /// The optional methods that the policy declares, which the hooks answer once the resource asks them.
    pub(super) fn declared(&self) -> Vec<PolicyAbility> {
        let users = [UserMethod::Export, UserMethod::Import, UserMethod::ShareViews].map(|method| self.ability(method));
        let records = [
            RecordMethod::Replicate,
            RecordMethod::ViewActivity,
            RecordMethod::Discuss,
            RecordMethod::ModerateDiscussion,
            RecordMethod::RevokeAiAccess,
        ]
        .map(|method| self.ability_of(method));
        users
            .into_iter()
            .chain(records)
            .filter(|ability| (self.declares)(ability.method()))
            .collect()
    }
}

fn answer<'a>(access: Access) -> BoxFuture<'a, Access> {
    Box::pin(async { Ok(access) })
}

/// An optional method that a policy lacks.
#[derive(Debug, Clone, Copy)]
pub struct Missing;

/// The optional methods of a policy, each [`Missing`]. An inherent method resolves before a trait's constant of the
/// same name, so `PostPolicy::view` is the policy's own method where it declares one.
#[allow(non_upper_case_globals, missing_docs)]
pub trait OptionalMethods {
    const view: Missing = Missing;
    const export: Missing = Missing;
    const import: Missing = Missing;
    const share_views: Missing = Missing;
    const replicate: Missing = Missing;
    const view_activity: Missing = Missing;
    const discuss: Missing = Missing;
    const moderate_discussion: Missing = Missing;
    const revoke_ai_access: Missing = Missing;
}

impl<P: ?Sized> OptionalMethods for P {}

/// An optional method of a policy, declared or [`Missing`]. `M` tells the two apart.
#[diagnostic::on_unimplemented(
    message = "a method of the resource's policy takes other arguments than Halogen gives it",
    note = "`export`, `import` and `share_views` take the user, and `view`, `replicate`, `view_activity`, \
            `discuss`, `moderate_discussion` and `revoke_ai_access` the user and the record"
)]
pub trait OptionalMethod<'a, U, A, M> {
    /// Whether the policy declares the method.
    fn is_declared(&self) -> bool;

    /// What the method says of `user` with `arguments`, when the policy declares it.
    fn ask(self, user: Option<&'a U>, arguments: A) -> Option<BoxFuture<'a, Access>>;
}

impl<'a, U, A, M, F> OptionalMethod<'a, U, A, (M,)> for F
where
    U: Sync + 'a,
    A: Send + 'a,
    M: 'a,
    F: Ability<U, A, M> + 'a,
{
    fn is_declared(&self) -> bool {
        true
    }

    fn ask(self, user: Option<&'a U>, arguments: A) -> Option<BoxFuture<'a, Access>> {
        Some(Box::pin(self.check(user, arguments)))
    }
}

impl<'a, U, A> OptionalMethod<'a, U, A, Missing> for Missing {
    fn is_declared(&self) -> bool {
        false
    }

    fn ask(self, _: Option<&'a U>, _: A) -> Option<BoxFuture<'a, Access>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FixtureUser;

    #[derive(Default)]
    struct Post {
        is_locked: bool,
        is_cancelled: bool,
    }

    struct OpenPolicy;

    impl OpenPolicy {
        fn view(_: &FixtureUser, post: &Post) -> bool {
            !post.is_locked
        }

        fn replicate(_: &FixtureUser, post: &Post) -> bool {
            !post.is_cancelled
        }
    }

    struct PlainPolicy;

    fn ann() -> FixtureUser {
        FixtureUser::new(1, "Ann")
    }

    fn ask<'a>(method: UserMethod, user: Option<&'a FixtureUser>) -> Option<BoxFuture<'a, Access>> {
        match method {
            UserMethod::ViewAny => Some(answer(Access::from(user == Some(&ann())))),
            UserMethod::Create => Some(answer(Access::from(false))),
            UserMethod::Export => PlainPolicy::export.ask(user, ()),
            UserMethod::Import => PlainPolicy::import.ask(user, ()),
            UserMethod::Reorder => None,
            UserMethod::ShareViews => PlainPolicy::share_views.ask(user, ()),
        }
    }

    fn ask_of<'a>(
        method: RecordMethod,
        user: Option<&'a FixtureUser>,
        record: &'a ErasedRecord<'a>,
    ) -> laravel::Result<Option<BoxFuture<'a, Access>>> {
        let post = record.downcast_ref::<Post>()?;
        Ok(match method {
            RecordMethod::View => OptionalMethod::<_, &Post, _>::ask(OpenPolicy::view, user, post),
            RecordMethod::Update => Some(answer(Access::from(false))),
            RecordMethod::Replicate => OptionalMethod::<_, &Post, _>::ask(OpenPolicy::replicate, user, post),
            _ => None,
        })
    }

    fn policy(declares_view: bool) -> Policy<FixtureUser> {
        Policy {
            name: "OpenPolicy",
            resource: TypeId::of::<Post>(),
            policy: TypeId::of::<OpenPolicy>(),
            declares_view,
            declares: |method| method == "view",
            has_trash: false,
            ask,
            ask_of,
        }
    }

    #[test]
    fn a_policy_declares_its_own_method_and_lacks_the_others() {
        assert!(OptionalMethod::<FixtureUser, &Post, _>::is_declared(&OpenPolicy::view));
        assert!(!OptionalMethod::<FixtureUser, &Post, _>::is_declared(
            &PlainPolicy::view
        ));
        assert!(!OptionalMethod::<FixtureUser, (), _>::is_declared(&OpenPolicy::export));
    }

    #[tokio::test]
    async fn the_policys_view_comes_before_the_update_that_stands_for_it() {
        let post = Post::default();
        let record = ErasedRecord::new("posts", &post);
        let view = async |declares| {
            let access = policy(declares)
                .allows(Some(&ann()), &record, RecordAbility::View)
                .await;
            access.unwrap().allowed()
        };
        assert!(view(true).await);
        assert!(!view(false).await);
    }

    #[tokio::test]
    async fn a_copy_needs_the_view_and_the_create_whatever_replicate_says() {
        let creates_as_ann = Policy {
            ask: |method, user| match method {
                UserMethod::Create => Some(answer(Access::from(user == Some(&ann())))),
                _ => None,
            },
            ..policy(true)
        };
        let undeclared = Policy {
            ask_of: |method, user, record| match method {
                RecordMethod::Replicate => Ok(None),
                method => ask_of(method, user, record),
            },
            ..creates_as_ann
        };
        let copies = async |policy: Policy<FixtureUser>, user: FixtureUser, post: Post| {
            let access = policy.replicate(&user, &ErasedRecord::new("posts", &post)).await;
            access.unwrap().allowed()
        };
        let locked = || Post {
            is_locked: true,
            ..Post::default()
        };
        let cancelled = || Post {
            is_cancelled: true,
            ..Post::default()
        };

        assert!(copies(creates_as_ann, ann(), Post::default()).await);
        assert!(!copies(creates_as_ann, ann(), cancelled()).await);
        assert!(!copies(creates_as_ann, ann(), locked()).await);
        assert!(!copies(creates_as_ann, FixtureUser::new(2, "Bao"), Post::default()).await);

        assert!(copies(undeclared, ann(), cancelled()).await);
        assert!(!copies(undeclared, ann(), locked()).await);
    }

    #[tokio::test]
    async fn a_user_who_lists_the_records_exports_them_and_shares_no_view() {
        let policy = policy(true);
        let exports = async |user: FixtureUser| {
            let access = policy.resource_access(&user, ResourceAbility::Export, false).await;
            access.unwrap().allowed()
        };
        assert!(exports(ann()).await);
        assert!(!exports(FixtureUser::new(2, "Bao")).await);
        assert!(!policy.can_share_views(&ann()).await.unwrap());
    }

    #[tokio::test]
    async fn an_import_that_only_updates_records_asks_for_the_list_in_place_of_a_create() {
        let policy = policy(true);
        let imports = async |is_update_only| {
            let access = policy
                .resource_access(&ann(), ResourceAbility::Import, is_update_only)
                .await;
            access.unwrap().allowed()
        };
        assert!(imports(true).await);
        assert!(!imports(false).await);
    }
}
