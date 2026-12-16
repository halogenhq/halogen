// Package search holds the team's handbook as a global search provider, of
// the Go edition's page "Make records findable from global search"
// (docs/go/resources/global-search.md).
package search

//#region resources/global-search/9
import (
	"context"
	"strings"

	"halogenhq.dev/halogen"

	"shop/models"
)

// Handbook is the pages of the team's handbook, which lives on its own site.
type Handbook struct{}

var pages = []halogen.GlobalSearchResult{
	{Title: "Packing fragile orders", URL: "https://handbook.example.com/packing"},
	{Title: "Refunds and returns", URL: "https://handbook.example.com/refunds"},
	{Title: "Shipping rates", URL: "https://handbook.example.com/shipping"},
}

// ID names the handbook's group among the panel's providers.
func (Handbook) ID() string { return "handbook" }

// Label heads the handbook's group in the palette.
func (Handbook) Label(context.Context) string { return "Handbook" }

// Results returns the pages whose title holds search, in the handbook's
// order.
func (Handbook) Results(_ context.Context, _ *models.User, search string) ([]halogen.GlobalSearchResult, error) {
	search = strings.ToLower(search)
	var found []halogen.GlobalSearchResult
	for _, page := range pages {
		if strings.Contains(strings.ToLower(page.Title), search) {
			found = append(found, page)
		}
	}

	return found, nil
}

//#endregion resources/global-search/9
