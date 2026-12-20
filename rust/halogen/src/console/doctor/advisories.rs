use laravel::http::client;
use laravel::prelude::*;
use semver::Version;
use serde::{Deserialize, Serialize};

const URL: &str = "https://raw.githubusercontent.com/halogenhq/plugins/main/advisories.toml";
const LANGUAGE: &str = "rust";

/// The plugin directory's advisories, its `advisories.toml`.
#[derive(Debug, Deserialize)]
pub(super) struct Advisories {
    #[serde(default, rename = "advisory")]
    entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    plugin: String,
    summary: String,
    severity: String,
    url: String,
    /// The languages whose packages it affects, every one by default.
    #[serde(default)]
    languages: Vec<String>,
    affected: Vec<Range>,
}

/// The versions from `introduced`, or the first one, up to `fixed`, the first that fixes it, as OSV's ranges.
#[derive(Debug, Deserialize)]
struct Range {
    introduced: Option<Version>,
    fixed: Option<Version>,
}

impl Range {
    fn holds(&self, version: &Version) -> bool {
        self.introduced.as_ref().is_none_or(|introduced| version >= introduced)
            && self.fixed.as_ref().is_none_or(|fixed| version < fixed)
    }
}

/// An advisory that names an installed plugin's version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Match {
    id: String,
    severity: String,
    summary: String,
    url: String,
    /// The first version that fixes it, when there is one.
    fixed: Option<String>,
}

impl Advisories {
    pub(super) async fn fetch() -> laravel::Result<Self> {
        let response = client::get(URL)
            .ensure_successful()
            .await
            .with_context(|| format!("the plugin directory's advisories couldn't be fetched from {URL}"))?;
        Self::read(&response.text())
            .with_context(|| format!("the plugin directory's advisories at {URL} can't be read"))
    }

    fn read(file: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(file)
    }

    /// The advisories that name `version` of the plugin whose ID is `plugin`, none for a version
    /// that isn't a semantic one, such as of a plugin of the application's own crate.
    pub(super) fn of(&self, plugin: &str, version: Option<&str>) -> Vec<Match> {
        let Some(version) = version.and_then(|version| Version::parse(version).ok()) else {
            return Vec::new();
        };
        self.entries
            .iter()
            .filter(|entry| {
                entry.plugin == plugin
                    && (entry.languages.is_empty() || entry.languages.iter().any(|language| language == LANGUAGE))
            })
            .filter_map(|entry| {
                let range = entry.affected.iter().find(|range| range.holds(&version))?;
                Some(Match {
                    id: entry.id.clone(),
                    severity: entry.severity.clone(),
                    summary: entry.summary.clone(),
                    url: entry.url.clone(),
                    fixed: range.fixed.as_ref().map(Version::to_string),
                })
            })
            .collect()
    }
}

impl Match {
    pub(super) fn line(&self, plugin: &str, version: &str) -> String {
        let fix = match &self.fixed {
            Some(fixed) => format!("Update it to {fixed}"),
            None => "No version fixes it yet".to_owned(),
        };
        format!(
            "The `{plugin}` plugin {version} has a {} severity advisory, {}: {}. {fix}: {}",
            self.severity,
            self.id,
            self.summary.trim_end_matches('.'),
            self.url,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
        [[advisory]]
        id = "HALOGEN-2026-0001"
        plugin = "redirects"
        summary = "An old link redirects to another origin"
        severity = "high"
        url = "https://github.com/halogenhq/plugins/issues/1"
        affected = [{ introduced = "0.2.0", fixed = "0.3.4" }, { introduced = "1.0.0" }]

        [[advisory]]
        id = "HALOGEN-2026-0002"
        plugin = "redirects"
        summary = "The Go module's list shows every tenant's links"
        severity = "medium"
        url = "https://github.com/halogenhq/plugins/issues/2"
        languages = ["go"]
        affected = [{}]

        [[advisory]]
        id = "HALOGEN-2026-0003"
        plugin = "announcements"
        summary = "A draft shows before its date"
        severity = "low"
        url = "https://github.com/halogenhq/plugins/issues/3"
        languages = ["rust"]
        affected = [{ fixed = "0.1.0" }]
    "#;

    fn fixes(version: Option<&str>) -> Vec<Option<String>> {
        Advisories::read(FILE)
            .expect("the file is TOML")
            .of("redirects", version)
            .into_iter()
            .map(|advisory| advisory.fixed)
            .collect()
    }

    #[test]
    fn an_advisory_names_the_versions_from_its_start_to_its_fix() {
        assert_eq!(fixes(Some("0.1.9")), []);
        assert_eq!(fixes(Some("0.2.0")), [Some("0.3.4".to_owned())]);
        assert_eq!(fixes(Some("0.3.4-rc.1")), [Some("0.3.4".to_owned())]);
        assert_eq!(fixes(Some("0.3.4")), []);
        assert_eq!(fixes(Some("1.2.0")), [None]);
    }

    #[test]
    fn a_plugin_without_a_version_or_of_another_language_has_none() {
        assert_eq!(fixes(None), []);
        assert_eq!(fixes(Some("unknown")), []);
        let advisories = Advisories::read(FILE).unwrap();
        assert_eq!(advisories.of("uptime", Some("0.2.0")), []);
        assert_eq!(advisories.of("redirects", Some("0.2.0")).len(), 1);
    }

    #[test]
    fn a_range_without_a_start_holds_every_version_before_its_fix() {
        let advisories = Advisories::read(FILE).unwrap();
        assert_eq!(advisories.of("announcements", Some("0.0.0-alpha.1")).len(), 1);
        assert_eq!(advisories.of("announcements", Some("0.1.0")), []);
    }

    #[test]
    fn a_file_without_advisories_names_none() {
        assert_eq!(Advisories::read("").unwrap().of("redirects", Some("0.2.0")), []);
        assert!(Advisories::read("advisory = 1").is_err());
    }

    #[test]
    fn a_warning_names_the_version_that_fixes_it() {
        let advisories = Advisories::read(FILE).unwrap();
        assert_eq!(
            advisories.of("redirects", Some("0.2.0"))[0].line("redirects", "0.2.0"),
            "The `redirects` plugin 0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to \
             another origin. Update it to 0.3.4: https://github.com/halogenhq/plugins/issues/1",
        );
        assert_eq!(
            advisories.of("redirects", Some("1.2.0"))[0].line("redirects", "1.2.0"),
            "The `redirects` plugin 1.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to \
             another origin. No version fixes it yet: https://github.com/halogenhq/plugins/issues/1",
        );
    }
}
