package audience

import (
	"strings"
	"testing"

	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

const confirmationPage = "/admin/forge/confirm-subscription/"

func wordConfirmation(editor *webtest.Client, locale, subject, body string) *webtest.Response {
	return editor.WithoutRedirects().WithHeader("If-Match", "*").
		PatchJSON(confirmationPage+locale, map[string]any{"subject": subject, "body": body})
}

func assertAsked(t *testing.T, emails *mailtest.Fake, address, subject string) {
	t.Helper()
	emails.AssertQueued(func(_ admin.ConfirmSubscription, email mail.QueuedEmail) bool {
		return email.HasTo(address) && email.Subject == subject
	})
}

func TestAReaderConfirmsTheirAddressFromAnEmailInTheirLanguage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	emails := mailtest.New(client)
	forge := tests.Forge(t, ctx)
	if err := admin.AskToConfirm(ctx, forge.ID,
		models.Subscriber{ID: 1, Email: "ann@example.com", FirstName: "Ann", Locale: "en"},
		models.Subscriber{ID: 2, Email: "an@example.com", FirstName: "An", Locale: "vi"},
	); err != nil {
		t.Fatal(err)
	}

	assertAsked(t, emails, "ann@example.com", "Confirm your subscription to The Forge")
	assertAsked(t, emails, "an@example.com", "Xác nhận đăng ký bản tin The Forge")
	emails.AssertQueued(func(_ admin.ConfirmSubscription, email mail.QueuedEmail) bool {
		return strings.Contains(email.HTML, "Chào An,") && confirmationLink.MatchString(email.HTML)
	})
}

func TestTheCommunityTeamWordsTheEmailForTheirTitle(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	wordConfirmation(tests.As(t, client, models.RoleModerator), "vi", "Chào mừng {{ first_name }}",
		`<p>Một bước nữa thôi.</p><p><span data-type="mergeTag" data-id="confirm_button">{{ confirm_button }}</span></p>`).
		AssertFound()

	emails := mailtest.New(client)
	for title, reader := range map[int64]models.Subscriber{
		tests.Forge(t, ctx).ID: {ID: 1, Email: "an@example.com", FirstName: "An", Locale: "vi"},
		anvil.ID:               {ID: 2, Email: "binh@example.com", FirstName: "Bình", Locale: "vi"},
	} {
		if err := admin.AskToConfirm(ctx, title, reader); err != nil {
			t.Fatal(err)
		}
	}
	assertAsked(t, emails, "an@example.com", "Chào mừng An")
	assertAsked(t, emails, "binh@example.com", "Xác nhận đăng ký bản tin The Anvil")
}

func TestATextKeepsTheLink(t *testing.T) {
	client := tests.New(t)
	wordConfirmation(tests.As(t, client, models.RoleModerator), "en", "Welcome", "<p>Welcome aboard.</p>").
		AssertInvalid("body")
}

func TestTheTeamSendsItselfATest(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	halogentest.CallAction(tests.As(t, client, models.RoleModerator).WithoutRedirects(), confirmationPage+"vi", "send-test",
		map[string]any{"address": "team@theforge.example"}).AssertFound()
	emails.AssertSent(func(_ admin.ConfirmSubscription, email *mail.Email) bool {
		return email.HasTo("team@theforge.example") && strings.HasSuffix(email.Subject, "Xác nhận đăng ký bản tin The Forge")
	})
}
