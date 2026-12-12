// Package index_test checks the customers resource of the Go edition's page
// "Introduction" (docs/go/getting-started/index.md), which Shop doesn't
// register.
package index_test

import (
	"testing"

	"shop/docs/getting-started/index/admin"
)

func TestTheResourceBoots(t *testing.T) {
	if err := admin.Customers().Boot(); err != nil {
		t.Fatal(err)
	}
}
