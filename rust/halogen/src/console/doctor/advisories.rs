use laravel::http::client;
use laravel::prelude::*;
use semver::Version;
use serde::{Deserialize, Serialize};

const URL: &str = "https://raw.githubusercontent.com/halogenhq/plugins/main/advisories.toml";
const HALOGENS_URL: &str =
    "https://api.github.com/repos/halogenhq/halogen/security-advisories?state=published&per_page=100";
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

/// Halogen's own advisories, as GitHub lists those that its repository published.
#[derive(Debug)]
pub(super) struct HalogensAdvisories(Vec<Published>);

#[derive(Debug, Deserialize)]
struct Published {
    ghsa_id: String,
    severity: String,
    summary: String,
    html_url: String,
    vulnerabilities: Vec<Vulnerability>,
}

#[derive(Debug, Deserialize)]
struct Vulnerability {
    package: Package,
    /// Such as `>= 0.1.0, < 0.9.1`.
    vulnerable_version_range: Option<String>,
    patched_versions: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Package {
    ecosystem: String,
    name: Option<String>,
}

/// An advisory that names an installed version of a plugin or of Halogen.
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

impl HalogensAdvisories {
    /// GitHub answers 60 requests an hour without a token for each address, which a CI's runners share.
    pub(super) async fn fetch() -> laravel::Result<Self> {
        let token = std::env::var("GITHUB_TOKEN").ok().filter(|token| !token.is_empty());
        let mut published = Vec::new();
        let mut next = Some(HALOGENS_URL.to_owned());
        while let Some(url) = next {
            let mut request = client::get(&url).accept("application/vnd.github+json");
            if let Some(token) = &token {
                request = request.token(token);
            }
            let response = request
                .ensure_successful()
                .await
                .context("the advisories of Halogen couldn't be fetched from GitHub")?;
            published.extend(
                response
                    .json::<Vec<Published>>()
                    .context("the advisories of Halogen can't be read")?,
            );
            next = response.header("link").and_then(next_page);
        }
        Ok(Self(published))
    }

    /// The advisories that name `version` of the crate.
    pub(super) fn of(&self, version: &str) -> laravel::Result<Vec<Match>> {
        let version = Version::parse(version)?;
        let mut found = Vec::new();
        for advisory in &self.0 {
            for vulnerability in &advisory.vulnerabilities {
                let Vulnerability { package, .. } = vulnerability;
                if (package.ecosystem.as_str(), package.name.as_deref()) != (LANGUAGE, Some("halogen")) {
                    continue;
                }
                let holds = vulnerability
                    .vulnerable_version_range
                    .as_deref()
                    .map_or(Ok(true), |range| holds(range, &version))
                    .with_context(|| format!("the versions that {} affects can't be read", advisory.ghsa_id))?;
                if holds {
                    found.push(Match {
                        id: advisory.ghsa_id.clone(),
                        severity: advisory.severity.clone(),
                        summary: advisory.summary.clone(),
                        url: advisory.html_url.clone(),
                        fixed: vulnerability.patched_versions.clone().filter(|fixed| !fixed.is_empty()),
                    });
                    break;
                }
            }
        }
        Ok(found)
    }
}

fn next_page(links: &str) -> Option<String> {
    links.split(',').find_map(|link| {
        let (url, parameters) = link.trim().strip_prefix('<')?.split_once('>')?;
        parameters.contains("rel=\"next\"").then(|| url.to_owned())
    })
}

// `VersionReq` leaves a pre-release out of every range that doesn't name one.
fn holds(range: &str, version: &Version) -> Result<bool, semver::Error> {
    for bound in range.split(',').map(str::trim) {
        let limit = bound.trim_start_matches(['<', '>', '=']);
        let order = version.cmp(&Version::parse(limit.trim())?);
        let is_within = match &bound[..bound.len() - limit.len()] {
            "<" => order.is_lt(),
            "<=" => order.is_le(),
            ">" => order.is_gt(),
            ">=" => order.is_ge(),
            _ => order.is_eq(),
        };
        if !is_within {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Match {
    /// `subject` is what the advisory names, such as "Halogen 0.9.0".
    pub(super) fn line(&self, subject: &str) -> String {
        let fix = match &self.fixed {
            Some(fixed) => format!("Update it to {fixed}"),
            None => "No version fixes it yet".to_owned(),
        };
        format!(
            "{subject} has a {} severity advisory, {}: {}. {fix}: {}",
            self.severity,
            self.id,
            self.summary.trim_end_matches('.'),
            self.url,
        )
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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
            advisories.of("redirects", Some("0.2.0"))[0].line("The `redirects` plugin 0.2.0"),
            "The `redirects` plugin 0.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to \
             another origin. Update it to 0.3.4: https://github.com/halogenhq/plugins/issues/1",
        );
        assert_eq!(
            advisories.of("redirects", Some("1.2.0"))[0].line("The `redirects` plugin 1.2.0"),
            "The `redirects` plugin 1.2.0 has a high severity advisory, HALOGEN-2026-0001: An old link redirects to \
             another origin. No version fixes it yet: https://github.com/halogenhq/plugins/issues/1",
        );
    }

    fn halogens(version: &str) -> laravel::Result<Vec<(String, Option<String>)>> {
        let published = serde_json::from_value(json!([
            {
                "ghsa_id": "GHSA-aaaa-aaaa-aaaa",
                "severity": "medium",
                "summary": "A list shows a title",
                "html_url": "https://github.com/halogenhq/halogen/security/advisories/GHSA-aaaa-aaaa-aaaa",
                "vulnerabilities": [
                    { "package": { "ecosystem": "go", "name": "halogenhq.dev/halogen" }, "vulnerable_version_range": ">= 0.1.0", "patched_versions": null },
                    { "package": { "ecosystem": "rust", "name": "halogen" }, "vulnerable_version_range": ">= 0.2.0, < 0.9.1", "patched_versions": "0.9.1" },
                    { "package": { "ecosystem": "rust", "name": "halogen" }, "vulnerable_version_range": "= 0.10.0", "patched_versions": "" },
                ],
            },
            {
                "ghsa_id": "GHSA-bbbb-bbbb-bbbb",
                "severity": "low",
                "summary": "Another package",
                "html_url": "https://github.com/halogenhq/halogen/security/advisories/GHSA-bbbb-bbbb-bbbb",
                "vulnerabilities": [{ "package": { "ecosystem": "other", "name": null }, "vulnerable_version_range": null, "patched_versions": null }],
            },
        ]))?;
        Ok(HalogensAdvisories(published)
            .of(version)?
            .into_iter()
            .map(|advisory| (advisory.id, advisory.fixed))
            .collect())
    }

    #[test]
    fn halogens_advisories_name_the_crates_versions_in_their_range() -> laravel::Result<()> {
        let fixed = |version: &str| ("GHSA-aaaa-aaaa-aaaa".to_owned(), Some(version.to_owned()));
        assert_eq!(halogens("0.1.9")?, []);
        assert_eq!(halogens("0.2.0")?, [fixed("0.9.1")]);
        assert_eq!(halogens("0.9.1-rc.1")?, [fixed("0.9.1")]);
        assert_eq!(halogens("0.9.1")?, []);
        assert_eq!(halogens("0.10.0")?, [("GHSA-aaaa-aaaa-aaaa".to_owned(), None)]);
        Ok(())
    }

    #[test]
    fn a_range_that_is_no_version_is_refused() {
        assert!(holds("before 0.3", &Version::new(0, 2, 0)).is_err());
        assert!(holds("<= 0.2.0", &Version::new(0, 2, 0)).unwrap());
        assert!(!holds("> 0.2.0", &Version::new(0, 2, 0)).unwrap());
    }

    #[test]
    fn the_next_page_is_the_link_that_says_so() {
        let links =
            r#"<https://api.github.com/a?before=1>; rel="prev", <https://api.github.com/a?after=2>; rel="next""#;
        assert_eq!(next_page(links), Some("https://api.github.com/a?after=2".to_owned()));
        assert_eq!(next_page(r#"<https://api.github.com/a?before=1>; rel="prev""#), None);
    }
}
