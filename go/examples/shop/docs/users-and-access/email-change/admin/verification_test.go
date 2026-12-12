package admin

import (
	"testing"
	"time"

	"go.laravel.com/eventtest"
	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/halogentest"

	"shop/models"
)

func TestProfileChecksPasswordAndOwnership(t *testing.T) {
	client := profileClient(t).Freeze()
	emails := mailtest.New(client)
	events := eventtest.New(client)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	browser := client.Client.NewBrowser().WithoutRedirects()
	const page = "/admin/profile"
	const old, next = "admin@example.com", "olivia@shop.test"
	browser.PostJSON("/admin/login", map[string]string{"email": old, "password": "password"}).AssertRedirect("/admin")
	body := map[string]string{"name": "Olivia", "email": old}
	browser.From(page).PatchJSON(page, body).AssertRedirect(page)
	browser.Get(page).AssertOK().AssertProp("record.name", "Olivia")
	body["email"] = next
	browser.PatchJSON(page, body).AssertUnprocessable().AssertInvalid("current_password")
	body["current_password"] = "wrong"
	browser.PatchJSON(page, body).AssertUnprocessable().AssertInvalid("current_password")
	body["current_password"], body["email"] = "password", "staff@example.com"
	browser.PatchJSON(page, body).AssertUnprocessable().AssertInvalid("email")
	emails.AssertQueuedTimes[auth.EmailChangeLink](0)
	body["email"] = next
	browser.From(page).PatchJSON(page, body).AssertRedirect(page)
	halogentest.AssertSecurityEvent(t, events, func(e auth.EmailChangeRequested) bool { return e.Actor == "1" })
	verify, revert := halogentest.EmailChangeLinks(t, emails, old, next)
	as(client.Client.NewBrowser(), "staff").Get(verify).AssertForbidden()
	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")
	browser.Get(verify).AssertRedirect("/admin")
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	client.TravelTo(client.Now().Add(61 * time.Minute))
	browser.Get(verify).AssertForbidden()
	client.TravelTo(client.Now().Add(24 * time.Hour))
	browser.Get(revert).AssertForbidden()
}
