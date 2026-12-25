package entries_test

import (
	"context"
	"fmt"
	"strings"

	"halogenhq.dev/halogen/entries"
)

// An entry's setters say how its value shows.
func ExampleNewTextEntry() {
	panel := Panel(func(p *Post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Title).Copyable(),
			entries.NewTextEntry(&p.PublishedAt).Since().Placeholder("Not published"),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}

// A computed entry shows what no column holds.
func ExampleNewComputedTextEntry() {
	panel := Panel(func(p *Post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Title),
			entries.NewComputedTextEntry("words", func(_ context.Context, post *Post) int { return len(strings.Fields(post.Content)) }).Numeric(0),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
