package tests

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/getting-started/tutorial/admin"
)

//#region getting-started/tutorial-ship/tests-4

func TestOrderSchema(t *testing.T) {
	client := New(t)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &owner, owner.Role)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Orders(), &staff, staff.Role)
}

//#endregion getting-started/tutorial-ship/tests-4
