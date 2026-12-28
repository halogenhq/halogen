use laravel::lang;
use laravel::str::Str;
use std::collections::{BTreeSet, HashMap};
use std::marker::PhantomData;

use halogen::form::{Change, Offer, Read, RelatedOption, RelatedOptions, RelatedValue, Save};
use halogen::{AbilitySubject, PanelAbility};
use spatie_permission::{GrantModel, Identifier};

use crate::grants;
use crate::roles::registrar;
use crate::{PanelRole, PermissionsUser};

/// The abilities that a role grants, by their names, which the roles form lists as the panel checks them: under each
/// part of the panel that they guard, and apart those that the panel no longer checks. An ability that the editor
/// doesn't hold can't be checked, which the panel refuses on the server too, and a save keeps what they don't hold.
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
        let mut group: Option<(&AbilitySubject, String, Vec<RelatedOption>)> = None;
        let checked = halogen::panel::<U>().await?.abilities();
        let policies = Policies::of(&checked);
        for listed_ability in &checked {
            let ability = listed_ability.ability();
            let name = ability.name();
            if !listed.insert(name.clone()) {
                continue;
            }
            let own = policies.owners.get(listed_ability.subject()).copied();
            let label = policies.label(ability.owner(), ability.method(), own);
            let option = RelatedOption::new(name.clone(), label).description(name.clone());
            let option = if grants.holds(&name) { option } else { option.disabled() };
            match &mut group {
                Some((subject, _, items)) if *subject == listed_ability.subject() => items.push(option),
                _ => {
                    if let Some((_, label, items)) = group.take() {
                        options = options.group(label, items);
                    }
                    group = Some((
                        listed_ability.subject(),
                        listed_ability.label().upper_first(),
                        vec![option],
                    ));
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
                .map(|name| {
                    let label = match name.split_once("::") {
                        Some((owner, method)) => policies.label(owner, method, None),
                        None => name.clone(),
                    };
                    let option = RelatedOption::new(name.clone(), label);
                    option.description(name)
                })
                .collect(),
            None => Vec::new(),
        };
        if !stale.is_empty() {
            options = options.group(lang::get!("No longer checked"), stale);
        }
        Ok(options)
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
        // Spatie's sync opens a transaction of its own, nested in the save's, whose future goes on the heap.
        Box::pin(
            registrar
                .role(role)
                .await?
                .sync_permissions(granting.iter().map(|name| Identifier::Name(name.clone()))),
        )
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

struct Policies<'a> {
    // A resource's or a page's own policy decides the first of its abilities.
    owners: HashMap<&'a AbilitySubject, &'static str>,
    labels: HashMap<&'static str, &'a str>,
}

impl<'a> Policies<'a> {
    fn of(abilities: &'a [PanelAbility]) -> Self {
        let mut owners = HashMap::new();
        let mut labels = HashMap::new();
        for listed in abilities {
            let subject = listed.subject();
            if *subject == AbilitySubject::Panel || owners.contains_key(subject) {
                continue;
            }
            let ability = listed.ability();
            owners.insert(subject, ability.owner());
            if usual(ability.method()).is_some() {
                labels.entry(ability.owner()).or_insert(listed.label());
            }
        }
        Self { owners, labels }
    }

    // "Edit" for `PostPolicy::update` under the posts and "Edit posts" elsewhere, "Publish post" for
    // `PublishPost::authorize` and "View cost" for `PostPolicy::view_cost`.
    fn label(&self, owner: &str, method: &str, own: Option<&str>) -> String {
        match usual(method) {
            Some((alone, _)) if own == Some(owner) => lang::get!(alone),
            Some((_, about)) => {
                let subject = match self.labels.get(owner) {
                    Some(label) => (*label).to_owned(),
                    None => words(owner.strip_suffix("Policy").unwrap_or(owner)).to_lowercase(),
                };
                lang::get!(about, subject = subject)
            }
            None if method == "authorize" => words(owner),
            None => words(method),
        }
    }
}

// The words of a method that most policies declare, under its own policy's heading and under another. Only a page's own
// form has the last.
fn usual(method: &str) -> Option<(&'static str, &'static str)> {
    Some(match method {
        "view_any" => ("List", "List :subject"),
        "view" => ("View", "View :subject"),
        "create" => ("Create", "Create :subject"),
        "update" => ("Edit", "Edit :subject"),
        "delete" => ("Delete", "Delete :subject"),
        "restore" => ("Restore", "Restore :subject"),
        "force_delete" => ("Delete permanently", "Delete :subject permanently"),
        "export" => ("Export", "Export :subject"),
        "import" => ("Import", "Import :subject"),
        "reorder" => ("Reorder", "Reorder :subject"),
        "share_views" => ("Share views", "Share views of :subject"),
        "authorize_submit" => ("Save", "Save"),
        _ => return None,
    })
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
