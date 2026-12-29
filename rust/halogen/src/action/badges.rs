use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use laravel::inertia::{self, Prop};

use super::record_less::RecordLessAction;
use crate::navigation::shown_badge;
use crate::resource::BoxFuture;
use crate::{Badge, schema};

pub(super) type ReadBadge = dyn Fn() -> BoxFuture<'static, Option<Badge>> + Send + Sync;

/// The badges that the actions of a page read for its user, by the action's name, which the page loads
/// after it shows as its `actionBadges` (see
/// [`ActionDefinition::count_badge_with`](super::ActionDefinition::count_badge_with)).
#[derive(Clone, Default)]
pub struct ActionBadges(BTreeMap<String, Arc<ReadBadge>>);

impl fmt::Debug for ActionBadges {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ActionBadges").field(&self.0.keys()).finish()
    }
}

impl ActionBadges {
    // Those of the actions that the page shows, which have a state.
    pub(super) fn of<'a, U: Clone + Send + Sync + 'static>(
        actions: impl Iterator<Item = &'a RecordLessAction<U>>,
        user: &U,
        states: &BTreeMap<String, schema::RecordActionState>,
    ) -> Self {
        Self(
            actions
                .filter(|action| states.contains_key(action.name()))
                .filter_map(|action| Some((action.name().to_owned(), action.badge_of(user)?)))
                .collect(),
        )
    }

    /// Adds the badges of `others`, as those of the toolbar's actions to those of the list's header.
    pub fn extend(&mut self, others: Self) {
        self.0.extend(others.0);
    }

    // None when no action that the page shows reads a badge.
    pub(crate) fn prop(&self) -> Option<(&'static str, Prop)> {
        if self.0.is_empty() {
            return None;
        }
        let badges = self.clone();
        Some((
            "actionBadges",
            inertia::defer(async move || Ok::<_, laravel::Error>(badges.read().await)),
        ))
    }

    pub(super) async fn read(&self) -> BTreeMap<String, schema::NavigationBadge> {
        let mut shown = BTreeMap::new();
        for (name, read) in &self.0 {
            if let Some(badge) = shown_badge(read()).await {
                shown.insert(name.clone(), badge);
            }
        }
        shown
    }
}
