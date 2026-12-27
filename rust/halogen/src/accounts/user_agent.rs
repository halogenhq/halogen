use crate::schema::props::DeviceKind;

// What a user agent names, each part `None` when it doesn't.
pub(super) struct UserAgent {
    pub(super) browser: Option<&'static str>,
    pub(super) system: Option<&'static str>,
    pub(super) kind: Option<DeviceKind>,
}

struct Browser {
    name: &'static str,
    // The user agent has one of them, and each of `with`.
    tokens: &'static [&'static str],
    with: &'static [&'static str],
}

struct System {
    name: &'static str,
    kind: DeviceKind,
    tokens: &'static [&'static str],
}

const fn browser(name: &'static str, tokens: &'static [&'static str]) -> Browser {
    Browser {
        name,
        tokens,
        with: &[],
    }
}

const fn system(name: &'static str, kind: DeviceKind, tokens: &'static [&'static str]) -> System {
    System { name, kind, tokens }
}

// In this order, since most browsers name Chrome and Safari too. An application's view of a page names Safari's engine
// without a version.
const BROWSERS: [Browser; 6] = [
    browser("Edge", &["Edg/", "EdgA/", "EdgiOS/"]),
    browser("Opera", &["OPR/", "OPT/"]),
    browser("Samsung Internet", &["SamsungBrowser/"]),
    browser("Firefox", &["Firefox/", "FxiOS/"]),
    browser("Chrome", &["Chrome/", "CriOS/"]),
    Browser {
        name: "Safari",
        tokens: &["Safari/"],
        with: &["Version/"],
    },
];

// In this order, since Android names Linux too.
const SYSTEMS: [System; 6] = [
    system("iOS", DeviceKind::Mobile, &["iPhone", "iPad", "iPod"]),
    system("Android", DeviceKind::Mobile, &["Android"]),
    system("Windows", DeviceKind::Desktop, &["Windows"]),
    system("ChromeOS", DeviceKind::Desktop, &["CrOS"]),
    system("macOS", DeviceKind::Desktop, &["Macintosh"]),
    system("Linux", DeviceKind::Desktop, &["Linux"]),
];

impl UserAgent {
    pub(super) fn read(text: &str) -> Self {
        let has = |token: &&str| text.contains(*token);
        let browser = BROWSERS
            .iter()
            .find(|browser| browser.tokens.iter().any(has) && browser.with.iter().all(has));
        let system = SYSTEMS.iter().find(|system| system.tokens.iter().any(has));
        Self {
            browser: browser.map(|browser| browser.name),
            system: system.map(|system| system.name),
            kind: system.map(|system| system.kind),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize)]
    struct Vectors {
        rules: Rules,
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Rules {
        browsers: Vec<Rule>,
        systems: Vec<Rule>,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    struct Rule {
        name: String,
        kind: Option<DeviceKind>,
        tokens: Vec<String>,
        #[serde(default)]
        with: Vec<String>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Case {
        name: String,
        user_agent: String,
        device: Named,
    }

    #[derive(Deserialize)]
    struct Named {
        browser: Option<String>,
        system: Option<String>,
        kind: Option<DeviceKind>,
    }

    fn rule(name: &str, kind: Option<DeviceKind>, tokens: &[&str], with: &[&str]) -> Rule {
        let texts = |texts: &[&str]| texts.iter().map(|text| (*text).to_owned()).collect();
        Rule {
            name: name.to_owned(),
            kind,
            tokens: texts(tokens),
            with: texts(with),
        }
    }

    #[test]
    fn every_user_agent_reads_as_the_vectors() {
        let vectors: Vectors =
            serde_json::from_str(include_str!("../../../../conformance/vectors/user-agents.json")).unwrap();
        assert!(!vectors.cases.is_empty());
        for case in vectors.cases {
            let read = UserAgent::read(&case.user_agent);
            assert_eq!(read.browser, case.device.browser.as_deref(), "{}", case.name);
            assert_eq!(read.system, case.device.system.as_deref(), "{}", case.name);
            assert_eq!(read.kind, case.device.kind, "{}", case.name);
        }
        let browsers: Vec<_> = BROWSERS.iter().map(|b| rule(b.name, None, b.tokens, b.with)).collect();
        assert_eq!(browsers, vectors.rules.browsers);
        let systems: Vec<_> = SYSTEMS
            .iter()
            .map(|s| rule(s.name, Some(s.kind), s.tokens, &[]))
            .collect();
        assert_eq!(systems, vectors.rules.systems);
    }
}
