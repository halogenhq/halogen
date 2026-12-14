package samples

import (
	"testing"

	"shop/docs/getting-started/index/admin"
)

func TestTheIntroductionsCustomersBoot(t *testing.T) {
	if err := admin.Customers().Boot(); err != nil {
		t.Fatal(err)
	}
}
