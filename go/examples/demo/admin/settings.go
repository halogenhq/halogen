package admin

import (
	"context"
	"fmt"
	"math"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
	"demo/policies"
)

// Settings is what the Settings page edits of the publication's settings.
type Settings struct {
	SiteName                 string  `json:"site_name"`
	Tagline                  *string `json:"tagline"`
	ContactEmail             string  `json:"contact_email"`
	CommentsEnabledByDefault bool    `json:"comments_enabled_by_default"`
	StructuredData           *string `json:"structured_data"`
}

// SettingsPage is the publication's settings: a singular record, which the
// page reads in its mount and writes in its submit, with the tools that keep
// the website working in its header, and a test of the mail beside the
// address it goes out from. The staff who read the settings open it, and
// only the editors save it. It sits in the Website cluster.
func SettingsPage() *halogen.Page[Settings, models.User] {
	return halogen.NewPage[Settings]("Settings", policies.ViewSettings).AccessAbility("AdminPolicy::view_settings").
		NavigationIcon(schema.IconSettings).
		// The settings lead the Website cluster's sub-navigation.
		NavigationSort(1).
		Cluster(Website).
		Form(func(s *Settings) *form.Form {
			return form.New(
				// A settings page reads down its headings, each beside the
				// fields it describes.
				form.NewSection("Publication").
					Description("The magazine's name, and where readers write to.").
					Aside().
					InlineLabel().
					Schema(
						form.NewTextInput(&s.SiteName).Required().MaxLength(100),
						form.NewTextInput(&s.Tagline).MaxLength(255),
						form.NewTextInput(&s.ContactEmail).
							Email().
							Required().
							HelperText("Where readers write to, and the sender of the magazine's mail.").
							HintAction(action.NewFormAction(SendTestEmail{})),
						form.NewToggle(&s.CommentsEnabledByDefault).Label("Open new posts for comments"),
					),
				form.NewSection("Search engines").
					Description("The publisher's JSON-LD, which the website embeds in every page.").
					Aside().
					Schema(form.NewCodeEditor(&s.StructuredData).Label("Structured data").Language(schema.LanguageJSON)),
			)
		}).
		// The upkeep of the website, which the settings' editors reach for
		// less often than the form.
		HeaderActions(action.NewActionGroup(action.NewPageAction(PurgeCache{}), action.NewPageAction(RebuildSearchIndex{}), action.NewPageAction(InviteStaff{})).
			Label("Tools").
			Icon(schema.IconWrench).
			Button().
			Outlined()).
		MountFunc(func(ctx context.Context, _ *models.User) (*Settings, error) {
			setting, err := currentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return &Settings{
				SiteName:                 setting.SiteName,
				Tagline:                  setting.Tagline,
				ContactEmail:             setting.ContactEmail,
				CommentsEnabledByDefault: setting.CommentsEnabledByDefault == nil || *setting.CommentsEnabledByDefault,
				StructuredData:           setting.StructuredData,
			}, nil
		}).
		// Two editors may have the settings open at once, and a save waits
		// for the one before it.
		VersionFunc(func(ctx context.Context, _ *models.User) (string, error) {
			setting, err := model.Query[models.Setting]().OrderBy("id").LockForUpdate().First(ctx)
			if err != nil {
				return "", err
			}

			return setting.UpdatedAt.UTC().Format(time.RFC3339Nano), nil
		}).
		SubmitFor(policies.UpdateSettings).
		SubmitFunc(func(ctx context.Context, _ *models.User, settings Settings) (*halogen.Notification, error) {
			setting, err := currentSetting(ctx)
			if err != nil {
				return nil, err
			}

			return nil, model.Update(ctx, setting, db.Values{
				"site_name":                   settings.SiteName,
				"tagline":                     settings.Tagline,
				"contact_email":               settings.ContactEmail,
				"comments_enabled_by_default": settings.CommentsEnabledByDefault,
				"structured_data":             settings.StructuredData,
			})
		})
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
	return d.Label("Purge the website's cache").
		Icon(schema.IconRefreshCw).
		RequiresConfirmation().
		ModalDescription("Every page renders afresh on its next visit, which slows the website for a while.").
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

	return action.Success("The website's cache was purged."), nil
}

// RebuildSearchIndex puts every post of the title into the website's search
// index again, as each save does for its own post, such as after the search
// engine's settings change. A title's archive takes longer than a request,
// so it runs on the search queue's own worker, one rebuild at a time, for up
// to half an hour.
type RebuildSearchIndex struct{}

// Definition queues the rebuild on the search queue, one at a time.
func (RebuildSearchIndex) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Rebuild the search index").
		Icon(schema.IconScanSearch).
		RequiresConfirmation().
		ModalDescription("Every post of the title goes into the website's search again, in the background.").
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
	if len(posts) == 1 {
		return action.Success("The search index holds the title's one post."), nil
	}

	return action.Success(fmt.Sprintf("The search index holds the title's %d posts.", len(posts))), nil
}

// SendTestEmail sends the editor an email from the contact address as the
// form holds it, before they save it, to check that the publication's mail
// goes out from there, five times an hour at most, so that a mail provider
// never takes the publication for a spammer.
type SendTestEmail struct{}

// Definition allows five emails an hour and says when the next one may go.
func (SendTestEmail) Definition(d *action.Definition[Settings, struct{}]) *action.Definition[Settings, struct{}] {
	return d.Label("Send a test email").RateLimit(rate.PerHour(5)).
		RateLimitedNotificationFunc(func(wait time.Duration) action.Notification {
			return halogen.NewNotification("Five test emails an hour").
				Body(fmt.Sprintf("Send the next one in %d minutes.", int(math.Ceil(wait.Minutes())))).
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
	invalid, err := validation.Validate(ctx, &sender, rule.Field(&sender.ContactEmail, rule.Required, rule.Email).Label("contact address"))
	if err != nil {
		return nil, err
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}
	siteName, _ := state.Get(&s.SiteName)
	if err := mail.To(user).Send(ctx, TestEmail{From: from, SiteName: siteName}); err != nil {
		return nil, err
	}

	return action.Success("Test email sent to " + user.Email + "."), nil
}

// TestEmail is the email that SendTestEmail sends from the contact address.
type TestEmail struct {
	From     string
	SiteName string
}

// Build returns the test email's message.
func (m TestEmail) Build() mail.Message {
	return mail.Message{
		From:    mail.Addr(m.From),
		Subject: "A test email from " + m.SiteName,
		Text:    "The publication's mail settings work.",
	}
}

// The seed's one row.
func currentSetting(ctx context.Context) (*models.Setting, error) {
	setting, err := model.Query[models.Setting]().OrderBy("id").First(ctx)
	if err != nil {
		return nil, err
	}

	return &setting, nil
}
