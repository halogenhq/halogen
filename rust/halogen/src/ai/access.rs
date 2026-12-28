use laravel::auth::Access;

use super::{Grant, ResourceScope, Scope};
use crate::panel::AnyPanel;
use crate::resource::Exposure;
use crate::{PanelUser, RecordAbility, Resource};

/// What an AI client asks to do with a resource, which the panel checks against the resource's AI
/// access, the credential's grant and the user's policies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Operation<'a> {
    /// Read the resource's description: its fields, filters, sorts and actions.
    Describe,
    /// List the resource's records.
    List,
    /// Read one record.
    Read,
    /// Search the resource's records.
    Search,
    /// Create a record.
    Create,
    /// Update a record.
    Update,
    /// Delete a record.
    Delete,
    /// Run the action whose wire name this is on a record, or on none for an action of the resource
    /// as a whole.
    Action(&'a str),
    /// Run the bulk action whose wire name this is on one of the records it runs on.
    BulkAction(&'a str),
    /// Link records to one of the resource's records, or unlink them, through the manager of the
    /// relation of this name: its attach, detach, associate and dissociate.
    Relationship(&'a str),
}

impl Operation<'_> {
    /// The scope that a credential needs for the operation.
    pub const fn scope(&self) -> Scope {
        match self {
            Self::Describe | Self::List | Self::Read | Self::Search => Scope::Read,
            Self::Create | Self::Update | Self::Relationship(_) => Scope::Write,
            Self::Delete => Scope::Delete,
            Self::Action(_) | Self::BulkAction(_) => Scope::Actions,
        }
    }
}

/// What `can` says of an operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Decision {
    /// The resource's AI access, the grant and the policy all allow it.
    Allowed,
    /// The resource's AI access doesn't open the operation to AI clients, whatever the grant.
    Closed,
    /// The credential's grant lacks this scope: a `403` with `error="insufficient_scope"` that names
    /// it, which the client steps up from with a new consent or a new token.
    InsufficientScope(ResourceScope),
    /// The tenant lacks the subscription that the resource, its parent or the related resource needs, with the words
    /// for its user.
    Unsubscribed(String),
    /// The policy method that the panel calls for the same operation denies it, with this answer.
    Denied(Access),
}

impl Decision {
    /// Whether the operation may go ahead.
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allowed)
    }
}

/// Whether `user`, through a credential that carries `grant`, may run `operation` on `resource`, or
/// on `record`, one of its model's records: the intersection that D49 sets, which no credential
/// widens. The MCP server's tools and the panel's assistant, whose grant holds the four scopes, ask
/// it and nothing else.
///
/// It checks, in order:
///
/// 1. the resource's AI access, `access`, which keeps a resource closed until its
///    [`AiAccess`](super::AiAccess) opens the operation;
/// 2. the grant, which must cover the operation's [`scope`](Operation::scope) on the resource's slug;
/// 3. the tenant's subscription, where the resource, its parent or the related resource needs one;
/// 4. the policy method that the panel calls for the same operation: `view_any` to describe, list
///    and search, `create` to create, and per record `view`, `update` or `delete`. Without a record,
///    an operation that the panel checks per record asks `view_any`, as the list that leads to those
///    records does, and the record's own check comes once the record is known. An action's record
///    asks `view`, since a client reaches a record only by reading it, and the action's own
///    `authorize` runs where the panel runs the action, in
///    [`ResourceActions::run_action`](crate::resource::ResourceActions::run_action).
///
/// # Errors
///
/// Fails when a policy method fails, or with a `500` when `record` isn't one of the resource's
/// model's records.
pub(crate) async fn can<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    grant: &Grant,
    resource: &dyn Resource<U>,
    access: &Exposure,
    operation: Operation<'_>,
    record: Option<&crate::ErasedRecord<'_>>,
) -> laravel::Result<Decision> {
    if let Some(decision) = scoped(grant, resource.identity().slug(), access, &operation) {
        return Ok(decision);
    }
    let mut reached = vec![resource];
    reached.extend(panel.parent_of(resource).map(|parent| &**parent));
    if let Operation::Relationship(relation) = operation {
        reached.extend(panel.related_by(resource, relation).map(|related| &**related));
    }
    if panel.needs_subscription(&reached)
        && let Some(message) = panel.unsubscribed().await?
    {
        return Ok(Decision::Unsubscribed(message));
    }
    let ability = match operation {
        Operation::Describe | Operation::List | Operation::Search => None,
        Operation::Create => return Ok(policy(resource.authorization().can_create(user).await?.into())),
        Operation::Read | Operation::Action(_) | Operation::BulkAction(_) => Some(RecordAbility::View),
        // A record's relation changes on its edit page, as the panel's manager changes it.
        Operation::Update | Operation::Relationship(_) => Some(RecordAbility::Update),
        Operation::Delete => Some(RecordAbility::Delete),
    };
    match ability.zip(record) {
        Some((ability, record)) => Ok(policy(resource.authorization().access(user, record, ability).await?)),
        None => Ok(policy(resource.authorization().can_view_any(Some(user)).await?.into())),
    }
}

/// Whether a credential that carries `grant` reads records of the resource `slug`, whose AI or API access is `access`. A
/// write answers what it wrote, and what stopped it, to one that doesn't without the record.
pub(crate) fn reads(grant: &Grant, slug: &str, access: &Exposure) -> bool {
    scoped(grant, slug, access, &Operation::Read).is_none()
}

fn scoped(grant: &Grant, slug: &str, access: &Exposure, operation: &Operation<'_>) -> Option<Decision> {
    if !access.allows(operation) {
        return Some(Decision::Closed);
    }
    let scope = operation.scope();
    (!grant.allows(scope, slug)).then(|| Decision::InsufficientScope(grant.needed(scope, slug)))
}

fn policy(access: Access) -> Decision {
    if access.allowed() {
        Decision::Allowed
    } else {
        Decision::Denied(access)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reads_and_updates() -> Exposure {
        Exposure {
            updates: true,
            ..Exposure::read()
        }
    }

    #[test]
    fn each_operation_needs_its_scope() {
        let scopes = [
            (Operation::Describe, Scope::Read),
            (Operation::List, Scope::Read),
            (Operation::Read, Scope::Read),
            (Operation::Search, Scope::Read),
            (Operation::Create, Scope::Write),
            (Operation::Update, Scope::Write),
            (Operation::Delete, Scope::Delete),
            (Operation::Action("publish"), Scope::Actions),
            (Operation::BulkAction("publish"), Scope::Actions),
        ];
        for (operation, scope) in scopes {
            assert_eq!(operation.scope(), scope, "{operation:?}");
        }
    }

    #[test]
    fn a_resource_that_opens_nothing_is_closed_whatever_the_grant() {
        let grant = Grant::new(Scope::ALL);
        assert_eq!(
            scoped(&grant, "posts", &Exposure::none(), &Operation::List),
            Some(Decision::Closed)
        );
    }

    #[test]
    fn the_resource_s_access_comes_before_the_grant() {
        let grant = Grant::new([Scope::Read]);
        assert_eq!(
            scoped(&grant, "posts", &reads_and_updates(), &Operation::Delete),
            Some(Decision::Closed),
            "a delete that the resource never opens isn't a scope to step up to"
        );
        assert_eq!(scoped(&grant, "posts", &reads_and_updates(), &Operation::Read), None);
    }

    #[test]
    fn a_write_with_a_read_grant_names_the_scope_it_needs() {
        let every = Grant::new([Scope::Read]);
        assert_eq!(
            scoped(&every, "posts", &reads_and_updates(), &Operation::Update),
            Some(Decision::InsufficientScope(ResourceScope::every(Scope::Write)))
        );
        let posts = Grant::new([Scope::Read]).only(["posts"]);
        assert_eq!(
            scoped(&posts, "comments", &reads_and_updates(), &Operation::Read),
            Some(Decision::InsufficientScope(ResourceScope::on(Scope::Read, "comments"))),
            "a token narrowed to posts can't read comments"
        );
        assert_eq!(
            scoped(&posts, "posts", &reads_and_updates(), &Operation::Describe),
            None
        );
    }
}
