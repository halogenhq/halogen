// Package quickstart_test checks the products resource of the Go edition's
// page "Build your first resource" (docs/go/getting-started/quickstart.md),
// which Shop doesn't register.
package quickstart_test

import (
	"testing"

	"shop/docs/getting-started/quickstart/admin"
)

func TestTheResourceBoots(t *testing.T) {
	if err := admin.Products().Boot(); err != nil {
		t.Fatal(err)
	}
}
