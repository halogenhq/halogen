package advisories

import (
	"context"
	"fmt"
	"os"
	"strings"

	"go.laravel.com/httpclient"
	"golang.org/x/mod/semver"

	"halogenhq.dev/halogen/internal/doctor"
)

// HalogensURL is GitHub's list of the advisories that Halogen's repository
// published.
const HalogensURL = "https://api.github.com/repos/halogenhq/halogen/security-advisories?state=published&per_page=100"

const module = "halogenhq.dev/halogen"

// Halogens are Halogen's own advisories.
type Halogens []published

type published struct {
	ID              string `json:"ghsa_id"`
	Severity        string `json:"severity"`
	Summary         string `json:"summary"`
	URL             string `json:"html_url"`
	Vulnerabilities []struct {
		Package struct {
			Ecosystem string `json:"ecosystem"`
			Name      string `json:"name"`
		} `json:"package"`
		// Such as ">= 0.1.0, < 0.9.1".
		Range   string `json:"vulnerable_version_range"`
		Patched string `json:"patched_versions"`
	} `json:"vulnerabilities"`
}

// FetchHalogens reads Halogen's advisories from GitHub, which answers 60
// requests an hour without a token for each address. A CI's runners share
// theirs, so it sends the GITHUB_TOKEN of the environment.
func FetchHalogens(ctx context.Context) (Halogens, error) {
	client := httpclient.Accept("application/vnd.github+json").EnsureSuccessful()
	if token := os.Getenv("GITHUB_TOKEN"); token != "" {
		client = client.Token(token)
	}
	var all Halogens
	for url := HalogensURL; url != ""; {
		response, err := client.Get(ctx, url)
		if err != nil {
			return nil, fmt.Errorf("the advisories of Halogen couldn't be fetched from GitHub: %w", err)
		}
		page, err := response.JSON[Halogens]()
		if err != nil {
			return nil, fmt.Errorf("the advisories of Halogen can't be read: %w", err)
		}
		all = append(all, page...)
		url = nextPage(response.Header.Get("Link"))
	}

	return all, nil
}

func nextPage(links string) string {
	for link := range strings.SplitSeq(links, ",") {
		url, parameters, _ := strings.Cut(strings.TrimSpace(link), ">")
		if strings.Contains(parameters, `rel="next"`) {
			return strings.TrimPrefix(url, "<")
		}
	}

	return ""
}

// Of returns the advisories that name version of Halogen's module, such as
// v0.9.0, or nil for a version that isn't a module's, such as of a directory
// that a replace directive names.
func (h Halogens) Of(version string) ([]doctor.Advisory, error) {
	if !semver.IsValid(version) {
		return nil, nil
	}
	found := []doctor.Advisory{}
	for _, advisory := range h {
		for _, vulnerability := range advisory.Vulnerabilities {
			if vulnerability.Package.Ecosystem != language || vulnerability.Package.Name != module {
				continue
			}
			holds, err := holds(vulnerability.Range, version)
			if err != nil {
				return nil, fmt.Errorf("the versions that %s affects can't be read: %w", advisory.ID, err)
			}
			if !holds {
				continue
			}
			match := doctor.Advisory{ID: advisory.ID, Severity: advisory.Severity, Summary: advisory.Summary, URL: advisory.URL}
			if vulnerability.Patched != "" {
				match.Fixed = new("v" + strings.TrimPrefix(vulnerability.Patched, "v"))
			}
			found = append(found, match)

			break
		}
	}

	return found, nil
}

func holds(versions, version string) (bool, error) {
	if versions == "" {
		return true, nil
	}
	for bound := range strings.SplitSeq(versions, ",") {
		bound = strings.TrimSpace(bound)
		limit := strings.TrimLeft(bound, "<>=")
		operator := strings.TrimSuffix(bound, limit)
		limit = "v" + strings.TrimPrefix(strings.TrimSpace(limit), "v")
		if !semver.IsValid(limit) {
			return false, fmt.Errorf("%q isn't a version and its bound, such as < 1.2.0", bound)
		}
		order := semver.Compare(version, limit)
		var isWithin bool
		switch operator {
		case "<":
			isWithin = order < 0
		case "<=":
			isWithin = order <= 0
		case ">":
			isWithin = order > 0
		case ">=":
			isWithin = order >= 0
		default:
			isWithin = order == 0
		}
		if !isWithin {
			return false, nil
		}
	}

	return true, nil
}
