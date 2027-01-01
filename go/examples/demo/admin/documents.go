package admin

import (
	"context"
	"strings"
	"time"

	documents "github.com/halogenhq/halogen-documents/go"
	"go.laravel.com/date"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/number"

	"halogenhq.dev/halogen/schema"

	"demo/models"
)

// The writers' fee statements that the admins opened or sent, each as the
// writer got it.
func statements() *documents.Plugin[models.User] {
	return documents.New[models.User]().Document(FeeStatement{}).NavigationGroup(deskAdministration)
}

// FeeStatement is what the magazine owes a writer for the posts that came out
// in a month, in the writer's language. Accounts pays by the one that was sent,
// so a fee that an editor corrects later needs another version.
type FeeStatement struct{}

// feeStatementData is what the statement's view shows.
type feeStatementData struct {
	Locale, Writer, Email, Month, Total string
	Posts                               []feeStatementPost
}

type feeStatementPost struct{ Title, Published, Fee string }

// ID names the document.
func (FeeStatement) ID() string { return "fee-statement" }

// Definition prints, keeps and emails the statement of a month.
func (FeeStatement) Definition(d *documents.Definition[models.User]) *documents.Definition[models.User] {
	return d.Label("Monthly fee statement").
		PluralLabel("Monthly fee statements").
		EmailLabel("Email fee statement").
		RemakeLabel("Make fee statement again").
		View("documents.fee-statement").
		FileNameFunc(func(ctx context.Context, writer *models.User, month string) string {
			return lang.Get(ctx, ":name fee statement :month", "name", writer.Name, "month", monthName(month))
		}).
		LocaleFunc(func(writer *models.User) string { return writer.Locale }).
		KeysFunc("Month", lastMonths).
		Kept().
		RecipientFunc(func(writer *models.User) string { return writer.Email }).
		MailFunc(func(ctx context.Context, writer *models.User, file mail.Attachment) mail.Mailable {
			return mail.Message{
				Subject:     lang.Get(ctx, "Your fee statement"),
				Text:        lang.Get(ctx, "Hi :name,\n\nYour fee statement is attached.", "name", writer.Name),
				Attachments: []mail.Attachment{file},
			}
		})
}

// Authorize lets the admins, who see the fees, open and send a statement.
func (FeeStatement) Authorize(ctx context.Context, user, writer *models.User) error {
	return DownloadFeeStatement{}.Authorize(ctx, user, writer)
}

// Data returns the writer's posts of the month that carry a fee.
func (FeeStatement) Data(ctx context.Context, writer *models.User, month string) (any, error) {
	// A post belongs to a month by the newsroom's zone, wherever the admin
	// reads the panel.
	zone, err := time.LoadLocation(sendZone)
	if err != nil {
		return nil, err
	}
	first, err := time.ParseInLocation("2006-01", month, zone)
	if err != nil {
		return nil, err
	}
	posts, err := model.Query[models.Post]().
		Where("user_id", "=", writer.ID).
		WhereNotNull("fee").
		Where("published", "=", true).
		Where("published_at", ">=", first.UTC()).
		Where("published_at", "<", first.AddDate(0, 1, 0).UTC()).
		OrderBy("published_at").
		OrderBy("id").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	data := feeStatementData{Locale: writer.Locale, Writer: writer.Name, Email: writer.Email, Month: monthName(month)}
	var total int64
	for i := range posts {
		total += *posts[i].Fee
		data.Posts = append(data.Posts, feeStatementPost{
			Title:     posts[i].Title,
			Published: posts[i].PublishedAt.In(zone).Format(time.DateOnly),
			Fee:       spaced(*posts[i].Fee),
		})
	}
	data.Total = spaced(total)

	return data, nil
}

// lastMonths are the last 12 months that have ended, the newest first: a
// statement is kept, and posts still come out in the month under way.
func lastMonths(ctx context.Context) ([]schema.SelectOption, error) {
	zone, err := time.LoadLocation(sendZone)
	if err != nil {
		return nil, err
	}
	today := date.Now(ctx).In(zone)
	months := make([]schema.SelectOption, 12)
	for i := range months {
		key := time.Date(today.Year(), today.Month()-time.Month(i+1), 1, 0, 0, 0, 0, zone).Format("2006-01")
		months[i] = schema.SelectOption{Value: key, Label: monthName(key)}
	}

	return months, nil
}

// monthName writes 2026-12 as 12/2026, which reads alike in English and in
// Vietnamese.
func monthName(key string) string {
	year, month, _ := strings.Cut(key, "-")

	return month + "/" + year
}

// spaced writes 1500000 as 1 500 000, which reads alike in English and in
// Vietnamese.
func spaced(amount int64) string { return strings.ReplaceAll(number.Format(amount), ",", "\u00a0") }
