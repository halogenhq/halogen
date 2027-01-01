use std::panic::Location;

/// Where a host's code makes a part of a panel, which the boot's report names in front of the part's problem.
#[derive(Debug, Clone, Copy)]
pub struct Site(&'static Location<'static>);

impl Site {
    /// The call of the function that calls it, which is `#[track_caller]` too.
    #[track_caller]
    pub fn here() -> Self {
        Self(Location::caller())
    }

    /// `problem` with the site in front of it, unless one that is closer to its cause is there.
    pub(crate) fn of(self, problem: String) -> String {
        if self.is_halogens() || split(&problem).is_some() {
            return problem;
        }
        format!("{}:{}: {problem}", self.0.file(), self.0.line())
    }

    // A part that Halogen makes for itself has no line that a host could change.
    fn is_halogens(self) -> bool {
        file!()
            .strip_suffix("site.rs")
            .is_some_and(|own| self.0.file().starts_with(own))
    }
}

/// Puts `site` in front of each problem that names none.
pub(crate) fn place(problems: &mut [String], site: Site) {
    for problem in problems {
        *problem = site.of(std::mem::take(problem));
    }
}

/// `problem` as `owned` words it for what holds its part, with its site still in front.
pub(crate) fn within(problem: &str, owned: impl FnOnce(&str) -> String) -> String {
    match split(problem) {
        Some((site, problem)) => format!("{site}: {}", owned(problem)),
        None => owned(problem),
    }
}

fn split(problem: &str) -> Option<(&str, &str)> {
    let (site, problem) = problem.split_once(": ")?;
    let (file, line) = site.rsplit_once(':')?;
    (file.ends_with(".rs") && !line.is_empty() && line.bytes().all(|byte| byte.is_ascii_digit()))
        .then_some((site, problem))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_keeps_the_site_closest_to_its_cause() {
        let closest = "src/admin/tags.rs:16: TagResource can't sort by `name`".to_owned();
        let mut problems = vec![closest.clone()];
        place(&mut problems, Site::here());
        assert_eq!(problems, [closest]);
    }

    #[test]
    fn an_owner_goes_after_the_site() {
        let owned = |problem: &str| within(problem, |problem| format!("the `tags` plugin: {problem}"));
        assert_eq!(
            owned("src/admin/tags.rs:16: TagResource has no title"),
            "src/admin/tags.rs:16: the `tags` plugin: TagResource has no title"
        );
        assert_eq!(owned("its slug: `a.rs: b`"), "the `tags` plugin: its slug: `a.rs: b`");
    }

    #[test]
    fn a_part_of_halogens_own_has_no_site() {
        assert_eq!(Site::here().of("one".to_owned()), "one");
    }
}
