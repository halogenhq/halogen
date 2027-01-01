package admin

import (
	"context"

	emailtexts "github.com/halogenhq/halogen-email-texts/go"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/urls"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
)

// confirmationText is what the community team words of [ConfirmSubscription].
var confirmationText = emailtexts.NewEmail[ConfirmSubscription]("confirm-subscription").
	Label("Confirmation email").
	Description("It asks a reader to confirm their address").
	Tags(
		form.Option("first_name", "First name"),
		form.Option("publication", "Publication"),
		form.Option("confirm_button", "Confirm button"),
	).
	HTMLTags("confirm_button").
	RequiredTags("confirm_button").
	DefaultFunc(func(ctx context.Context) emailtexts.DefaultText {
		return emailtexts.DefaultText{
			Subject: lang.Get(ctx, "Confirm your subscription to {{ publication }}"),
			Body:    lang.Get(ctx, "<p>Hi {{ first_name }},</p><p>Please confirm that you want the newsletter of {{ publication }} at this address.</p><p>{{ confirm_button }}</p><p>If you didn't sign up for it, ignore this email and you won't get the newsletter.</p>"),
		}
	}).
	ValueFunc(func(ctx context.Context, email ConfirmSubscription, tag string) (emailtexts.Value, error) {
		switch tag {
		case "first_name":
			return emailtexts.Text(email.FirstName), nil
		case "publication":
			return emailtexts.Text(email.Publication.Name), nil
		default:
			return emailtexts.Button(ctx, lang.Get(ctx, "Confirm my address"), email.Link)
		}
	}).
	SampleFunc(func(ctx context.Context) (ConfirmSubscription, error) {
		key, _ := tenancy.Key[int64](ctx)
		publication, err := model.Find[models.Publication](ctx, key)

		return ConfirmSubscription{FirstName: "Mai", Publication: publication, Link: "https://theforge.example/subscriptions/confirm"}, err
	})

// ConfirmSubscription is the email with the link that confirms a pending
// reader's address, in the words that the community team gives it for each
// title.
type ConfirmSubscription struct {
	FirstName   string
	Publication models.Publication
	Link        string
}

// Build returns the email in the words of its title.
func (m ConfirmSubscription) Build(ctx context.Context) mail.Message {
	return confirmationText.TenantMessage(ctx, m.Publication.ID, m)
}

// AskToConfirm mails each of readers, of one title's newsletter, the link that
// confirms their address, in their language.
func AskToConfirm(ctx context.Context, publicationID int64, readers ...models.Subscriber) error {
	publication, err := model.Find[models.Publication](ctx, publicationID)
	if err != nil {
		return err
	}
	for _, reader := range readers {
		link, err := urls.SignedRoute(ctx, "subscriptions.confirm", reader.ID)
		if err != nil {
			return err
		}
		email := ConfirmSubscription{FirstName: reader.FirstName, Publication: publication, Link: link}
		if err := mail.To(mail.Addr(reader.Email)).Locale(reader.Locale).Queue(ctx, email); err != nil {
			return err
		}
	}

	return nil
}

// emailsPlugin is the email's page, which closes the Audience desk, where each
// title has a text of its own in both languages of the newsletter.
func emailsPlugin() *emailtexts.Plugin[models.User] {
	return emailtexts.New[models.User]().
		Emails(confirmationText).
		Locale("en", "English").
		Locale("vi", "Tiếng Việt").
		TenantTexts().
		NavigationGroup(deskAudience)
}
