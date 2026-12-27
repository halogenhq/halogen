package tests

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/panels/collaboration/discussions/admin"
	asked "shop/docs/panels/collaboration/discussions/assistant"
	"shop/docs/panels/collaboration/discussions/migrations"
	"shop/models"
	"shop/tests"
)

// startWithAssistant returns Shop with a panel whose assistant answers in the
// orders' discussions.
func startWithAssistant(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Migrations = append(o.Migrations, migrations.All...)
		o.Packages = []laravel.Package{shop.ForProducts(admin.Panel()).
			Conversations(shop.Conversations).
			Assistant(assistant.New()).
			Resources(asked.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())}
	}))
}

//#region panels/collaboration/assistant-test

func TestTheAssistantAnswersUnderTheOrder(t *testing.T) {
	client := startWithAssistant(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order, err := model.Query[models.Order]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	provider := halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("It waits for the refund."))
	browser := provider.On(client.ActingAs(&staff).Client)

	question := halogentest.NewMessageInput("@Assistant, why is it late?").AsksAssistant()
	halogentest.PostMessage(browser, "/admin/orders/"+order.Number, question).AssertCreated()

	thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(browser, "/admin/orders/"+order.Number).AssertOK())
	if answer := thread.Messages[1].Body; answer == nil || !strings.Contains(*answer, "It waits for the refund.") {
		t.Errorf("the assistant answered %v", answer)
	}
	provider.AssertNotPrompted(order.Number)
}

//#endregion panels/collaboration/assistant-test
