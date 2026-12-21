package tests

//#region test-and-deploy/test-resources/authorization-2
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOrdersByRole(t *testing.T) {
	client := tests.New(t)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &manager, models.RoleAdmin)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &staff, models.RoleStaff)
}

//#endregion test-and-deploy/test-resources/authorization-2
