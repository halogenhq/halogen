package samples

import (
	"testing"

	"shop/docs/getting-started/quickstart/admin"
)

func TestTheQuickstartsProductsBoot(t *testing.T) {
	if err := admin.Products().Boot(); err != nil {
		t.Fatal(err)
	}
}
