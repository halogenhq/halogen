// Package tests holds the examples for docs/testing/actions-and-accounts.md.
package tests

//#region test-and-deploy/test-actions/accounts-1
import (
	"context"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffWithASecondFactorReachTheOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff), func(user *models.User) {
		user.HasEmailAuthentication = true
	})

	orders := client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &staff)
	}).Get("/admin/orders").AssertOK()
	halogentest.ReadList(t, orders)
}

//#endregion test-and-deploy/test-actions/accounts-1
