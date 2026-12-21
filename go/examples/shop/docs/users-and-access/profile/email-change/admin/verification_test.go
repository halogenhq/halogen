package admin

import (
	"testing"
	"time"

	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/halogentest"
)

// The Forge's tests check the password, the other user and the events.
func TestATakenAddressIsRefusedAndTheLinksExpire(t *testing.T) {
	client := profileClient(t).Freeze()
	emails := mailtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	const page = "/admin/profile"
	const old, next = "admin@example.com", "olivia@shop.test"
	browser.PostJSON("/admin/login", map[string]string{"email": old, "password": "password"}).AssertRedirect("/admin")
	body := map[string]string{"name": "Olivia", "email": "staff@example.com", "current_password": "password"}
	browser.PatchJSON(page, body).AssertUnprocessable().AssertInvalid("email")
	body["email"] = next
	browser.From(page).PatchJSON(page, body).AssertRedirect(page)
	verify, revert := halogentest.EmailChangeLinks(t, emails, old, next)
	browser.Get(verify).AssertRedirect("/admin")
	client.TravelTo(client.Now().Add(61 * time.Minute))
	browser.Get(verify).AssertForbidden()
	client.TravelTo(client.Now().Add(24 * time.Hour))
	browser.Get(revert).AssertForbidden()
}
