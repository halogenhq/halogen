package tests

//#region tutorial/tests/4
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/tutorial/admin"
)

func TestOrderSchema(t *testing.T) {
	client := New(t)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &owner, owner.Role)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &staff, staff.Role)
}

//#endregion tutorial/tests/4
