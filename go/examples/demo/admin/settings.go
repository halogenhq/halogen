package admin

import (
	"context"
	"math"
	"strconv"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	settings "github.com/halogenhq/halogen-settings/go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Settings is the publication's settings, a group of the Settings plugin,
// which its Settings page edits and the website reads.
type Settings struct {
	SiteName string  `json:"site_name"`
	Tagline  *string `json:"tagline"`
	// ContactEmail is where readers write to the newsroom, and the sender of
	// the magazine's mail.
	ContactEmail string `json:"contact_email"`
	// CommentsEnabledByDefault is whether a new post opens for comments.
	CommentsEnabledByDefault bool `json:"comments_enabled_by_default"`
	// StructuredData is the publisher's JSON-LD, which the website embeds in
	// every post.
	StructuredData *string `json:"structured_data"`
}

// Group names the publication's settings in the plugin's table.
func (Settings) Group() string { return "publication" }

// Defaults returns the settings of a publication that saved none.
func (Settings) Defaults() Settings {
	return Settings{SiteName: "The Forge", ContactEmail: "newsroom@example.com", CommentsEnabledByDefault: true}
}

// SettingsPage is the publication's settings, which every title shares, over
// the Settings plugin's store, with the tools that keep the website working
// in its header, and a test of the mail beside the address it goes out from.
// The staff who read the settings open it, and only the editors save it. It
// sits in the Website cluster.
func SettingsPage() *halogen.Page[Settings, models.User] {
	return halogen.NewPage[Settings](newsroom.Words.Label("settings.title"), policies.ViewSettings).
		Slug("settings").
		NavigationIcon(schema.IconSettings).
		// The settings lead the Website cluster's sub-navigation.
		NavigationSort(1).
		Cluster(Website).
		Form(func(s *Settings) *form.Form {
			return form.New(
				// A settings page reads down its headings, each beside the
				// fields it describes.
				form.NewSection(newsroom.Words.Label("settings.publication")).
					Description(newsroom.Words.Label("settings.publication_description")).
					Aside().
					InlineLabel().
					Schema(
						form.NewTextInput(&s.SiteName).Required().MaxLength(100),
						form.NewTextInput(&s.Tagline).MaxLength(255),
						form.NewTextInput(&s.ContactEmail).
							Email().
							Required().
							HelperText(newsroom.Words.Label("settings.contact_email_help")).
							HintAction(action.NewFormAction(SendTestEmail{})),
						form.NewToggle(&s.CommentsEnabledByDefault).Label(newsroom.Words.Label("settings.comments_enabled")),
					),
				form.NewSection(newsroom.Words.Label("settings.search_engines")).
					Description(newsroom.Words.Label("settings.search_engines_description")).
					Aside().
					Schema(form.NewCodeEditor(&s.StructuredData).Language(schema.LanguageJSON)),
			)
		}).
		// The upkeep of the website, which the settings' editors reach for
		// less often than the form.
		HeaderActions(action.NewActionGroup(action.NewPageAction(PurgeCache{}), action.NewPageAction(RebuildSearchIndex{}), action.NewPageAction(InviteStaff{})).
			Label(newsroom.Words.Label("settings.tools")).
			Icon(schema.IconWrench).
			Button().
			Outlined()).
		SubmitFor(policies.UpdateSettings).
		Store(settings.Store[Settings, models.User]())
}

// PageCacheGeneration is the generation of the website's page cache: the
// website keys each cached page by it, so a new generation makes every page
// render afresh.
const PageCacheGeneration = "website:pages:generation"

// PurgeCache starts a new generation of the website's page cache, so that
// readers get fresh pages, such as after a correction.
type PurgeCache struct{}

// Definition warns that the website slows down for a while, and tells a user
// who may not purge it why.
func (PurgeCache) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label(newsroom.Words.Label("settings.purge_cache")).
		Icon(schema.IconRefreshCw).
		RequiresConfirmation().
		ModalDescription(newsroom.Words.Label("settings.purge_cache_description")).
		AuthorizationTooltip()
}

// Authorize admits the staff who may change the settings.
func (PurgeCache) Authorize(ctx context.Context, user *models.User) error {
	return policies.UpdateSettings()(ctx, user)
}

// Handle moves the website to the next generation of its cache.
func (PurgeCache) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	if _, err := cache.IncrementOrAdd(ctx, PageCacheGeneration, 1, 365*24*time.Hour); err != nil {
		return nil, err
	}

	return action.Success(newsroom.Words.Message(ctx, "settings.cache_purged")), nil
}

// RebuildSearchIndex puts every post of the title into the website's search
// index again, as each save does for its own post, such as after the search
// engine's settings change. A title's archive takes longer than a request,
// so it runs on the search queue's own worker, one rebuild at a time, for up
// to half an hour.
type RebuildSearchIndex struct{}

// Definition queues the rebuild on the search queue, one at a time.
func (RebuildSearchIndex) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label(newsroom.Words.Label("settings.rebuild_search_index")).
		Icon(schema.IconScanSearch).
		RequiresConfirmation().
		ModalDescription(newsroom.Words.Label("settings.reindex_description")).
		Queue("search").
		Timeout(30 * time.Minute).
		WithoutOverlapping().
		AuthorizationTooltip()
}

// Authorize admits the staff who may change the settings.
func (RebuildSearchIndex) Authorize(ctx context.Context, user *models.User) error {
	return policies.UpdateSettings()(ctx, user)
}

// Handle reindexes each post of the title and says how many the index holds.
func (RebuildSearchIndex) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	publication, _ := tenancy.Key[int64](ctx)
	posts, err := model.Query[models.Post]().WhereEq("publication_id", publication).Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, post := range posts {
		if err := reindex(ctx, post.ID, user.AuthIdentifier()); err != nil {
			return nil, err
		}
	}
	return action.Success(newsroom.Words.MessageCount(ctx, "settings.reindexed", len(posts), nil)), nil
}

// SendTestEmail sends the editor an email from the contact address as the
// form holds it, before they save it, to check that the publication's mail
// goes out from there, five times an hour at most, so that a mail provider
// never takes the publication for a spammer.
type SendTestEmail struct{}

// Definition allows five emails an hour and says when the next one may go.
func (SendTestEmail) Definition(d *action.Definition[Settings, struct{}]) *action.Definition[Settings, struct{}] {
	return d.Label(newsroom.Words.Label("settings.send_test_email")).RateLimit(rate.PerHour(5)).
		RateLimitedNotificationFunc(func(wait time.Duration) action.Notification {
			return halogen.NewNotification(newsroom.Words.Label("settings.test_email_limit")).
				Body(newsroom.Words.LabelWith("settings.test_email_wait", map[string]string{"minutes": strconv.Itoa(int(math.Ceil(wait.Minutes())))})).
				Status(schema.StatusWarning)
		})
}

// Authorize admits the staff who may change the settings.
func (SendTestEmail) Authorize(ctx context.Context, user *models.User, _ *Settings) error {
	return policies.UpdateSettings()(ctx, user)
}

// Handle validates the contact address the form holds, then mails the user
// from it.
func (SendTestEmail) Handle(ctx context.Context, state *form.State, s *Settings, user *models.User) (*action.Result, error) {
	from, _ := state.Get(&s.ContactEmail)
	sender := struct {
		ContactEmail string `json:"contact_email"`
	}{from}
	invalid, err := validation.Validate(ctx, &sender, rule.Field(&sender.ContactEmail,
		rule.Required.Message(newsroom.Words.Message(ctx, "settings.contact_address_required")),
		rule.Email.Message(newsroom.Words.Message(ctx, "settings.contact_address_invalid")),
	))
	if err != nil {
		return nil, err
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	siteName, _ := state.Get(&s.SiteName)
	test := TestEmail{
		From:    from,
		Subject: newsroom.Words.MessageWith(ctx, "settings.test_email_subject", map[string]string{"site": siteName}),
		Text:    newsroom.Words.Message(ctx, "settings.test_email_text"),
	}
	if err := mail.To(user).Send(ctx, test); err != nil {
		return nil, err
	}

	return action.Success(newsroom.Words.MessageWith(ctx, "settings.test_email_sent", map[string]string{"email": user.Email})), nil
}

// TestEmail is the email that SendTestEmail sends from the contact address,
// worded in the sender's language, since they receive it.
type TestEmail struct {
	From          string
	Subject, Text string
}

// Build returns the test email's message.
func (m TestEmail) Build() mail.Message {
	return mail.Message{From: mail.Addr(m.From), Subject: m.Subject, Text: m.Text}
}
