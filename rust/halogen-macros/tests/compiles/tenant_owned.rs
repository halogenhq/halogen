use crate::support::User;
use halogen::Tenant;
use halogen::form::{Form, Select, TextInput};
use halogen::macro_support::ResourceCapabilities;
use halogen::table::{Table, TextColumn};
use halogen::tenancy::{Ownership, TenantOwnership};
use laravel::auth::policy;
use laravel::model::{BelongsTo, BelongsToMany, model};

/// The tenants: publications.
#[model(route_key = "slug")]
pub struct Publication {
    pub id: i64,
    pub name: String,
    pub slug: String,

    #[belongs_to_many]
    pub venues: BelongsToMany<Venue>,
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }
}

/// Owned by a column of the publication's key.
#[model]
pub struct Issue {
    pub id: i64,
    pub publication_id: i64,
    pub number: i64,
    pub title: String,

    #[belongs_to]
    pub publication: BelongsTo<Publication>,
}

/// Owned through the issue it is in.
#[model]
pub struct Letter {
    pub id: i64,
    pub issue_id: i64,
    pub body: String,

    #[belongs_to]
    pub issue: BelongsTo<Issue>,
}

/// Shared by the publications that list it, through the `publication_venue` join table.
#[model]
pub struct Venue {
    pub id: i64,
    pub name: String,

    #[belongs_to_many]
    pub publications: BelongsToMany<Publication>,
}

/// Shared by every publication.
#[model]
pub struct Sponsor {
    pub id: i64,
    pub name: String,
}

/// A policy that lets every user do everything to the records of `$model`.
macro_rules! open_policy {
    ($policy:ident, $model:ident) => {
        pub struct $policy;

        #[policy]
        impl $policy {
            pub fn view_any(_user: &User) -> bool {
                true
            }

            pub fn create(_user: &User) -> bool {
                true
            }

            pub fn update(_user: &User, _record: &$model) -> bool {
                true
            }

            pub fn delete(_user: &User, _record: &$model) -> bool {
                true
            }
        }
    };
}

open_policy!(IssuePolicy, Issue);
open_policy!(LetterPolicy, Letter);
open_policy!(VenuePolicy, Venue);
open_policy!(SponsorPolicy, Sponsor);

#[halogen::resource(
    model = Issue,
    policy = IssuePolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Issue::publication_id,
    requires_tenant_subscription = true
)]
impl halogen::ResourceHooks for IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((TextInput::new(Issue::number).required().unique(),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::number).sortable(),))
    }
}

#[halogen::resource(
    model = Letter,
    policy = LetterPolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Letter::issue
)]
impl halogen::ResourceHooks for LetterResource {
    fn form(form: Form<Letter>) -> Form<Letter> {
        form.components((
            Select::relationship(Letter::issue_id, Issue::title).required(),
            TextInput::new(Letter::body).required(),
        ))
    }

    fn table(table: Table<Letter>) -> Table<Letter> {
        table
    }
}

#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Venue::publications
)]
impl halogen::ResourceHooks for VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required().unique(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table
    }
}

#[halogen::resource(model = Sponsor, policy = SponsorPolicy, user = User, without_tenant_scope, requires_tenant_subscription = false)]
impl halogen::ResourceHooks for SponsorResource {
    fn form(form: Form<Sponsor>) -> Form<Sponsor> {
        form.components((TextInput::new(Sponsor::name).required(),))
    }

    fn table(table: Table<Sponsor>) -> Table<Sponsor> {
        table
    }
}

#[test]
fn each_ownership_is_declared() {
    let issues = IssueResource::new();
    assert!(
        issues.schema().problems().is_empty(),
        "{:?}",
        issues.schema().problems()
    );
    assert_eq!(
        issues.tenancy().expect("the tenancy").requires_tenant_subscription(),
        Some(true)
    );
    assert!(matches!(
        issues.tenancy().expect("the tenancy").tenant_ownership(),
        TenantOwnership::Owned {
            by: Ownership::Column("publication_id"),
            ..
        }
    ));
    assert!(matches!(
        LetterResource::new().tenancy().expect("the tenancy").tenant_ownership(),
        TenantOwnership::Owned {
            by: Ownership::Parent { relation: "issue", .. },
            ..
        }
    ));
    assert!(matches!(
        VenueResource::new().tenancy().expect("the tenancy").tenant_ownership(),
        TenantOwnership::Owned {
            by: Ownership::Pivot("publications"),
            ..
        }
    ));
    let sponsors = SponsorResource::new();
    assert_eq!(
        sponsors.tenancy().expect("the tenancy").tenant_ownership(),
        TenantOwnership::Shared
    );
    assert_eq!(
        sponsors.tenancy().expect("the tenancy").requires_tenant_subscription(),
        Some(false)
    );
    let _ = IssueResource::scoped_query;
}
