package events

import (
	"os"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
)

// The Tags plugin, the module github.com/halogenhq/halogen-tags/go: a
// meetup's topics are Spatie's tags of the type topic, one set that both
// titles share, which the editors name and keep on the Topics page and among
// which the community team chooses. The module's own tests cover the field,
// the filter and the page in depth.

func TestTheTagsPluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "tags", os.DirFS(t.TempDir()))
}
