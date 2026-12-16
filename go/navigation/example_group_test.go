package navigation_test

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/navigation"
)

// A group's schema is what the sidebar receives of it.
func ExampleGroup_Schema() {
	group := navigation.NewGroup("Administration").Collapsed().Schema(context.Background())

	fmt.Println(*group.Label, *group.Collapsible, *group.Collapsed)
	// Output: Administration true true
}
