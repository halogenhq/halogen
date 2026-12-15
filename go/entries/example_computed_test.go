package entries_test

import (
	"fmt"
	"strings"

	"halogenhq.dev/halogen/entries"
)

// A computed entry shows what no column holds.
func ExampleNewComputedTextEntry() {
	panel := Panel(func(p *Post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Title),
			entries.NewComputedTextEntry("words", func(post *Post) any { return len(strings.Fields(post.Content)) }).Numeric(0),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
