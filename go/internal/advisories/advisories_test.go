package advisories

import (
	"strings"
	"testing"
)

const file = `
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
summary = "The crate's list shows every tenant's links"
severity = "medium"
url = "https://github.com/halogenhq/plugins/issues/2"
languages = ["rust"]
affected = [{}]

[[advisory]]
id = "HALOGEN-2026-0003"
plugin = "announcements"
summary = "A draft shows before its date"
severity = "low"
url = "https://github.com/halogenhq/plugins/issues/3"
languages = ["go"]
affected = [{ fixed = "0.1.0" }]
`

func fixes(t *testing.T, version *string) []string {
	t.Helper()
	advisories, err := Read(file)
	if err != nil {
		t.Fatal(err)
	}
	fixed := []string{}
	for _, advisory := range advisories.Of("redirects", version) {
		if advisory.Fixed == nil {
			fixed = append(fixed, "none")
		} else {
			fixed = append(fixed, *advisory.Fixed)
		}
	}

	return fixed
}

func TestAnAdvisoryNamesTheVersionsFromItsStartToItsFix(t *testing.T) {
	for version, want := range map[string]string{
		"v0.1.9":      "",
		"v0.2.0":      "v0.3.4",
		"v0.3.4-rc.1": "v0.3.4",
		"v0.3.4":      "",
		"v1.2.0":      "none",
	} {
		if got := strings.Join(fixes(t, &version), ", "); got != want {
			t.Errorf("%s is fixed in %q, want %q", version, got, want)
		}
	}
}

func TestAPluginWithoutAModulesVersionHasNone(t *testing.T) {
	devel := "(devel)"
	for _, version := range []*string{nil, &devel} {
		if got := fixes(t, version); len(got) != 0 {
			t.Errorf("the advisories are %q", got)
		}
	}
}

func TestAnotherPluginOrLanguageHasNone(t *testing.T) {
	advisories, err := Read(file)
	if err != nil {
		t.Fatal(err)
	}
	version := "v0.2.0"
	if found := advisories.Of("uptime", &version); len(found) != 0 {
		t.Errorf("the advisories are %v", found)
	}
	if found := advisories.Of("redirects", &version); len(found) != 1 || found[0].ID != "HALOGEN-2026-0001" {
		t.Errorf("the advisories are %v", found)
	}
}

func TestARangeWithoutAStartHoldsEveryVersionBeforeItsFix(t *testing.T) {
	advisories, err := Read(file)
	if err != nil {
		t.Fatal(err)
	}
	// An untagged module's pseudo-version sorts before v0.0.0.
	untagged, fixed := "v0.0.0-20261215233706-63fbdeebd61d", "v0.1.0"
	if found := advisories.Of("announcements", &untagged); len(found) != 1 {
		t.Errorf("the advisories are %v", found)
	}
	if found := advisories.Of("announcements", &fixed); len(found) != 0 {
		t.Errorf("the advisories are %v", found)
	}
}

func TestAFileWithoutAdvisoriesNamesNone(t *testing.T) {
	advisories, err := Read("")
	if err != nil {
		t.Fatal(err)
	}
	version := "v0.2.0"
	if found := advisories.Of("redirects", &version); len(found) != 0 {
		t.Errorf("the advisories are %v", found)
	}
}

func TestAVersionThatIsntSemanticIsRefused(t *testing.T) {
	_, err := Read(`
[[advisory]]
id = "HALOGEN-2026-0003"
plugin = "redirects"
affected = [{ introduced = "one" }]
`)
	if err == nil || !strings.Contains(err.Error(), `HALOGEN-2026-0003's introduced "one" isn't a version`) {
		t.Errorf("the error is %v", err)
	}
}
