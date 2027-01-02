use std::any::{Any, TypeId, type_name};
use std::sync::Arc;

use laravel::auth::{Ability, Access};

use super::BoxFuture;

type CheckFn<U> = dyn for<'a> Fn(Option<&'a U>) -> BoxFuture<'a, Access> + Send + Sync;

// A method that takes `&User` denies a guest without running, and one that takes `Option<&User>` runs for a guest with
// `None`, as laravel-rust's `Ability` does. A named method runs after the panel's hooks.
pub(crate) struct BoxAbility<U> {
    check: Arc<CheckFn<U>>,
    named: Option<(crate::PolicyAbility, TypeId)>,
}

impl<U: Send + Sync + 'static> BoxAbility<U> {
    pub(crate) fn new<F, M>(ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
    {
        let (function, named) = ability.into_named();
        Self {
            check: Arc::new(move |user| Box::pin(function.check(user, ()))),
            named,
        }
    }

    /// `ability`, whose `true` restricts the user, such as a second factor's requirement: its policy's alone, under no
    /// name, since a hook that denies what a role lacks would lift it.
    pub(crate) fn restriction<F, M>(ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
    {
        let (function, _) = ability.into_named();
        Self {
            check: Arc::new(move |user| Box::pin(function.check(user, ()))),
            named: None,
        }
    }

    pub(crate) fn ability(&self) -> Option<crate::PolicyAbility> {
        self.named.map(|(ability, _)| ability)
    }

    pub(crate) fn decider(&self) -> Option<crate::panel::Decider> {
        self.named
            .map(|(_, function)| crate::panel::Decider::Function(function))
    }

    pub(crate) fn check<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        self.check_viewer(Some(user))
    }

    pub(crate) fn check_viewer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, Access> {
        Box::pin(crate::panel::checked(self.ability(), user, (self.check)(user)))
    }
}

impl<U> Clone for BoxAbility<U> {
    fn clone(&self) -> Self {
        Self {
            check: Arc::clone(&self.check),
            named: self.named,
        }
    }
}

// The ability of a builder that isn't generic over the user, which the panel's user type reads back.
#[derive(Debug, Clone)]
pub(crate) struct AnyAbility {
    ability: Arc<dyn Any + Send + Sync>,
    user_type: &'static str,
}

impl AnyAbility {
    pub(crate) fn new<U, F, M>(ability: F) -> Self
    where
        U: Send + Sync + 'static,
        F: crate::IntoAbility<U, (), M>,
    {
        Self {
            ability: Arc::new(BoxAbility::<U>::new(ability)),
            user_type: type_name::<U>(),
        }
    }

    pub(crate) fn of<U: 'static>(&self) -> Option<&BoxAbility<U>> {
        self.ability.downcast_ref()
    }

    /// What the ability says of `user`, or of a guest. `setter` is what took it, such as "the `visible_for` of the
    /// `cost` column".
    pub(crate) async fn access<U: Send + Sync + 'static>(
        &self,
        user: Option<&U>,
        setter: impl FnOnce() -> String,
    ) -> laravel::Result<Access> {
        let ability = self.of::<U>().unwrap_or_else(|| {
            panic!(
                "{} checks another user than the panel's `{}`",
                setter(),
                type_name::<U>()
            )
        });
        ability.check_viewer(user).await
    }

    pub(crate) async fn allows<U: Send + Sync + 'static>(
        &self,
        user: Option<&U>,
        setter: impl FnOnce() -> String,
    ) -> laravel::Result<bool> {
        Ok(self.access(user, setter).await?.allowed())
    }

    pub(crate) fn user_problem<U: 'static>(&self, setter: &str) -> Option<String> {
        self.of::<U>().is_none().then(|| {
            format!(
                "{setter} takes a `{}`, but the panel's user is a `{}`: take the panel's user",
                self.user_type,
                type_name::<U>()
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_policy_method_runs_for_a_guest_only_when_it_takes_one() {
        struct Reader;
        fn members(_reader: &Reader) -> bool {
            true
        }
        fn anyone(reader: Option<&Reader>) -> bool {
            reader.is_none()
        }
        let check = |ability: BoxAbility<Reader>, user: Option<&Reader>| {
            crate::ready::ready(ability.check_viewer(user)).unwrap().allowed()
        };
        assert!(!check(BoxAbility::new(members), None), "`&Reader` denies a guest");
        assert!(check(BoxAbility::new(members), Some(&Reader)));
        assert!(
            check(BoxAbility::new(anyone), None),
            "`Option<&Reader>` runs with `None`"
        );
        assert!(!check(BoxAbility::new(anyone), Some(&Reader)));
    }
}
