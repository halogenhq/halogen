use spatie_permission::Subject;

use crate::PermissionsUser;

/// Where the request's roles live: under the guard named for its panel, and in a panel with tenants under the
/// request's tenant, which is Spatie's team.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Scope {
    pub(crate) guard: &'static str,
    pub(crate) team: Option<String>,
}

impl Scope {
    /// The scope of the panel whose guard is `guard`, under the request's tenant.
    pub(crate) fn of(guard: &'static str) -> Self {
        Self { guard, team: team() }
    }

    /// The scope of the request's panel.
    pub(crate) async fn current<U: PermissionsUser>() -> laravel::Result<Self> {
        Ok(Self::of(halogen::panel::<U>().await?.id()))
    }

    /// `user` as Spatie names them in this scope.
    pub(crate) fn subject<U: PermissionsUser>(&self, user: &U) -> Subject {
        self.subject_of(U::META.morph, user.subject_key())
    }

    /// The user of the morph alias `model_type` and the key `key` in this scope.
    pub(crate) fn subject_of(&self, model_type: &str, key: impl ToString) -> Subject {
        let subject = Subject::new(model_type, key, self.guard);
        match &self.team {
            Some(team) => subject.for_team(team),
            None => subject,
        }
    }
}

/// The request's tenant's key, which Spatie's team column holds, or none outside a tenant.
pub(crate) fn team() -> Option<String> {
    None
}
