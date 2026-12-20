package events

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// A meetup's programme through the newsroom's MCP server: an agent reads the
// agenda of one meetup at a time, under the meetup's key, and never every
// meetup's at once.

func TestAnAgentReadsAMeetupsAgendaUnderTheMeetup(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	hanoi, slots := programme(t, ctx, "Rust Hanoi #12", "Async traits in practice")
	saigon, _ := programme(t, ctx, "Rust Saigon #3", "Embedded Rust on a budget")
	keynote := slots["Async traits in practice"]
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", tests.Staff(t, ctx, models.RoleEditor))
	agenda := func(tool string, arguments map[string]any) *halogentest.MCPToolResult {
		arguments["resource"] = "agenda-items"
		return mcp.Tool(tool, arguments)
	}

	agenda("describe-resources", map[string]any{}).AssertOK().AssertStructured(map[string]any{
		"resources": []any{map[string]any{"resource": "agenda-items", "parent": map[string]any{"resource": "meetups", "required": true}}},
	})

	// Without its meetup, a list would be every meetup's agenda: the call
	// names the meetup instead.
	agenda("list-records", map[string]any{}).AssertToolError("invalid")
	for _, of := range []struct {
		meetup models.Meetup
		slots  []string
	}{{hanoi, []string{"Async traits in practice"}}, {saigon, []string{"Embedded Rust on a budget"}}} {
		var titles []string
		for _, record := range agenda("list-records", map[string]any{"parent": of.meetup.ID}).AssertOK().Structured[struct {
			Records []struct {
				Title string `json:"title"`
			} `json:"records"`
		}]().Records {
			titles = append(titles, record.Title)
		}
		if !slices.Equal(titles, of.slots) {
			t.Errorf("the agenda of %s is %v, not %v", of.meetup.Title, titles, of.slots)
		}
	}

	// A slot under another meetup's key isn't found, nor is a meetup that
	// doesn't exist.
	agenda("get-record", map[string]any{"parent": saigon.ID, "key": keynote}).AssertToolError("not_found")
	agenda("get-record", map[string]any{"parent": hanoi.ID, "key": keynote}).AssertOK().
		AssertStructured(map[string]any{"title": "Async traits in practice"})
	agenda("list-records", map[string]any{"parent": 999_999}).AssertToolError("not_found")
	// A meetup takes no parent.
	mcp.Tool("list-records", map[string]any{"resource": "meetups", "parent": hanoi.ID}).AssertToolError("invalid")
}
