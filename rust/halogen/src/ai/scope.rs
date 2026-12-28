use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Tenant;
use crate::tenancy::tenant_id;

/// What an AI client may do with a resource's records, which a credential's [`Grant`] carries. On
/// the wire, as an OAuth scope or a token's stored scopes, each is its lowercase name: `read`,
/// `write`, `delete` and `actions`.
///
/// There is no wildcard: a grant of everything lists the four scopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Scope {
    /// Describe a resource, and list, read and search its records.
    Read,
    /// Create and update records.
    Write,
    /// Delete records.
    Delete,
    /// Run the resource's actions.
    Actions,
}

impl Scope {
    /// The four scopes, from the least to the most privileged.
    pub const ALL: [Self; 4] = [Self::Read, Self::Write, Self::Delete, Self::Actions];

    /// The scope's wire name, such as `read`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Delete => "delete",
            Self::Actions => "actions",
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Scope {
    type Err = ParseScopeError;

    fn from_str(scope: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == scope)
            .ok_or_else(|| ParseScopeError(scope.to_owned()))
    }
}

impl Serialize for Scope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Scope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// A [`Scope`] over every resource of the panel, or narrowed to one resource by its slug: `read` or
/// `read:posts` on the wire.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub struct ResourceScope {
    /// What the scope lets a client do.
    pub scope: Scope,
    /// The slug of the one resource it covers, or `None` for every resource of the panel.
    pub resource: Option<String>,
}

impl ResourceScope {
    /// `scope` over every resource of the panel.
    pub const fn every(scope: Scope) -> Self {
        Self { scope, resource: None }
    }

    /// `scope` narrowed to the resource whose slug is `resource`, such as `posts`.
    pub fn on(scope: Scope, resource: impl Into<String>) -> Self {
        Self {
            scope,
            resource: Some(resource.into()),
        }
    }

    /// Whether the scope covers `scope` on the resource whose slug is `resource`.
    pub fn covers(&self, scope: Scope, resource: &str) -> bool {
        self.scope == scope && self.resource.as_deref().is_none_or(|own| own == resource)
    }
}

impl fmt::Display for ResourceScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.resource {
            Some(resource) => write!(f, "{}:{resource}", self.scope),
            None => write!(f, "{}", self.scope),
        }
    }
}

impl FromStr for ResourceScope {
    type Err = ParseScopeError;

    /// Reads `read` or `read:posts`. A resource's slug is one OAuth scope token (RFC 6749, section
    /// 3.3): visible ASCII, without a space, `"` or `\`.
    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let invalid = || ParseScopeError(token.to_owned());
        let (scope, resource) = match token.split_once(':') {
            Some((scope, resource)) => (scope, Some(resource)),
            None => (token, None),
        };
        let scope = scope.parse().map_err(|_| invalid())?;
        match resource {
            None => Ok(Self::every(scope)),
            Some(resource) if is_scope_token(resource) => Ok(Self::on(scope, resource)),
            Some(_) => Err(invalid()),
        }
    }
}

fn is_scope_token(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| matches!(byte, 0x21 | 0x23..=0x5B | 0x5D..=0x7E))
}

impl Serialize for ResourceScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ResourceScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// A scope that isn't one of [`Scope`]'s, or a narrowed one whose resource isn't a scope token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseScopeError(String);

impl fmt::Display for ParseScopeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` isn't a scope: expected `read`, `write`, `delete` or `actions`, alone or narrowed to a resource \
             as `read:posts`",
            self.0
        )
    }
}

impl std::error::Error for ParseScopeError {}

/// What a credential lets an AI client do: its scopes, the resources they cover, every resource of
/// the panel or a chosen set, and the tenants it works in, every one of its user's or a chosen set. A
/// personal access token stores its grant, and an OAuth access token carries it as its scopes.
///
/// ```
/// use halogen::ai::{Grant, Scope};
///
/// let grant = Grant::new([Scope::Read]).only(["posts", "comments"]);
/// assert!(grant.allows(Scope::Read, "posts"));
/// assert!(!grant.allows(Scope::Read, "users"));
/// assert!(!grant.allows(Scope::Write, "posts"));
/// assert_eq!(grant.to_string(), "read:comments read:posts");
/// assert_eq!("read:comments read:posts".parse::<Grant>().unwrap(), grant);
/// ```
///
/// It serializes as the list of its scopes' wire forms, as a token's `scopes` column holds it, or
/// with the tenants that [`only_tenants`](Self::only_tenants) chose as `{"scopes": [..], "tenants":
/// [..]}`. It displays as OAuth's `scope` parameter does, its scopes separated by spaces, without the
/// tenants. A grant asks the least privilege first: a client starts with [`Scope::Read`], and a write
/// that its grant lacks answers `403 insufficient_scope` with the one scope that
/// [`needed`](Self::needed) names, which a new consent or a new token adds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Grant {
    scopes: BTreeSet<ResourceScope>,
    // By their IDs, or none for every tenant of the user's and the panel's own URL.
    tenants: Option<BTreeSet<String>>,
}

impl Grant {
    /// `scopes` over every resource of the panel.
    pub fn new(scopes: impl IntoIterator<Item = Scope>) -> Self {
        Self {
            scopes: scopes.into_iter().map(ResourceScope::every).collect(),
            tenants: None,
        }
    }

    /// The grant's scopes narrowed to the resources whose slugs `resources` lists, such as
    /// `["posts", "comments"]`: each of its scopes on each of them. A scope already narrowed stays
    /// only when it is on one of them.
    #[must_use]
    pub fn only<S: Into<String>>(self, resources: impl IntoIterator<Item = S>) -> Self {
        let resources: BTreeSet<String> = resources.into_iter().map(Into::into).collect();
        let scopes = self
            .scopes
            .into_iter()
            .flat_map(|granted| match granted.resource {
                None => resources
                    .iter()
                    .map(|resource| ResourceScope::on(granted.scope, resource.clone()))
                    .collect::<Vec<_>>(),
                Some(resource) if resources.contains(&resource) => vec![ResourceScope::on(granted.scope, resource)],
                Some(_) => Vec::new(),
            })
            .collect();
        Self {
            scopes,
            tenants: self.tenants,
        }
    }

    /// The grant limited to `tenants`, such as `[&forge]`: its credential works under their URLs
    /// alone. Another tenant is a `404`, as if its user didn't belong to it, and the panel's own URL a
    /// `403`. A grant that is limited already keeps the tenants that both name. It names a tenant by
    /// its model and its key, so a tenant that takes another's slug gets none of its credentials.
    ///
    /// # Errors
    ///
    /// Fails when a tenant serializes without its key.
    pub fn only_tenants<'a, T: Tenant>(self, tenants: impl IntoIterator<Item = &'a T>) -> laravel::Result<Self> {
        let ids: laravel::Result<BTreeSet<String>> = tenants.into_iter().map(tenant_id).collect();
        Ok(self.within_tenants(ids?))
    }

    pub(crate) fn within_tenants(self, ids: BTreeSet<String>) -> Self {
        let tenants = match self.tenants {
            Some(limited) => limited.intersection(&ids).cloned().collect(),
            None => ids,
        };
        Self {
            scopes: self.scopes,
            tenants: Some(tenants),
        }
    }

    // A client's request names scopes alone, so it works where the user let the client work.
    pub(crate) fn where_allowed(self, allowed: &Self) -> Self {
        match &allowed.tenants {
            Some(tenants) => self.within_tenants(tenants.clone()),
            None => self,
        }
    }

    /// The IDs of the tenants that the grant is limited to, each its model's name and its key, such as
    /// `Publication:1`, or `None` for a grant that works wherever its user does.
    pub fn tenants(&self) -> Option<impl Iterator<Item = &str>> {
        self.tenants.as_ref().map(|ids| ids.iter().map(String::as_str))
    }

    /// Whether the grant lets a client `scope` the records of the resource whose slug is `resource`.
    pub fn allows(&self, scope: Scope, resource: &str) -> bool {
        self.scopes.iter().any(|granted| granted.covers(scope, resource))
    }

    /// The one scope a client lacks to `scope` the resource whose slug is `resource`, which a `403
    /// insufficient_scope` names: the bare scope when the grant covers every resource, or has
    /// nothing yet, and the scope narrowed to the resource when the grant names its resources.
    pub fn needed(&self, scope: Scope, resource: &str) -> ResourceScope {
        let is_narrowed = !self.scopes.is_empty() && self.scopes.iter().all(|granted| granted.resource.is_some());
        if is_narrowed {
            ResourceScope::on(scope, resource)
        } else {
            ResourceScope::every(scope)
        }
    }

    /// Whether every scope of `self` is one that `other` covers, in tenants that `other` reaches, as a
    /// step-up keeps to what the user may grant.
    pub fn is_within(&self, other: &Self) -> bool {
        self.reaches_no_further(other) && self.scopes.iter().all(|granted| other.covers(granted))
    }

    fn covers(&self, asked: &ResourceScope) -> bool {
        match &asked.resource {
            None => self.scopes.contains(asked),
            Some(resource) => self.allows(asked.scope, resource),
        }
    }

    pub(crate) fn reaches_no_further(&self, other: &Self) -> bool {
        match (&self.tenants, &other.tenants) {
            (_, None) => true,
            (None, Some(_)) => false,
            (Some(own), Some(others)) => own.is_subset(others),
        }
    }

    // What `self`, a user's answer, lets a client do that `earlier` didn't.
    pub(crate) fn beyond(&self, earlier: &Self) -> Self {
        let is_known = |scope: &ResourceScope| self.reaches_no_further(earlier) && earlier.covers(scope);
        Self {
            scopes: self.scopes.iter().filter(|scope| !is_known(scope)).cloned().collect(),
            tenants: self.tenants.clone(),
        }
    }

    // The consent after the answer `self` to a client that held `earlier`. An answer for further tenants drops the
    // earlier scopes, which its page didn't show, rather than take them there.
    pub(crate) fn over(&self, earlier: &Self) -> Self {
        let mut scopes = self.beyond(earlier).scopes;
        if self.reaches_no_further(earlier) {
            scopes.extend(earlier.scopes.iter().cloned());
        }
        Self {
            scopes,
            tenants: self.tenants.clone(),
        }
    }

    // A panel's own URL is under no tenant.
    pub(crate) fn works_in(&self, tenant: Option<&str>) -> bool {
        self.tenants
            .as_ref()
            .is_none_or(|ids| tenant.is_some_and(|id| ids.contains(id)))
    }

    /// The grant's scopes in [`Scope`]'s order, each over every resource before its narrowed ones.
    pub fn scopes(&self) -> impl Iterator<Item = &ResourceScope> {
        self.scopes.iter()
    }

    /// Whether the grant lets a client do nothing: it has no scope, or is limited to no tenant.
    pub fn is_empty(&self) -> bool {
        self.scopes.is_empty() || self.tenants.as_ref().is_some_and(BTreeSet::is_empty)
    }
}

impl FromIterator<ResourceScope> for Grant {
    fn from_iter<I: IntoIterator<Item = ResourceScope>>(scopes: I) -> Self {
        Self {
            scopes: scopes.into_iter().collect(),
            tenants: None,
        }
    }
}

impl fmt::Display for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, scope) in self.scopes.iter().enumerate() {
            if index > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{scope}")?;
        }
        Ok(())
    }
}

impl FromStr for Grant {
    type Err = ParseScopeError;

    /// Reads OAuth's `scope` parameter: scopes separated by spaces, each as [`ResourceScope`] reads
    /// it.
    fn from_str(scopes: &str) -> Result<Self, Self::Err> {
        scopes
            .split(' ')
            .filter(|scope| !scope.is_empty())
            .map(str::parse)
            .collect()
    }
}

// A reader that knows no tenants fails on a limited grant, so that it never takes it for a whole one.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LimitedGrant {
    scopes: BTreeSet<ResourceScope>,
    tenants: BTreeSet<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum StoredGrant {
    Whole(BTreeSet<ResourceScope>),
    Limited(LimitedGrant),
}

impl Serialize for Grant {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let scopes = self.scopes.clone();
        match self.tenants.clone() {
            None => StoredGrant::Whole(scopes),
            Some(tenants) => StoredGrant::Limited(LimitedGrant { scopes, tenants }),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Grant {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match StoredGrant::deserialize(deserializer)? {
            StoredGrant::Whole(scopes) => Self { scopes, tenants: None },
            StoredGrant::Limited(LimitedGrant { scopes, tenants }) => Self {
                scopes,
                tenants: Some(tenants),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes_read_and_write_their_wire_names() {
        for scope in Scope::ALL {
            assert_eq!(scope.to_string().parse::<Scope>(), Ok(scope));
        }
        assert_eq!(serde_json::to_value(Scope::Actions).unwrap(), "actions");
        assert!("*".parse::<Scope>().is_err(), "there is no wildcard");
        assert!("Read".parse::<Scope>().is_err());
    }

    #[test]
    fn a_scope_narrows_to_one_resource_by_its_slug() {
        assert_eq!(
            "read:posts".parse::<ResourceScope>(),
            Ok(ResourceScope::on(Scope::Read, "posts"))
        );
        assert_eq!(
            ResourceScope::on(Scope::Write, "blog-posts").to_string(),
            "write:blog-posts"
        );
        assert_eq!(
            "delete".parse::<ResourceScope>(),
            Ok(ResourceScope::every(Scope::Delete))
        );
        for invalid in ["read:", "read:a\"b", "read:a\\b", "read:é", "admin:posts", ""] {
            assert!(invalid.parse::<ResourceScope>().is_err(), "{invalid}");
        }
    }

    #[test]
    fn a_grant_of_every_resource_lists_the_bare_scopes() {
        let grant = Grant::new(Scope::ALL);
        assert_eq!(grant.to_string(), "read write delete actions");
        assert_eq!(
            serde_json::to_value(&grant).unwrap(),
            serde_json::json!(["read", "write", "delete", "actions"])
        );
        assert!(grant.allows(Scope::Delete, "anything"));
    }

    #[test]
    fn a_grant_narrows_to_its_resources() {
        let grant = Grant::new([Scope::Read, Scope::Write]).only(["posts", "comments"]);
        assert_eq!(grant.to_string(), "read:comments read:posts write:comments write:posts");
        assert!(grant.allows(Scope::Write, "comments"));
        assert!(!grant.allows(Scope::Read, "users"));
        let narrower = grant.clone().only(["posts", "users"]);
        assert_eq!(narrower.to_string(), "read:posts write:posts");
    }

    #[test]
    fn a_grant_round_trips_through_its_json_and_its_scope_parameter() {
        let grant: Grant = "read write:posts".parse().unwrap();
        assert!(grant.allows(Scope::Read, "users"));
        assert!(grant.allows(Scope::Write, "posts"));
        assert!(!grant.allows(Scope::Write, "users"));
        let json = serde_json::to_string(&grant).unwrap();
        assert_eq!(json, r#"["read","write:posts"]"#);
        assert_eq!(serde_json::from_str::<Grant>(&json).unwrap(), grant);
        assert!(serde_json::from_str::<Grant>(r#"["*"]"#).is_err());
        assert_eq!("".parse::<Grant>(), Ok(Grant::default()));
    }

    #[test]
    fn the_needed_scope_is_narrowed_only_for_a_grant_of_chosen_resources() {
        let every = Grant::new([Scope::Read]);
        assert_eq!(every.needed(Scope::Write, "posts").to_string(), "write");
        let chosen = Grant::new([Scope::Read]).only(["posts"]);
        assert_eq!(chosen.needed(Scope::Write, "posts").to_string(), "write:posts");
        assert_eq!(chosen.needed(Scope::Read, "comments").to_string(), "read:comments");
        assert_eq!(Grant::default().needed(Scope::Read, "posts").to_string(), "read");
    }

    #[test]
    fn a_grant_is_within_another_that_covers_each_of_its_scopes() {
        let user = Grant::new([Scope::Read, Scope::Write]);
        assert!(Grant::new([Scope::Read]).only(["posts"]).is_within(&user));
        assert!(Grant::new([Scope::Write]).is_within(&user));
        assert!(!Grant::new([Scope::Delete]).is_within(&user));
        let posts = Grant::new([Scope::Read]).only(["posts"]);
        assert!(!Grant::new([Scope::Read]).is_within(&posts));
        assert!(Grant::default().is_within(&posts));
    }

    fn ids(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    fn limited(scopes: &str, tenants: &[&str]) -> Grant {
        scopes.parse::<Grant>().unwrap().within_tenants(ids(tenants))
    }

    #[test]
    fn a_limited_grant_works_in_its_tenants_alone() {
        let forge = limited("read", &["Publication:1"]);
        assert!(forge.works_in(Some("Publication:1")));
        assert!(!forge.works_in(Some("Publication:2")));
        assert!(
            !forge.works_in(Some("Team:1")),
            "another model's tenant of the same key"
        );
        assert!(!forge.works_in(None), "the panel's own URL is under no tenant");
        let whole = Grant::new([Scope::Read]);
        assert!(whole.works_in(Some("Publication:1")) && whole.works_in(None));
        let both = limited("read", &["Publication:1", "Publication:2"]);
        assert_eq!(
            both.within_tenants(ids(&["Publication:2", "Publication:3"])),
            limited("read", &["Publication:2"])
        );
        assert!(forge.within_tenants(ids(&["Publication:2"])).is_empty());
    }

    #[test]
    fn a_limited_grant_is_stored_as_what_a_list_of_scopes_can_t_be_read_from() {
        let forge = limited("read write:posts", &["Publication:1"]);
        let json = serde_json::to_string(&forge).unwrap();
        assert_eq!(json, r#"{"scopes":["read","write:posts"],"tenants":["Publication:1"]}"#);
        assert_eq!(serde_json::from_str::<Grant>(&json).unwrap(), forge);
        assert!(serde_json::from_str::<Vec<String>>(&json).is_err());
        assert_eq!(forge.to_string(), "read write:posts", "OAuth's scopes name no tenant");
        for unknown in [
            r#"{"scopes":["read"]}"#,
            r#"{"scopes":["read"],"tenants":["Publication:1"],"until":"noon"}"#,
        ] {
            assert!(serde_json::from_str::<Grant>(unknown).is_err(), "{unknown}");
        }
    }

    #[test]
    fn a_grant_is_within_another_only_in_tenants_that_it_reaches() {
        let forge = limited("read", &["Publication:1"]);
        let both = limited("read", &["Publication:1", "Publication:2"]);
        let whole = Grant::new([Scope::Read]);
        assert!(forge.is_within(&both) && both.is_within(&whole));
        assert!(!both.is_within(&forge) && !whole.is_within(&both));
        assert_eq!(whole.where_allowed(&forge), forge, "a client's request names no tenant");
    }

    #[test]
    fn a_further_scope_joins_the_earlier_ones_where_the_client_worked() {
        let earlier = limited("read delete", &["Publication:1", "Publication:2"]);
        let answer = limited("read write", &["Publication:1"]);
        assert_eq!(answer.over(&earlier), limited("read write delete", &["Publication:1"]));
        assert_eq!(answer.beyond(&earlier), limited("write", &["Publication:1"]));
    }

    #[test]
    fn further_tenants_take_no_scope_that_the_answer_didn_t_show() {
        let earlier = limited("read delete", &["Publication:1"]);
        let answer: Grant = "read write".parse().unwrap();
        assert_eq!(
            answer.over(&earlier),
            answer,
            "Delete stays asked for in the tenants it never had"
        );
        assert_eq!(answer.beyond(&earlier), answer);
    }
}
