package panel

import (
	"encoding/json/v2"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"

	"demo/models"
	"demo/tests"
)

// What a coding agent reads of The Forge through halogen:mcp, which every edition's Forge answers the same.
func TestEachToolAnswersAsEveryEditionDoes(t *testing.T) {
	client := tests.New(t)
	cases := filepath.Join("..", "..", "..", "..", "..", "conformance", "dev-mcp", "cases.json")
	conformance.AssertDevMCPCases[models.User](t, client, cases, "role")
}

func TestTheDoctorToolFindsAWritersPostsWithoutAnIndex(t *testing.T) {
	client := tests.New(t)
	dropWritersIndex(t, client)
	answer, err := halogentest.NewDevMCP(t, client).Call("doctor", map[string]any{})
	if err != nil {
		t.Fatal(err)
	}
	var reports struct {
		Panels []struct {
			Resources []resourceReport `json:"resources"`
		} `json:"panels"`
	}
	if err := json.Unmarshal(answer, &reports); err != nil {
		t.Fatal(err)
	}
	at := slices.IndexFunc(reports.Panels[0].Resources, func(resource resourceReport) bool { return resource.Slug == "posts" })
	if at < 0 || !slices.ContainsFunc(reports.Panels[0].Resources[at].Findings, func(finding string) bool {
		return strings.HasPrefix(finding, "`posts.user_id` is a relation's key with no index")
	}) {
		t.Errorf("the doctor finds %s", answer)
	}
}

type resourceReport struct {
	Slug     string   `json:"slug"`
	Findings []string `json:"findings"`
}

func TestProductionListsNoToolAndAnswersNone(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_ENV": "production"}))
	server := halogentest.NewDevMCP(t, client)
	if names := server.ToolNames(); len(names) > 0 {
		t.Errorf("production lists %q", names)
	}
	if answer, err := server.Call("list-resources", map[string]any{}); err == nil || !strings.Contains(err.Error(), "`local` or `testing`") {
		t.Errorf("production answers %s, %v", answer, err)
	}
}
