# Testing Plugins & APIs

Test a plugin, the MCP server and the HTTP API, and script what the assistant's model answers.

## Introduction

A plugin, a script and an AI client each reach your panel in their own way. Halogen has helpers for all three, so your tests need no browser and no real AI model.

For a plugin, start with one check. It tells you whether the plugin fits the panel:

```go title="tests/stock_alerts_test.go"
import (
	"os"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin/plugins"
	"shop/policies"
)

func TestStockAlertsConformsAsThePluginComes(t *testing.T) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(plugins.New())

	halogentest.AssertPluginConforms(t, panel, "stock-alerts", os.DirFS("../../../../resources/js/halogen"))
}

```

The helper starts a panel with the plugin, and checks that the plugin's files were built for your version of Halogen. It also compares the values of the plugin's components with their schema files.

The last value is the directory of these schema files. If a component has no file there, the test fails.

## Testing a plugin

### Using a panel of your own

A plugin may need a panel with certain settings or tenants. Build that panel in the test:

```go title="tests/suppliers_test.go"

func TestTheBannerConformsInTheSuppliersPanel(t *testing.T) {
	panel := halogen.NewPanel("suppliers", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(maintenancebanner.New[models.User]())

	halogentest.AssertPluginConforms(t, panel, "maintenance-banner", os.DirFS("../../../../resources/js/halogen"))
}

```

### Testing a plugin without an application

If a plugin has [its own repository](../plugins/publish-a-plugin.md), there is no application around it. Build a small one in the test:

```go title="maintenance_banner_test.go"

// user is the tests' user, whom the panel lets in.
type user struct {
	ID int64
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// newApp returns an application with a panel that lists the banner, on
// SQLite in memory or on the database that DATABASE_URL names.
func newApp(t testing.TB, with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	panel := halogen.NewPanel("admin", everyone).
		Renderer(react.New()).
		Plugins(maintenancebanner.New[user]())
	with = append([]laraveltest.Option{
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	}, with...)

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel},
	}, with...)
}

func TestTheBannersPanelOpens(t *testing.T) {
	newApp(t).ActingAs(&user{ID: 1}).Get("/admin").AssertOK()
}

func TestTheBannerReadsItsMessage(t *testing.T) {
	client := newApp(t, laraveltest.Env(map[string]string{"MAINTENANCE_BANNER_MESSAGE": "Back at 9:00."}))
	if message := laravel.ServicesOf[*maintenancebanner.Config](client.Context()).Message; message != "Back at 9:00." {
		t.Errorf("the banner reads %q", message)
	}
}

```

If your plugin sends notifications to the bell, add `FixtureNotifications()` to the panel and `FixtureMigrations` to your migrations.

### Testing a component

Each [custom component](../customization/custom-components.md) has a schema file, which describes the values that it receives. This test compares the values with the file:

```go title="tests/components_test.go"
import (
	"os"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
)

func TestTheStockStepperReceivesWhatItsSchemaDescribes(t *testing.T) {
	schema, err := os.ReadFile("../../../../resources/js/halogen/stock-stepper.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	client := start(t)
	admin := client.Create(factories.User)

	page := client.ActingAs(&admin).Get("/admin/products/aria-wireless-headphones/edit").AssertOK()
	halogentest.AssertCustomProps(t, "StockStepper", schema, page.Prop[any]("resource"), page.Prop[any]("panel"))
}

```

This check doesn't cover a value that you compute on each request. To check such a value, open the page that shows the component.

### Testing records of your own

A resource may read its records from [a store that you write](../resources/custom-data-sources.md). Shop has one for the rates of its carriers. In the test, describe what the store holds:

```go title="tests/rate_cards_test.go"
import (
	"halogenhq.dev/halogen/halogentest"

	"shop/models"
)

// RateCard is a carrier's service and the zone it ships to, which the
// shipping service keeps.
type RateCard struct {
	Service string `json:"service"`
	Zone    string `json:"zone"`
}

func fixtures(admin *models.User) *halogentest.StoreFixtures[RateCard, models.User] {
	return halogentest.NewStoreFixtures(admin, func(c *RateCard) *string { return &c.Service },
		"dhl-express", "ups-ground", "usps-priority").
		Search("ground", "ups-ground").
		Sort(func(c *RateCard) *string { return &c.Zone }).
		Outside("fedex-freight")
}

```

Pass this description to `AssertStoreConforms`. The helper lists, searches and sorts the records, and checks each answer. The `outside` key belongs to a record that this user must never see.

If your store also saves records, describe the values to save with `Create` and `Update`. If its records have versions, the helper also checks that the store refuses a stale save.

### Testing a renderer, a theme or icons

If you wrote a renderer, check the files that it ships:

```go title="tests/renderer_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
)

func TestTheRendererKeepsTheContract(t *testing.T) {
	halogentest.AssertRendererConforms(t, react.New())
}

```

This check doesn't draw anything. The [renderer contract](../shared/renderer-contract.md) says how to test what the renderer shows.

For a [theme](../customization/themes.md#testing-the-theme), use `AssertThemeConforms`. For a set of icons, use `AssertIconSetConforms`.

### Replacing a service

A plugin may bring a service that Halogen calls. In a test, you may use a fake instead. Add the fake to the panel of your test. If your test draws no page, you may also use `NewFixtureRenderer` as the renderer of the panel.

**A search of your own.** Create the fake with an ID and a label, as in `NewFakeGlobalSearchProvider[models.User]("help", "Help")`. Then:

- Add what every search finds with `Result`, which takes a title and an address.
- Search the panel, and check the titles with `AssertGlobalSearchProviderResults`.
- Check what the user searched for with `AssertSearched`, or that they searched for nothing with `AssertNothingSearched`. To read every search, use `Searches`.

**The store of translated values.** Create the fake with `NewFakeTranslations()`, and name the translated columns with `Translates`. If a value is missing in one language, `Fallback` names the language to show instead.

**The company login of an AI client.** Create it with `NewFakeIdentityProvider`, the address of the company login and the ID of its key. Then:

1. Fake Laravel's HTTP client, and answer the address of the company's keys with `JWKSet`.
2. Sign the user's details with `IDJAG`, and send the result to the panel as the client would.

## Testing the MCP server

### Reading with a token

An AI client may do only what its [access token](../ai-and-api/access-tokens.md) allows. This test creates a token that reads orders, then checks which tools the client gets:

```go title="tests/mcp_test.go"
import (
	"testing"
	"time"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffListTheOrdersWithAReadToken(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withMCP))
	staff := client.Create(factories.User.State(factories.Staff))
	token := halogentest.CreateAccessToken(t, client, "admin", &staff, ai.TokenOptions{
		Grant:     ai.NewGrant(ai.ScopeRead).Only("orders"),
		ExpiresIn: 30 * 24 * time.Hour,
	})

	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &staff).Token(token)
	mcp.Tools().
		AssertListed("describe-resources", "list-records").
		AssertNotListed("update-record", "run-action")
	mcp.Tool("list-records", map[string]any{"resource": "orders"}).
		AssertOK().
		AssertStructured(map[string]any{"resource": "orders"})
}

```

You may leave out the token. The helper then creates one with the `Scopes`, `Only` and `OnlyTenants` that you set on it. If you create a token yourself, its name is "Test token" unless you set its `Name`.

To read the names of all the tools, use `Names` on the list. The `Definition` of a tool holds the values that it takes and returns. To read a tool's answer, use `Structured` for its data and `Text` for the text that the model reads.

Text that a customer wrote may try to give orders to the AI model, so Halogen marks it as untrusted. Check the mark with `AssertUntrusted`.

### Confirming a change

The server asks the user before it deletes a record. Say no first, then yes, then send the same yes again:

```go title="tests/confirmation_test.go"
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestDeletingAnOrderAsksTheAdminFirst(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withMCP))
	admin := client.Create(factories.User)
	order := client.Create(factories.Order)
	mcp := halogentest.NewMCP(t, client, "admin", "/admin/mcp", &admin).
		Scopes(ai.ScopeRead, ai.ScopeDelete)
	arguments := map[string]any{"resource": "orders", "key": order.Number}

	asked := mcp.Tool("delete-record", arguments)
	asked.AssertInputRequired()
	mcp.Decline(asked).AssertToolError("cancelled")
	client.AssertModelExists(&order)

	asked = mcp.Tool("delete-record", arguments)
	mcp.Accept(asked).AssertOK()
	client.AssertModelMissing(&order)
	mcp.Accept(asked).AssertToolError("invalid_confirmation")
}

```

The second yes must fail, because each confirmation works once.

Some clients can't ask their user. Set what the client can do with `Capabilities`, and check that the server answers `confirmation_unavailable`. If the client opens a page instead, check the address with `AssertInputRequiredAt`.

For any other reply, use `Cancel` or `Answer`. Each question carries a state, which the client sends back with its reply. To test a state that somebody changed, read it with `RequestState`.

### Checking errors and long work

The server reports a failure in one of three places:

- If the token is wrong, the answer has the HTTP status of an error.
- If the request is wrong, the answer has an error code. Check it with `AssertErrorCode`.
- If a tool can't do its work, it answers with an error of its own. Check it with `AssertToolError`.

If a tool runs in the queue, it answers with a task. Get the ID of the task with `AssertTaskStarted`. Then follow the task with `Task`, and stop it with `CancelTask`.

To send any other request, use `Call`, and read its answer with `Result`. To change a header, use `WithHeader`. To read what the server offers, use `Discover`.

## Testing the HTTP API

### Reading and saving

Your panel must serve [the API](../ai-and-api/http-api.md) first. Each record comes with a tag, which you send back when you save:

```go title="tests/api_test.go"
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAScriptCorrectsTheNotesOfTheOrderItRead(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAPI))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87263" })
	api := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Scopes(ai.ScopeRead, ai.ScopeWrite)

	etag := api.Get("orders", "87263").AssertOK().Header.Get("ETag")
	api.WithHeader("If-Match", etag).
		Patch("orders", "87263", map[string]any{"notes": "Leave at the door"}).
		AssertOK()
	if notes := client.Find[models.Order](order.ID).Notes; notes == nil || *notes != "Leave at the door" {
		t.Errorf("the order's notes are %v", notes)
	}
}

```

### Checking what fails

By default, the API refuses a save without the tag, a save with a wrong value and a save with an old tag. Check that none of them changes the record:

```go title="tests/problems_test.go"
halogentest.AssertPreconditionRequired(t,
	api.Patch("orders", "87263", map[string]any{"notes": "Leave at the door"}))

read := api.WithHeader("If-Match", etag)
halogentest.AssertProblem(t,
	read.Patch("orders", "87263", map[string]any{"shipping_country": ""}),
	http.StatusUnprocessableEntity, "/shipping_country")

read.Patch("orders", "87263", map[string]any{"notes": "Leave at the door"}).AssertOK()
halogentest.AssertPreconditionFailed(t,
	read.Patch("orders", "87263", map[string]any{"notes": "Call first"}))

stored := client.Find[models.Order](order.ID)
if stored.Notes == nil || *stored.Notes != "Leave at the door" {
	t.Errorf("the order's notes are %v", stored.Notes)
}
if stored.ShippingCountry != order.ShippingCountry {
	t.Errorf("the order ships to %s", stored.ShippingCountry)
}
```

The API answers these with `428`, `422` and `412`. If the resource uses `WithoutVersionCheck`, it doesn't compare the tag, so the first and the last save go through.

### Running an action

A client needs the scope for actions. Try the action without this scope first. Then run it, and compare the records that changed with the ones that you asked for:

```go title="tests/problems_test.go"
selection := map[string]any{
	"selection": map[string]any{"all": true, "tab": "processing", "search": "8727", "except": []string{"87270"}},
}
reader := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff)
halogentest.AssertProblemStatus(t, reader.Action[admin.MarkSelectedAsShipped](selection), http.StatusForbidden)

api := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Scopes(ai.ScopeRead, ai.ScopeActions)
response := api.Action[admin.MarkSelectedAsShipped](selection).AssertOK()
shipped := response.JSON[struct {
	Records []struct {
		Key     string `json:"key"`
		Outcome string `json:"outcome"`
	} `json:"records"`
}]().Records
if len(shipped) != 1 || shipped[0].Key != "87271" || shipped[0].Outcome != "succeeded" {
	t.Errorf("the run ships %+v", shipped)
}
```

You may also limit a client to some resources or stores with `Only` and `OnlyTenants`. Any other record must answer `404`.

If an action runs in the queue, the API answers `202`. Check this with `AssertRunQueued`. Then pass the `Location` header to `Run` to read the progress.

To see the progress change, start the test's client with `laraveltest.Queue("database")`. Then call `client.Command("queue:work --stop-when-empty")`, and read the progress again.

### Sending other requests

Create a record with `Post`, delete one with `Delete` and list them with `Index`. Use `Search` to find records, and `OpenAPI` to fetch the description of the API.

For anything else, use `Request`. Add a header with `WithHeader`. If you created a token yourself, send it with `Token`.

## Testing the assistant

### Scripting the answers

A fake model answers what you write, so your tests need no key and no network. Install it with `FakeAssistant` before you create the assistant, or the test may call the real model. This test writes two answers, and checks what the model received:

```go title="tests/answer_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheAssistantAnswersFromTheOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	client.Create(factories.Order, func(o *models.Order) {
		o.Number = "87201"
		o.Notes = new("Leave it with the neighbour at 12.")
	})
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("list-records", map[string]any{"resource": "orders", "search": "87201"}),
		halogentest.TextReply("Order #87201 waits to ship."),
	)

	halogentest.NewAssistant(t, client, "/admin", &staff).
		Send("Which orders wait to ship?").
		AssertStatus(schema.MessageStatusCompleted).
		AssertToolCalled("list-records").
		AssertNothingProposed().
		AssertText("Order #87201 waits to ship.")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "87201")
	})
	provider.AssertNotPrompted("Leave it with the neighbour")
}

```

The last line matters most. The AI may not read the notes of an order, so the model must never receive them. To read everything that the model received, use `Sent`.

If the model asks for an answer that you didn't write, the test fails.

A model may also use several tools at once, or write some text first. Script this with `CallsReply` and `StepReply`.

### Approving a change

The assistant asks the user before it changes a record. Check that the record is still the same, then approve the change:

```go title="tests/approval_test.go"
import (
	"net/http"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnOrderShipsOnceTheStaffMemberApproves(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87202" })
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "orders", "action": "mark-as-shipped", "keys": []string{"87202"}}),
		halogentest.TextReply("Order #87202 is with the carrier."),
	)
	assistant := halogentest.NewAssistant(t, client, "/admin", &staff)

	asked := assistant.Send("Ship order 87202").
		AssertStatus(schema.MessageStatusAwaitingApproval).
		AssertProposed("run-action", "87202")
	status := func() models.OrderStatus {
		t.Helper()
		found, err := model.Find[models.Order](client.Context(), order.ID)
		if err != nil {
			t.Fatal(err)
		}
		return found.Status
	}
	if got := status(); got != models.OrderStatusPending {
		t.Errorf("the order is %s before the approval", got)
	}

	assistant.Approve(asked).
		AssertStatus(schema.MessageStatusCompleted).
		AssertText("Order #87202 is with the carrier.")
	if got := status(); got != models.OrderStatusShipped {
		t.Errorf("the order is %s after the approval", got)
	}
	assistant.Approve(asked).AssertHTTPStatus(http.StatusConflict)
}

```

The second approval must answer `409`, so the order ships only once.

### Declining a change

If the user says no, the record stays as it is, and the model receives the reason:

```go title="tests/decline_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestADeclinedDeleteLeavesTheOrder(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87203" })
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "orders", "key": "87203"}),
		halogentest.TextReply("I left order #87203 as it is."),
	)
	conversation := halogentest.NewAssistant(t, client, "/admin", &admin)

	asked := conversation.Send("Delete order 87203")
	conversation.Decline(asked, "The customer paid for it.").
		AssertStatus(schema.MessageStatusCompleted).
		AssertText("I left order #87203 as it is.")
	client.AssertModelExists(&order)
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "The customer paid for it.")
	})
}

```

### Sharing the open page

A user may share what they look at with the assistant. This test shares an order, and checks that its notes stay private:

```go title="tests/shared_context_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheAssistantReadsTheOrderThatThePageShares(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	client.Create(factories.Order, func(o *models.Order) {
		o.Number = "87204"
		o.Notes = new("Gift for Ethan, no invoice in the box.")
	})
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("It goes out today."),
	)

	halogentest.NewAssistant(t, client, "/admin", &staff).
		ShareRecord("orders", "87204").
		Send("When does this one ship?").
		AssertToolCalled("get-shared-context").
		AssertText("It goes out today.")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "87204")
	})
	provider.AssertNotPrompted("no invoice in the box")
}

```

You may also share a list, the selected rows or an open form with `ShareList`, `ShareSelection` and `ShareForm`. If the record is under a parent, build what you share yourself and pass it to `Share`.

### Testing limits and failures

By default, a user may send ten messages a minute. The first of these tests sends one message more. In the second test, the model fails:

```go title="tests/limits_test.go"
import (
	"net/http"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestTheEleventhMessageInAMinuteWaits(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	replies := make([]halogentest.Reply, 10)
	for i := range replies {
		replies[i] = halogentest.TextReply("Noted.")
	}
	halogentest.FakeAssistant(t, client).Script(replies...)
	assistant := halogentest.NewAssistant(t, client, "/admin", &staff)
	for range 10 {
		assistant.Send("Note it").AssertStatus(schema.MessageStatusCompleted)
	}

	limited := assistant.RequestTo(http.MethodPost, "", map[string]any{"text": "And this"})
	limited.AssertStatus(http.StatusTooManyRequests)
	if limited.Header.Get("Retry-After") == "" {
		t.Error("the refusal says nothing of when to send again")
	}
}

func TestAProviderOutageFailsTheAnswer(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	halogentest.FakeAssistant(t, client).Script(halogentest.FailureReply("The provider is overloaded."))

	halogentest.NewAssistant(t, client, "/admin", &staff).
		Send("Which orders wait to ship?").
		AssertStatus(schema.MessageStatusFailed)
}

```

Some other cases have a helper too:

- To refuse with an HTTP status, use `RefusalReply`.
- To set the tokens that count for the user's budget, use `Usage`.
- To keep an answer open, use `Held`. Then stop it with `Stop`, or let it go on with `Release`.
- To run code while the model answers, such as a delete, use `During`. To have the model run out of tokens in the middle, use `CutShort`.
- To read an answer that goes on after a lost connection, use `Follow`.
- To check the message of a failed answer, use `AssertFailed`.
- To make the assistant wait for the provider, use `Waited`. Check the seconds with `AssertWaited`.
- To read the saved messages, use `Show`. To send any other request, use `RequestTo`.
- To continue an older conversation, pass its ID to `InConversation`. The ID of the current one is in `Conversation`.

You may also read an answer yourself. Its text is in `Text`, and the changes that wait for the user are in `Waiting`. The whole message is in `Message`.

### Testing a screen

The assistant may answer with [a screen](../ai-and-api/assistant-screens.md) instead of text. You may test a screen without a model. Pass it to `ResolveScreen` with a user, and check that this user may see it with `AssertResolved`. If the screen names a value that the user may not read, check the refusal with `AssertFault`, which takes the place and the message. To check what the screen shows, use `AssertScreen`.

## Available methods

| Option | Method | Does |
|---|---|---|
| Plugin | `AssertPluginConforms` | Check a plugin. |
| Small application | `FixtureNotifications`, `FixtureMigrations` | Test a plugin on its own. |
| Component | `AssertCustomProps` | Check the values of a component. |
| Record store | `NewStoreFixtures`, `AssertStoreConforms` | Check a store of records. |
| Look | `AssertRendererConforms`, `AssertThemeConforms`, `AssertIconSetConforms`, `NewFixtureRenderer` | Check a renderer, a theme or icons. |
| Fake search | `NewFakeGlobalSearchProvider`, `Result`, `Searches`, `AssertSearched`, `AssertNothingSearched`, `AssertGlobalSearchProviderResults` | Stand in for a search of your own. |
| Fake translations | `NewFakeTranslations`, `Translates`, `Fallback` | Stand in for the store of translated values. |
| Fake company login | `NewFakeIdentityProvider`, `JWKSet`, `IDJAG` | Stand in for a company login. |
| Access token | `CreateAccessToken` | Create a token. |
| Rights | `Scopes`, `Only`, `OnlyTenants`, `Token` | Limit what a client may do. |
| MCP client | `NewMCP`, `Tools`, `Tool`, `Call`, `Discover`, `Capabilities`, `WithHeader` | Send a request to the MCP server. |
| MCP confirmation | `Accept`, `Decline`, `Cancel`, `Answer` | Answer the question of a tool. |
| MCP answer | `Names`, `Definition`, `Result`, `Structured`, `Text`, `RequestState` | Read an answer yourself. |
| MCP task | `Task`, `CancelTask`, `AssertTaskStarted` | Follow work in the queue. |
| MCP checks | `AssertListed`, `AssertNotListed`, `AssertOK`, `AssertStructured`, `AssertUntrusted`, `AssertInputRequired`, `AssertInputRequiredAt`, `AssertErrorCode`, `AssertToolError` | Check an answer of the MCP server. |
| API client | `NewAPI`, `Index`, `Get`, `Post`, `Patch`, `Delete`, `Action`, `Search`, `OpenAPI`, `Run`, `Request`, `WithHeader` | Send a request to the API. |
| API checks | `AssertProblem`, `AssertProblemStatus`, `AssertPreconditionRequired`, `AssertPreconditionFailed`, `AssertRunQueued` | Check an answer of the API. |
| Model | `FakeAssistant`, `Script`, `Release`, `Sent`, `AssertSent`, `AssertNotPrompted` | Stand in for the AI model. |
| Reply | `TextReply`, `CallReply`, `CallsReply`, `StepReply`, `FailureReply`, `RefusalReply` | Write what the model answers. |
| Slow or counted reply | `Held`, `Waited`, `Usage` | Hold a reply, or count its tokens. |
| Conversation | `NewAssistant`, `Send`, `Approve`, `Decline`, `Stop`, `Follow`, `Show`, `Conversation`, `InConversation`, `RequestTo` | Talk to the assistant. |
| Shared page | `ShareRecord`, `ShareList`, `ShareSelection`, `ShareForm`, `Share` | Share what the user looks at. |
| Answer | `AssertStatus`, `AssertText`, `AssertToolCalled`, `AssertToolError`, `AssertProposed`, `AssertNothingProposed`, `AssertFailed`, `AssertWaited`, `AssertHTTPStatus` | Check an answer of the assistant. |
| Read an answer | `Text`, `Waiting` | Read an answer of the assistant yourself. |
| Screen | `ResolveScreen`, `AssertResolved`, `AssertFault`, `AssertScreen` | Check a screen that the assistant draws. |
