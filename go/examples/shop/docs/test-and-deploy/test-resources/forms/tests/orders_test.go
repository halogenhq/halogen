package tests

//#region test-and-deploy/test-resources/forms-2
import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheCustomerSelectFindsACustomerByName(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	mai := client.Create(factories.Customer, func(c *models.Customer) { c.Name = "Mai Pham" })
	client.Create(factories.Customer, func(c *models.Customer) { c.Name = "Sam Rivera" })

	client.ActingAs(&staff).
		GetJSON("/admin/orders/fields/customer_id/options?search=mai").
		AssertOK().
		AssertExactJSON([]schema.SelectOption{{Value: strconv.FormatInt(mai.ID, 10), Label: "Mai Pham"}})
}

//#endregion test-and-deploy/test-resources/forms-2
