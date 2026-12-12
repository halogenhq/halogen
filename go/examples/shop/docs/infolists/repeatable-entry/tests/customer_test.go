// Package tests holds the test of the Go edition's page "RepeatableEntry"
// (docs/go/infolists/repeatable-entry.md).
package tests

//#region infolists/repeatable-entry/10
import (
	"strconv"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestACustomerShowsTheirAddresses(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	postalCode := "78701"
	home := models.Address{
		Label:      "Home",
		Street:     "1100 Congress Ave",
		City:       "Austin",
		PostalCode: &postalCode,
		Country:    "United States",
		Primary:    true,
	}
	customer := client.Create(factories.Customer, func(c *models.Customer) {
		c.Addresses = &db.JSON[[]models.Address]{V: []models.Address{home}}
	})

	// The postal code stays on the server: no entry shows it.
	halogentest.ReadInfolist(t, client.ActingAs(&admin).Get("/admin/customers/"+strconv.FormatInt(customer.ID, 10))).
		AssertInfolistEntryState("addresses", []map[string]any{{
			"urls": map[string]string{},
			"values": map[string]any{
				"label":   "Home",
				"primary": true,
				"street":  "1100 Congress Ave",
				"city":    "Austin",
				"country": "United States",
			},
		}})
}

//#endregion infolists/repeatable-entry/10
