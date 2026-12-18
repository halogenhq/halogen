use std::collections::BTreeSet;
use std::marker::PhantomData;

use halogen::form::{Change, Check, Offer, Read, RelatedOption, RelatedOptions, RelatedValue, Save};
use halogen::i18n::Catalog;
use halogen::{AbilitySubject, PolicyAbility};
use laravel::validation::InvalidInput;
use spatie_permission::{GrantModel, Identifier};

use crate::grants;
use crate::roles::registrar;
use crate::{PanelRole, PermissionsText, PermissionsUser};

/// The abilities that a role grants, by their names, which the roles form lists as the panel checks them: under each
/// part of the panel that they guard, and apart those that the panel no longer checks. An editor grants only what they
/// hold, and a save keeps what they don't hold.
pub(crate) struct Abilities<U, R>(PhantomData<fn() -> (U, R)>);

impl<U, R> Default for Abilities<U, R> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<U: PermissionsUser, R: PanelRole> RelatedValue<R> for Abilities<U, R> {
    type Value = Vec<String>;

    const OPTIONS: bool = true;

    async fn load(&self, roles: &[&R], _read: &Read) -> laravel::Result<Vec<Vec<String>>> {
        let mut values = Vec::with_capacity(roles.len());
        for role in roles {
            values.push(granted(*role).await?.into_iter().collect());
        }
        Ok(values)
    }

    async fn options(&self, role: Option<&R>, offer: &Offer<'_>) -> laravel::Result<RelatedOptions> {
        let grants = match offer.user::<U>() {
            Some(user) => grants::of::<U, R>(user).await?,
            None => Default::default(),
        };
        let mut options = RelatedOptions::new();
        let mut listed = BTreeSet::new();
        let mut group: Option<(AbilitySubject, String, Vec<RelatedOption>)> = None;
        for ability in halogen::panel::<U>().await?.abilities() {
            let name = ability.ability().name();
            if !listed.insert(name.clone()) {
                continue;
            }
            let option = RelatedOption::new(name.clone(), label(ability.ability())).description(name.clone());
            let option = if grants.holds(&name) { option } else { option.disabled() };
            match &mut group {
                Some((subject, _, items)) if subject == ability.subject() => items.push(option),
                _ => {
                    if let Some((_, label, items)) = group.take() {
                        options = options.group(label, items);
                    }
                    group = Some((ability.subject().clone(), ability.label().to_owned(), vec![option]));
                }
            }
        }
        if let Some((_, label, items)) = group {
            options = options.group(label, items);
        }
        let stale: Vec<RelatedOption> = match role {
            Some(role) => granted(role)
                .await?
                .into_iter()
                .filter(|name| !listed.contains(name))
                .map(|name| RelatedOption::new(name.clone(), name))
                .collect(),
            None => Vec::new(),
        };
        if !stale.is_empty() {
            options = options.group(PermissionsText::NoLongerChecked.message(), stale);
        }
        Ok(options)
    }

    async fn check(&self, role: Option<&R>, value: &Vec<String>, check: &Check<'_>) -> laravel::Result<()> {
        let user = check
            .user::<U>()
            .ok_or_else(|| laravel::Error::msg("the roles form saves for the panel's users"))?;
        let grants = grants::of::<U, R>(user).await?;
        let stored = match role {
            Some(role) => granted(role).await?,
            None => BTreeSet::new(),
        };
        let mut errors = InvalidInput::new();
        for name in value {
            if !stored.contains(name) && !grants.holds(name) {
                errors.add(
                    check.field(),
                    PermissionsText::LacksAbility.message_with(&[("ability", name)]),
                );
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    async fn save(&self, role: &R, value: Vec<String>, save: &Save<'_>) -> laravel::Result<Option<Change>> {
        let user = save
            .user::<U>()
            .ok_or_else(|| laravel::Error::msg("the roles form saves for the panel's users"))?;
        let grants = grants::of::<U, R>(user).await?;
        let listed: BTreeSet<String> = halogen::panel::<U>()
            .await?
            .abilities()
            .iter()
            .map(|ability| ability.ability().name())
            .collect();
        let stored = granted(role).await?;
        let wanted: BTreeSet<String> = value.into_iter().collect();
        // An editor removes what they hold, and a name that the panel no longer checks, which grants nothing.
        let removable = |name: &String| grants.holds(name) || !listed.contains(name);
        let granting: BTreeSet<String> = stored
            .iter()
            .filter(|name| wanted.contains(*name) || !removable(name))
            .chain(wanted.difference(&stored))
            .cloned()
            .collect();
        if granting == stored {
            return Ok(None);
        }
        let registrar = registrar::<R>().await?;
        for name in granting.difference(&stored) {
            registrar.find_or_create_permission(name, role.grant_guard()).await?;
        }
        registrar
            .role(role)
            .await?
            .sync_permissions(granting.iter().map(|name| Identifier::Name(name.clone())))
            .await?;
        Ok(Some(Change::new(stored, granting)?))
    }
}

/// The names of the abilities that `role` grants.
async fn granted<R: PanelRole>(role: &R) -> laravel::Result<BTreeSet<String>> {
    let abilities = registrar::<R>().await?.role(role).await?.permissions().await?;
    Ok(abilities
        .iter()
        .map(|ability| ability.grant_name().to_owned())
        .collect())
}

impl PermissionsText {
    /// The words of a method that most policies and pages declare, such as `update`.
    pub(crate) fn of_method(method: &str) -> Option<Self> {
        Some(match method {
            "view_any" => Self::ViewAny,
            "view" => Self::View,
            "create" => Self::Create,
            "update" => Self::Update,
            "delete" => Self::Delete,
            "restore" => Self::Restore,
            "force_delete" => Self::ForceDelete,
            "export" => Self::Export,
            "import" => Self::Import,
            "reorder" => Self::Reorder,
            "share_views" => Self::ShareViews,
            "authorize_submit" => Self::AuthorizeSubmit,
            _ => return None,
        })
    }
}

/// The words of `ability` in the request's locale: the catalog's for a method that most policies declare, such as
/// "Edit" for `update`, an action's or a page's own name for its `authorize`, as "Publish post", or else the method's
/// own, as "View cost" for `view_cost`.
fn label(ability: PolicyAbility) -> String {
    match PermissionsText::of_method(ability.method()) {
        Some(text) => text.message(),
        None if ability.method() == "authorize" => words(ability.owner()),
        None => words(ability.method()),
    }
}

/// `name`, in snake or Pascal case, as words in sentence case: `PublishPost` and `publish_post` are "Publish post".
fn words(name: &str) -> String {
    let mut words = String::with_capacity(name.len() + 4);
    let mut previous: Option<char> = None;
    for character in name.chars() {
        if character == '_' {
            words.push(' ');
        } else {
            let starts_word = character.is_uppercase() && previous.is_some_and(|previous| previous.is_lowercase());
            if starts_word {
                words.push(' ');
            }
            if words.is_empty() {
                words.extend(character.to_uppercase());
            } else {
                words.extend(character.to_lowercase());
            }
        }
        previous = Some(character);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_reads_as_words_in_sentence_case() {
        assert_eq!(words("PublishPost"), "Publish post");
        assert_eq!(words("view_cost"), "View cost");
        assert_eq!(words("ReportsPage"), "Reports page");
        assert_eq!(words("export"), "Export");
    }
}
