# Testing Actions & Accounts

Test what your actions change, the events they send, how users log in and what each store may see.

## Introduction

An action changes your data with one click. Test what it changes, and test who may run it. This page also covers events, notifications, logins and tenants.

This test ships an order, then checks the message and the order. After that, it tries to ship the same order again:

```go title="tests/mark_as_shipped_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffShipAPendingOrderOnce(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87101" })
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	shipped := halogentest.CallAction(browser, "/admin/orders/87101", "mark-as-shipped", nil)
	halogentest.AssertNotified(t, shipped, schema.StatusSuccess, "Order #87101 shipped.")
	stored := client.Find[models.Order](order.ID)
	if stored.Status != models.OrderStatusShipped || stored.ShippedAt == nil {
		t.Fatalf("the order is %s, shipped at %v", stored.Status, stored.ShippedAt)
	}

	halogentest.CallAction(browser, "/admin/orders/87101", "mark-as-shipped", nil).AssertForbidden()
}

```

The second request must answer `403`, because an order can't ship twice.

## Testing actions

### Checking the button

Compare a record that offers the action with one that doesn't:

```go title="tests/offers_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOnlyAnOpenOrderOffersToShip(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) { o.Number = "87001" })
	delivered := client.Create(factories.Order, func(o *models.Order) {
		o.Number, o.Status = "87002", models.OrderStatusDelivered
	})

	page := client.ActingAs(&staff).Get("/admin/orders?search=8700").AssertOK()
	halogentest.ReadList(t, page).
		AssertRecordActionVisible(pending.Number, "mark-as-shipped").
		AssertRecordActionHidden(delivered.Number, "mark-as-shipped").
		AssertRecordActionHidden(pending.Number, "delete").
		AssertBulkActionVisible("mark-selected-as-shipped")
	halogentest.AssertActionHasLabel(t, page, "mark-selected-as-shipped", "Mark as shipped")
}

```

A button may also show but be disabled. Check this with `AssertRecordActionDisabled`, which also takes the message that explains why. If the button must work, use `AssertRecordActionEnabled`. If the action is a link, check its address with `AssertRecordActionHasURL`.

Buttons in other places have their own checks:

- In the header of a resource, use `AssertHeaderActionVisible` or `AssertHeaderActionHidden`.
- In the header of a page or a dashboard, use `AssertPageActionVisible` or `AssertPageActionHidden`. To check whether the button works, use `AssertPageActionEnabled` or `AssertPageActionDisabled`.
- Above the selected rows, use `AssertBulkActionVisible` or `AssertBulkActionHidden`. For a single row, use `AssertBulkActionAllowed` or `AssertBulkActionNotAllowed`.

Check the text of any button with `AssertActionHasLabel`. To read everything about a button on a row, use `RecordActionState`.

### Running an action on many records

Select one record that the action accepts and one that it skips. Check both records, and the message that counts them:

```go title="tests/bulk_test.go"
import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestASelectionShipsItsOpenOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order)
	delivered := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	keys := []any{pending.Number, delivered.Number}
	list := halogentest.CallBulkAction(browser, "/admin/orders", "mark-selected-as-shipped", keys, nil)
	halogentest.AssertNotification(t, list, halogen.NewNotification("Mark as shipped: done for 1, skipped 1").
		Body(delivered.Number+" skipped: Only a pending or processing order ships.").
		Status(schema.StatusWarning))
	stored := client.Find[models.Order](pending.ID)
	if stored.Status != models.OrderStatusShipped {
		t.Errorf("the pending order is %s", stored.Status)
	}
	if skipped := client.Find[models.Order](delivered.ID); skipped.Status != models.OrderStatusDelivered {
		t.Errorf("the delivered order is %s", skipped.Status)
	}
}

```

### Running an action from another place

If an action runs without a record, use `CallResourceAction`. For an action in the header of a page, use `CallAction` with the page's address.

Some actions [only run on the version that the user saw](../actions/index.md). Send this version with `CallActionAsShown`. `CallAction` runs the action over any version.

### Testing an action with a form

Read what the form starts with. Then send a wrong value, and a right one after it:

```go title="tests/restock_test.go"
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestADeliveryAddsToTheStock(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withProductActions))
	admin := client.Create(factories.User)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&admin).Client.WithoutRedirects().From("/admin/products")
	record := "/admin/products/" + product.Slug

	modal := halogentest.ActionModal(t, browser, "/admin/products", "restock", product.Slug)
	if _, filled := modal.Fill["quantity"]; filled {
		t.Errorf("the modal starts with %s units", modal.Fill["quantity"])
	}

	halogentest.CallAction(browser, record, "restock", map[string]any{"quantity": 0}).
		AssertInvalid("quantity")
	halogentest.CallAction(browser, record, "restock", map[string]any{"quantity": 12}).
		AssertRedirect("/admin/products")
	if stock := client.Find[models.Product](product.ID).Stock; stock != product.Stock+12 {
		t.Errorf("the product has %d units", stock)
	}
}

```

This form starts empty, so `Fill` holds no quantity.

A form may have [a second action in its footer](../actions/modals.md). Read the form of that action with `FooterActionModal`, which takes the values of the first form. Run it with `CallFooterAction`.

### Testing an action inside a form

An action beside a field changes the open form and saves nothing. This one fills in the country of the chosen customer:

```go title="tests/form_action_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheButtonFillsTheCustomersCountry(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	mai := client.Create(factories.Customer, func(c *models.Customer) { c.Country = "Vietnam" })

	halogentest.ResourceAt("/admin/orders").
		FormAction("use-customer-country", map[string]any{"customer_id": mai.ID}).
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("shipping_country", "Vietnam")
}

```

To run it on the Edit form, add `Record` with the key. You may also check its message with `AssertNotification`, and the page that opens next with `AssertRedirect`.

If the action [asks for input](../forms/form-actions.md#asking-for-input), give it with `Input`, by field.

### Checking the result

Most actions end with a message. Use one of these checks:

- `AssertNotified` checks the status, such as success or danger, and the title.
- `AssertNotification` checks the whole message, with its text, color and buttons.
- `AssertNotNotified` checks that there is no message.
- `AssertActionHalted` checks that the action stopped with a danger message. In the browser, the form then stays open. Only a [browser test](index.md#testing-in-a-browser) can see that.

To read every message of a page, use `Toasts`. If the action sends the user to another page, check the address. A download answers `409`, with the file's address in the `X-Inertia-Location` header.

### Testing Undo

If your action [can be undone](../actions/results-and-undo.md), get the address of the button with `UndoURL`. Send a `POST` to this address as the same user, and check the record.

If the user closes the message, the action can't be undone after that. Test this with a `DELETE` to the same address.

For any other button in a message, use `ToastActionURL`. Check that a button is missing with `AssertNoToastAction`.

### Testing a queued action

A [queued action](../actions/queued-actions.md) runs later, in the background. The user gets a notification when it ends. Fake the queue, run the action, then run its jobs yourself:

```go title="tests/archive_test.go"
import (
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheQueueArchivesTheProducts(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withProductActions))
	admin := client.Create(factories.User)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&admin).From("/admin/products").Client
	queue, notifications := queuetest.New(client), notificationtest.New(client)

	halogentest.CallBulkAction(browser, "/admin/products", "archive-selected", []any{product.Slug}, nil).
		AssertProp("queuedRuns.0.label", "Archive")
	halogentest.AssertActionQueued(t, queue, "products", "archive-selected")
	halogentest.AssertBulkBatch(t, queue, 1)

	batch := halogentest.QueuedRun(t, queue, "products")
	for _, job := range batch.Jobs {
		client.Attempt(job).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "products")).AssertSucceeded()

	if status := client.Find[models.Product](product.ID).Status; status != models.ProductStatusArchived {
		t.Errorf("the product is %s", status)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, admin, func(sent schema.Notification) bool {
		return sent.Title == "Archive: done for 1"
	})
}

```

A bulk action has one job for every 100 records. It has a single job if it [changes all records or none](../actions/bulk-actions.md#changing-all-records-or-none), or takes the whole selection at once. The notification comes from the last step, after all the jobs.

For an action of a relation manager, use `QueuedRelationManagerRun`. To check a record before the last step, use `AssertQueuedOutcome`.

## Testing events

Halogen sends [events](../reference/events.md) when somebody saves a record or runs an action. This test checks who made each change, and what they changed:

```go title="tests/customers_test.go"
import (
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAMoveAndAShipmentLeaveTheirEvents(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	order := client.Create(factories.Order)
	browser := client.ActingAs(&staff).Client
	page := fmt.Sprintf("/admin/customers/%d/edit", customer.ID)
	input := halogentest.ReadFormPage(t, browser.Get(page)).Submitted()
	input["country"] = "Japan"

	events := eventtest.New(client)
	halogentest.ResourceAt("/admin/customers").Update(t, browser, customer.ID, input).AssertRedirect(page)
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		change, ok := e.Change("country")
		return e.Actor == fmt.Sprint(staff.ID) && ok && string(change.New) == `"Japan"`
	})

	halogentest.CallAction(browser.From("/admin/orders"), "/admin/orders/"+order.Number, "mark-as-shipped", nil).
		AssertRedirect("/admin/orders")
	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool {
		return e.Actor == fmt.Sprint(staff.ID) && e.Resource == "orders" && slices.ContainsFunc(e.Changes, func(change halogen.FieldChange) bool {
			return change.Field == "status" && string(change.New) == `"shipped"`
		})
	})
}

```

If the values of a save are wrong, Halogen must send no such event.

Logins send events too. This test checks a wrong password:

```go title="tests/login_test.go"
import (
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAWrongPasswordIsOnTheTrail(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	events := eventtest.New(client)
	client.PostJSON("/admin/login", map[string]any{"email": staff.Email, "password": "wrong"}).
		AssertUnprocessable()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool {
		return e.Login == staff.Email
	})
}

```

Your listeners don't run while the events are faked. To test what a listener writes, leave out the fake.

To test a listener alone, call it with an event of your own. Set the fields that it reads, such as `Resource` and `Key`.

For the [activity log](../resources/activity-log.md), use `AssertActivityLogged` or `AssertActivityNotLogged`. If the log is written in the queue, get its job with `AssertActivityQueued`.

## Testing notifications

### Checking the bell

This test checks a notification that waits [behind the bell](../panels/notifications.md):

```go title="tests/stock_test.go"

func TestTheAdminsHearOfASoldOutProduct(t *testing.T) {
	client := tests.New(t)
	notifications := notificationtest.New(client)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := admin.TellAdmins(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, owner, func(sent schema.Notification) bool {
		return strings.HasSuffix(sent.Title, "sold out")
	})
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, staff)
}

```

To check that a user received nothing, use `AssertDatabaseNotificationNotSent`.

### Checking a live message

A live message goes straight to the open page. Fake the broadcasts to catch it:

```go title="tests/stock_test.go"

func TestTheAdminsSeeAProductSellOut(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	owner := client.Create(factories.User)
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := admin.AnnounceSoldOut(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertNotificationBroadcast(t, broadcasts, owner, product.Name+" sold out")
}

```

If your lists [update themselves](../panels/realtime.md), check the message about a record with `AssertRecordBroadcast`.

### Testing comments and shared editing

The page about [collaboration](../panels/collaboration.md#testing) shows how to test a comment. These helpers cover the rest.

Write a comment with `NewMessageInput`. To answer another comment, add `ReplyTo` with its ID. To name a colleague, add `Mention`. To test somebody who may not be named, send their key with `MentionKey`.

Then send the comment, or read what others wrote:

- For a record, use `PostMessage` and `Discussion`.
- For a page, use `PostPageMessage` and `PageDiscussion`.
- For the people that a comment may name, use `MentionCandidates`.

Read the answers with `ReadDiscussionPosted`, `ReadDiscussionThread` and `ReadMentionCandidates`. If some of the people you named can't be told, the answer lists them in `unnotified`.

Next, check who hears about the comment:

- Behind the bell, use `AssertDiscussionNotified`. To check the text too, use `AssertDiscussionNotifiedWhere`.
- By email, use `AssertDiscussionMailed`.
- On the open page, use `AssertDiscussionBroadcast`.

To check that a user received nothing, use `AssertDiscussionNotNotified` and `AssertDiscussionNotMailed`. To deliver a notification that the fake caught, call `DeliverDiscussionNotification`.

To ask the assistant in the discussion, add `AsksAssistant` to the message, and [script its answer](plugins-and-apis.md#assistant). To try again where an answer failed, use `AskAgain` with the answer's ID. If you fake the queue, check it with `AssertAssistantAsked` or `AssertAssistantNotAsked`.

Several people may also write in one field. Test its shared draft like this:

- Start the draft with `StartDraft`, and read it with `CollaborationDraft` and `ReadDraft`.
- Send an edit with `SyncDraft`. Check that it reached the others with `AssertDraftSynced`, or that it didn't with `AssertDraftNotSynced`.
- After a save, the draft must point to the images that were kept. Check that the others received this change with `AssertAttachmentsSettled`. It doesn't look at the files, so also check that each image is on its disk.

## Testing accounts

### Testing a guest

The panel sends a guest to the login page:

```go title="tests/guests_test.go"
import (
	"testing"

	"shop/tests"
)

func TestAGuestIsSentToTheLogin(t *testing.T) {
	tests.New(t).WithoutRedirects().Get("/admin/orders").AssertRedirect("/admin/login")
}

```

### Skipping the second step

If a user logs in with [a second step](../users/multi-factor-authentication.md), your test may start after this step:

```go title="tests/orders_test.go"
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

```

### Answering the second step

To test the second step itself, log in with the password first. Keep the cookies for the next request. This user receives a code by email:

```go title="tests/login_test.go"
import (
	"context"
	"testing"

	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnEmailedCodeLogsTheAdminIn(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	olivia := client.Create(factories.User, func(user *models.User) { user.HasEmailAuthentication = true })
	const challenge = "/admin/multi-factor-authentication/challenge"

	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": olivia.Email, "password": "password",
	}).AssertRedirect(challenge)
	// The challenge mails the code as it opens.
	browser.Get(challenge).AssertOK()
	browser.PostJSON(challenge, map[string]string{
		"provider": "email", "code": halogentest.EmailAuthenticationCode(t, emails, &olivia),
	}).AssertRedirect("/admin")
	browser.Get("/admin/orders").AssertOK()

	// Requests sent as a user skip the login, so they say the challenge passed.
	client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &olivia)
	}).Get("/admin/orders").AssertOK()
}

```

If the code comes from an app, get it with `AppAuthenticationCode`. A recovery code goes in `recovery_code` instead of `code`. A wrong code answers `422`, and the user may try again.

If you wrote a second step of your own, you may use a fake in its place. Create it with `NewFakeMultiFactorAuthenticationProvider` and an ID such as `sms`, then add it to the panel of your test:

- The fake accepts the code `123456`. To use another code, set it with `Code`.
- It asks only the users that you pass to `Enable`.
- After the login, check that a code was sent with `AssertPreparedFor`. After the right code, use `AssertVerifiedFor`.
- If no code must be sent, such as after a wrong password, use `AssertNothingPrepared`.

### Logging in with a passkey

A fake passkey takes the place of the user's device. This user adds the passkey on the profile page, then logs in with it:

```go title="tests/passkeys_test.go"
import (
	"context"
	"encoding/json/jsontext"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAPasskeyAddedOnTheProfileAnswersTheNextChallenge(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	laptop := halogentest.NewFakeAuthenticator()
	const factors = "/admin/multi-factor-authentication"

	browser := halogentest.WithPasswordConfirmed(client.NewBrowser(), &staff).WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &staff)
	}).From("/admin/profile").WithoutRedirects()
	options := browser.GetJSON(factors + "/passkeys/create").AssertOK().JSON[jsontext.Value]()
	browser.PostJSON(factors+"/passkeys", map[string]string{
		"name": "Work laptop", "credential": laptop.Create(t, client.Context(), options),
	}).AssertRedirect("/admin/profile")

	login := client.Client.NewBrowser().WithoutRedirects()
	login.PostJSON("/admin/login", map[string]string{"email": staff.Email, "password": "password"}).AssertRedirect(factors + "/challenge")
	asked := login.Get(factors + "/challenge?provider=passkey").AssertOK().Prop[jsontext.Value]("passkeyOptions")
	login.PostJSON(factors+"/challenge", map[string]string{
		"provider": "passkey", "code": laptop.Get(t, client.Context(), asked, 1),
	}).AssertRedirect("/admin")
}

```

The number counts how often the passkey was used, so raise it with each login. The fake answers for the address in `APP_URL`. If a user adds a second passkey, give it an ID of its own with `NewFakeAuthenticatorWithID`.

### Confirming a password

Some pages [ask for the password again](../users/profile.md). Until the user gives it, the server refuses the action: it sends a visit to the password page with `303`, and answers `423` to a request that asks for JSON. This test gives the password. The answer is `201` for a JSON request, as the dialog over an action sends, and a redirect for a form:

```go title="tests/password_test.go"
import (
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestConfirmPassword(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	user := client.Create(factories.User)
	browser := client.ActingAs(&user).Client
	halogentest.ConfirmPassword(browser, "/admin", "wrong").AssertUnprocessable().AssertInvalid("password")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.PasswordConfirmationFailed) bool {
		return e.Actor == user.AuthIdentifier()
	})
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertCreated()
	halogentest.AssertSecurityEvent(t, events, func(e accounts.PasswordConfirmed) bool {
		return e.Actor == user.AuthIdentifier()
	})
}

```

To start a test after this step, use `WithPasswordConfirmed`.

### Changing an email address

If a user changes their address, the change waits until they open a link. The old address receives another link, which takes the change back. This test opens both links:

```go title="tests/profile_test.go"

// withEmailChange serves a panel whose profile confirms a changed address. A
// test of your own panel calls tests.New(t) alone.
func withEmailChange(_ testing.TB, options *laravel.Options) {
	options.Packages = []laravel.Package{profile.Panel()}
}

func TestTheOldAddressTakesTheChangeBack(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withEmailChange))
	emails, events := mailtest.New(client), eventtest.New(client)
	const old, next = "admin@example.com", "olivia@shop.test"
	const page = "/admin/profile"
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{"email": old, "password": "password"}).
		AssertRedirect("/admin")
	browser.From(page).PatchJSON(page, map[string]string{
		"name": "Olivia Martin", "email": next, "current_password": "password",
	}).AssertRedirect(page)
	browser.Get(page).AssertOK().AssertProp("record.email", old)

	verify, revert := halogentest.EmailChangeLinks(t, emails, old, next)
	browser.Get(verify).AssertRedirect("/admin")
	browser.Get(page).AssertOK().AssertProp("record.email", next)

	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.EmailChangeReverted) bool {
		return e.Actor == "1"
	})
}

```

To confirm the address of somebody who just registered, use `VerificationLink`.

### Deleting an account and revoking tokens

A profile may let users [delete their account](../users/profile.md#delete-the-account) or manage their [access tokens](../ai-and-api/access-tokens.md).

Read the tokens and apps on the page with `ReadAIAccess`. The section that deletes the account is in `accountDeletion`, which you may read with `AssertProp`.

### Acting as another user

An admin may [act as another user](../users/impersonation.md). Test that the admin can stop, and that the event names both people:

```go title="tests/team_test.go"
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"shop/tests"
)

func TestAdminReturnsFromStaffAccount(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": "admin@example.com", "password": "password",
	}).AssertRedirect("/admin")

	browser.PostJSON("/admin/team/1/actions/impersonate", map[string]any{}).AssertForbidden()
	run := browser.WithHeader("X-Inertia", "true").
		PostJSON("/admin/team/2/actions/impersonate", map[string]any{})
	browser.Get(halogentest.ImpersonationURL(t, run)).AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.ImpersonationStarted) bool {
		return e.Actor == "1" && e.Impersonated == "2"
	})
	halogentest.AssertImpersonating(t, browser.Get("/admin").AssertOK(),
		"Sam Rivera", "http://example.com/admin/impersonation")
	browser.Get("/admin/team").AssertForbidden()

	browser.Delete("/admin/impersonation").AssertRedirect("/admin")
	restored := browser.Get("/admin/team").AssertOK().AssertProp("auth.user.name", "Olivia Martin")
	halogentest.AssertNotImpersonating(t, restored)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.ImpersonationStopped) bool {
		return e.Actor == "1" && e.Impersonated == "2"
	})
}

```

To begin a test as the other user, use `ImpersonatedBy`.

## Testing tenants

If your panel has [tenants](../users/tenancy.md), check that one store never reaches the records of another. Give this helper a user of one store, and an order of another store:

```go title="tests/tenancy.go"
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/models"
)

// AssertOrdersStayInTheirStore asserts that user, a member of own, reaches
// nothing of foreignOrder, an order of another store, in the shops panel.
func AssertOrdersStayInTheirStore[T any](t testing.TB, client *laraveltest.Client, user *models.User, own *T, foreignOrder *models.Order) {
	t.Helper()
	halogentest.AssertTenantIsolation(t, client, "shops", admin.Orders(), user, own, foreignOrder)
}

```

The helper opens the list and the pages of the order. It tries to save, delete, upload and export the order, and searches the panel for it. It also looks for the order in relation managers and in the choices of selects. After that, the order must be as it was.

It doesn't run your own actions, change a cell of the list or reorder it. Test each of these with an order of another store.

If the records come from a [store that you wrote](../resources/custom-data-sources.md), use `AssertStoreTenantIsolation`. It takes a `StoredRecords`, a type that you write with two methods. `Stored` returns a record by its key, and `StoredCount` returns how many records there are. Both must read the records of every tenant.

Then test a save with `AssertTenantOwns`. Give it two kinds of forms:

- One form that names the other store as the owner. The record must still belong to the user's store.
- One form for each related record of the other store that somebody might choose. The panel must refuse the form and save nothing.

To run your own query as a store, use `InTenant`. A queued job must also run in the store that queued it, so test one.

If a store [has to pay](../users/tenant-domains-and-billing.md) first, the panel sends the browser to the billing page with `303`. A request that asks for JSON gets `402`.

## Available methods

| Option | Method | Does |
|---|---|---|
| Record action | `CallAction`, `CallActionAsShown` | Run an action on a record. |
| Bulk action | `CallBulkAction` | Run an action on many records. |
| Other places | `CallResourceAction` | Run an action without a record. |
| Form of an action | `ActionModal`, `FooterActionModal`, `CallFooterAction` | Read an action's form, or run the one in its footer. |
| Action in a form | `FormAction` | Run an action beside a field. |
| Button on a row | `AssertRecordActionVisible`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionDisabled`, `AssertRecordActionHasURL`, `RecordActionState` | Check a button on a record. |
| Button above rows | `AssertBulkActionVisible`, `AssertBulkActionHidden`, `AssertBulkActionAllowed`, `AssertBulkActionNotAllowed` | Check a bulk action. |
| Button in a header | `AssertHeaderActionVisible`, `AssertHeaderActionHidden`, `AssertPageActionVisible`, `AssertPageActionHidden`, `AssertPageActionEnabled`, `AssertPageActionDisabled` | Check a button in a header. |
| Look of a button | `AssertActionHasLabel` | Check the label or the color. |
| Message | `AssertNotified`, `AssertNotification`, `AssertNotNotified`, `Toasts` | Check the message after a request. |
| Stopped action | `AssertActionHalted` | Check that the action stopped. |
| Undo | `UndoURL`, `ToastActionURL`, `AssertNoToastAction` | Test the buttons in a message. |
| Queued action | `AssertActionQueued`, `AssertBulkBatch`, `QueuedRun`, `QueuedRelationManagerRun`, `QueuedRunFinish`, `RunBatchFinally`, `AssertQueuedOutcome` | Run an action's jobs in the test. |
| Events | `AssertWriteEvent`, `AssertActionEvent`, `AssertSecurityEvent` | Check an event. |
| Activity log | `AssertActivityLogged`, `AssertActivityNotLogged`, `AssertActivityQueued` | Check the log of a record. |
| Bell | `AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent` | Check a stored notification. |
| Live message | `AssertNotificationBroadcast`, `AssertRecordBroadcast` | Check a broadcast. |
| Write a comment | `NewMessageInput`, `ReplyTo`, `Mention`, `MentionKey` | Build a comment. |
| Send and read comments | `PostMessage`, `Discussion`, `PostPageMessage`, `PageDiscussion`, `MentionCandidates`, `ReadDiscussionPosted`, `ReadDiscussionThread`, `ReadMentionCandidates` | Use the discussion of a record or a page. |
| Who hears of a comment | `AssertDiscussionNotified`, `AssertDiscussionNotifiedWhere`, `AssertDiscussionNotNotified`, `AssertDiscussionMailed`, `AssertDiscussionNotMailed`, `AssertDiscussionBroadcast`, `DeliverDiscussionNotification` | Check who is told, and how. |
| Ask the assistant in a discussion | `AsksAssistant`, `AskAgain`, `AssertAssistantAsked`, `AssertAssistantNotAsked` | Ask, try again, and check what was queued. |
| Shared editing | `StartDraft`, `CollaborationDraft`, `ReadDraft`, `SyncDraft`, `AssertDraftSynced`, `AssertDraftNotSynced`, `AssertAttachmentsSettled` | Test a draft that several people write. |
| Second step | `WithMultiFactorChallengePassed`, `AppAuthenticationCode`, `EmailAuthenticationCode`, `NewFakeMultiFactorAuthenticationProvider` | Skip or answer the second step. |
| Fake second step | `Code`, `Enable`, `AssertPreparedFor`, `AssertVerifiedFor`, `AssertNothingPrepared` | Set up the fake, and check what it was asked. |
| Passkey | `NewFakeAuthenticator`, `NewFakeAuthenticatorWithID` | Stand in for a passkey. |
| Password | `WithPasswordConfirmed`, `ConfirmPassword` | Skip or answer the password question. |
| Email links | `EmailChangeLinks`, `VerificationLink` | Read a link from an email. |
| Parts of a profile | `ReadAIAccess` | Read the account and token sections of a page. |
| Acting as a user | `ImpersonatedBy`, `ImpersonationURL`, `AssertImpersonating`, `AssertNotImpersonating` | Test an admin who acts as another user. |
| Tenants | `AssertTenantIsolation`, `AssertStoreTenantIsolation`, `AssertTenantOwns`, `InTenant` | Keep the stores apart. |
