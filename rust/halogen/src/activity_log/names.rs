// An entry names its resource by a path that no other resource of its panel has: the slug, which holds the cluster's,
// and for a nested resource its slug under its parent's, as `meetups/agenda-items`.

use std::collections::{BTreeMap, BTreeSet};

use crate::page::relation_slug;
use crate::panel::AnyPanel;
use crate::resource::LENSES;
use crate::{PanelUser, Resource};

pub(crate) fn name_of<U: PanelUser>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> String {
    let slug = resource.identity().slug();
    match panel.parent_of(resource) {
        Some(parent) => format!("{}/{}", parent.identity().slug(), last_segment(slug)),
        None => slug.to_owned(),
    }
}

fn last_segment(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The name that an entry gives the resource of an event, which the event names by its path.
#[derive(Default)]
pub(crate) struct LogNames {
    // The slugs that are names as they are: a page's, and a resource's that isn't nested.
    slugs: BTreeSet<String>,
    nested: BTreeSet<String>,
    // The related resource's, by the owner's name and the relation's slug.
    managed: BTreeMap<(String, String), String>,
}

impl LogNames {
    pub(crate) fn of<U: PanelUser>(panel: &AnyPanel<U>) -> Self {
        let mut names = Self {
            slugs: panel.pages.iter().map(|page| page.slug().to_owned()).collect(),
            ..Self::default()
        };
        for resource in &panel.resources {
            let name = name_of(panel, &**resource);
            for manager in resource.schema().relation_managers() {
                let manager = manager.manager();
                if let Some(related) = panel.resource_of(manager.related_model()) {
                    let relation = relation_slug(manager.relationship());
                    let related = name_of(panel, &**related);
                    names.managed.insert((name.clone(), relation), related);
                }
            }
            match resource.identity().parent_model() {
                Some(_) => names.nested.insert(name),
                None => names.slugs.insert(name),
            };
        }
        names
    }

    /// The name of the resource at `path`, such as `posts`, `posts/lenses/drafts`, `meetups/12/agenda-items` or
    /// `staff/7/relations/posts`. A nested resource is its path's last segment, which boot keeps to one resource of the
    /// panel: a relation manager names it by its slug alone, and its pages by the parent record's path, which any
    /// resource of the parent's model may start.
    pub(crate) fn name(&self, path: &str) -> String {
        if self.slugs.contains(path) {
            return path.to_owned();
        }
        let segments: Vec<&str> = path.split('/').collect();
        match segments.as_slice() {
            [owner @ .., LENSES, _] => Some(self.name(&owner.join("/"))),
            [owner @ .., _, "relations", relation] => {
                let owner = self.name(&owner.join("/"));
                self.managed.get(&(owner, relation_slug(relation))).cloned()
            }
            [.., slug] => self.nested.iter().find(|name| last_segment(name) == *slug).cloned(),
            [] => None,
        }
        .unwrap_or_else(|| path.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_has_the_name_of_its_resource() {
        let managed = [
            (("staff", "posts"), "posts"),
            (("meetups/agenda-items", "speaker-notes"), "notes"),
        ];
        let names = LogNames {
            slugs: ["posts", "settings", "website/lessons"].map(str::to_owned).into(),
            nested: ["meetups/agenda-items", "website/courses/lessons"]
                .map(str::to_owned)
                .into(),
            managed: managed
                .map(|((owner, relation), name)| ((owner.to_owned(), relation.to_owned()), name.to_owned()))
                .into(),
        };
        for (path, name) in [
            ("posts", "posts"),
            ("website/lessons", "website/lessons"),
            ("settings", "settings"),
            ("posts/lenses/drafts", "posts"),
            ("agenda-items", "meetups/agenda-items"),
            ("meetups/12/agenda-items", "meetups/agenda-items"),
            ("evenings/12/agenda-items", "meetups/agenda-items"),
            ("meetups/12/agenda-items/lenses/late", "meetups/agenda-items"),
            ("website/courses/a%2Fb/lessons", "website/courses/lessons"),
            ("staff/7/relations/posts", "posts"),
            ("meetups/12/agenda-items/3/relations/speaker_notes", "notes"),
            ("staff/7/relations/unknown", "staff/7/relations/unknown"),
        ] {
            assert_eq!(names.name(path), name, "{path}");
        }
    }
}
