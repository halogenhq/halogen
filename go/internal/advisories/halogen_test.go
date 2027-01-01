package advisories

import (
	"encoding/json/v2"
	"strings"
	"testing"
)

const halogens = `[
	{
		"ghsa_id": "GHSA-aaaa-aaaa-aaaa", "severity": "medium", "summary": "A list shows a title",
		"html_url": "https://github.com/halogenhq/halogen/security/advisories/GHSA-aaaa-aaaa-aaaa",
		"vulnerabilities": [
			{"package": {"ecosystem": "rust", "name": "halogen"}, "vulnerable_version_range": ">= 0.1.0", "patched_versions": null},
			{"package": {"ecosystem": "go", "name": "halogenhq.dev/halogen"}, "vulnerable_version_range": ">= 0.5.0, < 0.9.1", "patched_versions": "0.9.1"},
			{"package": {"ecosystem": "go", "name": "halogenhq.dev/halogen"}, "vulnerable_version_range": "= 0.10.0", "patched_versions": ""}
		]
	},
	{
		"ghsa_id": "GHSA-bbbb-bbbb-bbbb", "severity": "low", "summary": "Another package",
		"html_url": "https://github.com/halogenhq/halogen/security/advisories/GHSA-bbbb-bbbb-bbbb",
		"vulnerabilities": [{"package": {"ecosystem": "other", "name": null}, "vulnerable_version_range": null, "patched_versions": null}]
	}
]`

func TestHalogensAdvisoriesNameTheModulesVersionsInTheirRange(t *testing.T) {
	var advisories Halogens
	if err := json.Unmarshal([]byte(halogens), &advisories); err != nil {
		t.Fatal(err)
	}
	for version, want := range map[string]string{
		"v0.4.9":      "",
		"v0.5.0":      "v0.9.1",
		"v0.9.1-rc.1": "v0.9.1",
		"v0.9.1":      "",
		"v0.10.0":     "none",
		"(devel)":     "",
		"":            "",
	} {
		found, err := advisories.Of(version)
		if err != nil {
			t.Fatal(err)
		}
		if checked := found != nil; checked != strings.HasPrefix(version, "v") {
			t.Errorf("%q was checked: %v", version, checked)
		}
		got := ""
		for _, advisory := range found {
			got = "none"
			if advisory.Fixed != nil {
				got = *advisory.Fixed
			}
		}
		if got != want || len(found) > 1 {
			t.Errorf("%q is fixed in %q, want %q", version, got, want)
		}
	}
}

func TestARangeOfHalogensThatIsNoVersionIsRefused(t *testing.T) {
	if _, err := holds("before 0.3", "v0.2.0"); err == nil {
		t.Error("the range was read")
	}
	for versions, want := range map[string]bool{"<= 0.2.0": true, "> 0.2.0": false, "": true} {
		if got, err := holds(versions, "v0.2.0"); got != want || err != nil {
			t.Errorf("%q holds v0.2.0: %v, %v", versions, got, err)
		}
	}
}

func TestTheNextPageIsTheLinkThatSaysSo(t *testing.T) {
	links := `<https://api.github.com/a?before=1>; rel="prev", <https://api.github.com/a?after=2>; rel="next"`
	if next := nextPage(links); next != "https://api.github.com/a?after=2" {
		t.Errorf("the next page is %q", next)
	}
	if next := nextPage(`<https://api.github.com/a?before=1>; rel="prev"`); next != "" {
		t.Errorf("the next page is %q", next)
	}
}
