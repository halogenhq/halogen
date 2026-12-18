use spatie_permission::Subject;

use crate::PermissionsUser;

/// Where the request's roles live: under the guard named for its panel, and in a panel with tenants under the
/// request's tenant, which is Spatie's team.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Scope {
    pub(crate) guard: &'static str,
    pub(crate) team: Option<i64>,
}

impl Scope {
    /// The scope of the panel whose guard is `guard`, under the request's tenant.
    pub(crate) fn of(guard: &'static str) -> Self {
        Self { guard, team: tenant() }
    }

    /// The scope of the request's panel.
    ///
    /// # Errors
    ///
    /// When the panel has tenants and the request's tenant has no integer key, which Spatie's `TeamRole` keeps.
    pub(crate) async fn current<U: PermissionsUser>() -> laravel::Result<Self> {
        let panel = halogen::panel::<U>().await?;
        let scope = Self::of(panel.id());
        if panel.has_tenancy() && scope.team.is_none() {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` keeps its roles under its tenants, and Spatie's `TeamRole` keeps a tenant by an integer \
                 key, which the request's tenant hasn't",
                panel.id()
            )));
        }
        Ok(scope)
    }

    /// The team as Spatie's API takes it.
    pub(crate) fn team(&self) -> Option<String> {
        self.team.map(|team| team.to_string())
    }

    /// `user` as Spatie names them in this scope.
    pub(crate) fn subject<U: PermissionsUser>(&self, user: &U) -> Subject {
        self.subject_of(U::META.morph, user.subject_key())
    }

    /// The user of the morph alias `model_type` and the key `key` in this scope.
    pub(crate) fn subject_of(&self, model_type: &str, key: impl ToString) -> Subject {
        let subject = Subject::new(model_type, key, self.guard);
        match self.team {
            Some(team) => subject.for_team(team),
            None => subject,
        }
    }
}

/// The key of the request's tenant, which Spatie's team column holds, or none outside a tenant.
pub(crate) fn tenant() -> Option<i64> {
    halogen::tenancy::key_as::<i64>()
}
