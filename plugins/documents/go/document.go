package documents

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"
	"unicode"

	pdf "github.com/spatie/laravel-pdf-go"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// What a file name's column holds, with room for the extension.
const nameLength = 180

// Document is a document that a record of the model M prints as for the
// panel's user U, such as an order's invoice: a view of the application's, the
// data that it shows, and who may open it.
//
//	type Invoice struct{}
//
//	func (Invoice) ID() string { return "invoice" }
//
//	func (Invoice) Definition(d *documents.Definition[models.Order]) *documents.Definition[models.Order] {
//		return d.Label("Invoice").
//			View("documents.invoice").
//			FileNameFunc(func(_ context.Context, order *models.Order, _ string) string { return "Invoice " + order.Number }).
//			Kept()
//	}
//
//	func (Invoice) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
//		return policies.ViewOrder(order)(ctx, user)
//	}
//
//	func (Invoice) Data(_ context.Context, order *models.Order, _ string) (any, error) {
//		return map[string]any{"number": order.Number, "total": order.Total}, nil
//	}
//
// A Document that is a ChangesAuthorizer says apart who may email it and make
// it again.
type Document[M, U any] interface {
	// ID names the document in the plugin's table and in its actions,
	// open-invoice, email-invoice and remake-invoice, in kebab case and at most
	// 48 characters long. The kept copies carry it, so it stays as it is.
	ID() string
	// Definition sets how the document shows and what the plugin does with its
	// files.
	Definition(d *Definition[M]) *Definition[M]
	// Authorize says whether user may open the document of record.
	Authorize(ctx context.Context, user *U, record *M) error
	// Data returns the data of the view, for one record. key is the one of
	// KeysFunc that the user chose, or "". The view escapes what it shows,
	// unless the data is a template.HTML.
	Data(ctx context.Context, record *M, key string) (any, error)
}

// ChangesAuthorizer is a Document whose AuthorizeChanges says whether user may
// email the document of record and make it again. Whoever may open any other
// document may do both.
type ChangesAuthorizer[M, U any] interface {
	AuthorizeChanges(ctx context.Context, user *U, record *M) error
}

// Definition is how a Document of records of M shows, and what the plugin does
// with its files.
type Definition[M any] struct {
	id          string
	label       i18n.Label
	pluralLabel *i18n.Label
	emailLabel  i18n.Label
	remakeLabel i18n.Label
	icon        schema.Icon
	view        string
	fileName    func(ctx context.Context, record *M, key string) string
	pdf         func(file *pdf.Builder, record *M)
	locale      func(record *M) string
	keysLabel   i18n.Label
	keys        func(ctx context.Context) ([]schema.SelectOption, error)
	kept        bool
	retention   time.Duration
	prunes      bool
	recipient   func(record *M) string
	mail        func(ctx context.Context, record *M, file mail.Attachment) mail.Mailable
	queued      bool
}

// Label names the document on its button and on the Documents page, such as
// "Invoice".
func (d *Definition[M]) Label[T i18n.Words](label T) *Definition[M] {
	d.label = i18n.LabelOf(label)

	return d
}

// PluralLabel names the button that opens the documents of a selection, and
// the file that holds them, such as "Invoices".
func (d *Definition[M]) PluralLabel[T i18n.Words](label T) *Definition[M] {
	d.pluralLabel = new(i18n.LabelOf(label))

	return d
}

// EmailLabel names the button that emails the document, "Send by email" by
// default.
func (d *Definition[M]) EmailLabel[T i18n.Words](label T) *Definition[M] {
	d.emailLabel = i18n.LabelOf(label)

	return d
}

// RemakeLabel names the button that makes another version, "Make again" by
// default.
func (d *Definition[M]) RemakeLabel[T i18n.Words](label T) *Definition[M] {
	d.remakeLabel = i18n.LabelOf(label)

	return d
}

// Icon shows icon on the document's button, in place of a page of text.
func (d *Definition[M]) Icon(icon schema.Icon) *Definition[M] {
	d.icon = icon

	return d
}

// View prints the application's view name, such as documents.invoice. Every
// document needs one.
func (d *Definition[M]) View(name string) *Definition[M] {
	d.view = name

	return d
}

// FileNameFunc names the file of a record and a key, without its extension, in
// place of the label and the record's key.
func (d *Definition[M]) FileNameFunc(name func(ctx context.Context, record *M, key string) string) *Definition[M] {
	d.fileName = name

	return d
}

// PDFFunc sets the paper, the margins, the header and the footer, and anything
// else of Spatie's builder:
//
//	PDFFunc(func(file *pdf.Builder, _ *models.Order) { file.Format(pdf.A4).FooterView("documents.footer", nil) })
func (d *Definition[M]) PDFFunc(customize func(file *pdf.Builder, record *M)) *Definition[M] {
	d.pdf = customize

	return d
}

// LocaleFunc writes the document, its file's name and its email in the
// language that locale gives for the record, such as the customer's, in place
// of the user's. "" keeps the user's.
func (d *Definition[M]) LocaleFunc(locale func(record *M) string) *Definition[M] {
	d.locale = locale

	return d
}

// KeysFunc lets the user choose which document of the record to open, such as
// the month of a statement, under label. keys returns each key with its name
// as the modal opens, and the first is chosen. A key has at most 64
// characters.
func (d *Definition[M]) KeysFunc[T i18n.Words](label T, keys func(ctx context.Context) ([]schema.SelectOption, error)) *Definition[M] {
	d.keysLabel, d.keys = i18n.LabelOf(label), keys

	return d
}

// Kept keeps the file that the first opening makes, and opens that file from
// then on, whatever changes in the record. Without it, each opening makes the
// document from the record as it is.
func (d *Definition[M]) Kept() *Definition[M] {
	d.kept = true

	return d
}

// Retention has halogen:prune delete the kept files older than retention, a
// second or more. They stay for good by default.
func (d *Definition[M]) Retention(retention time.Duration) *Definition[M] {
	d.retention, d.prunes = retention, true

	return d
}

// RecipientFunc returns the address that the record's document goes to, which
// the email's dialog opens with. An email to a selection skips a record
// without one.
func (d *Definition[M]) RecipientFunc(recipient func(record *M) string) *Definition[M] {
	d.recipient = recipient

	return d
}

// MailFunc writes the email that carries the document, which the application
// words and attaches file to:
//
//	MailFunc(func(ctx context.Context, order *models.Order, file mail.Attachment) mail.Mailable {
//		return mail.Message{Subject: "Your invoice", Text: "It is attached.", Attachments: []mail.Attachment{file}}
//	})
//
// The email carries the kept file, so the document is Kept.
func (d *Definition[M]) MailFunc(write func(ctx context.Context, record *M, file mail.Attachment) mail.Mailable) *Definition[M] {
	d.mail = write

	return d
}

// Queued runs what the user does with a selection on the queue, for a
// selection that takes longer than a request. The user's notification offers
// the file. The panel needs its DatabaseNotifications.
func (d *Definition[M]) Queued() *Definition[M] {
	d.queued = true

	return d
}

func (d *Definition[M]) localeOf(record *M) string {
	if d.locale == nil {
		return ""
	}

	return d.locale(record)
}

func (d *Definition[M]) plural() i18n.Label {
	if d.pluralLabel == nil {
		return d.label
	}

	return *d.pluralLabel
}

func (d *Definition[M]) problem(reason string) error {
	return fmt.Errorf("documents: the document %q %s", d.id, reason)
}

// define returns the definition of document, or what it misses.
func define[M, U any](document Document[M, U]) (*Definition[M], error) {
	id := document.ID()
	d := document.Definition(&Definition[M]{
		id:          id,
		label:       i18n.LabelOf(str.UpperFirst(strings.ReplaceAll(id, "-", " "))),
		emailLabel:  i18n.LabelOf("Send by email"),
		remakeLabel: i18n.LabelOf("Make again"),
		icon:        schema.IconFileText,
	})
	var problems []error
	if id == "" || len(id) > 48 {
		problems = append(problems, d.problem("needs an ID of 1 to 48 characters"))
	}
	if d.view == "" {
		problems = append(problems, d.problem("has no View"))
	}
	if d.mail != nil && !d.kept {
		problems = append(problems, d.problem("is emailed, and an email carries the kept file: call Kept"))
	}
	if d.prunes && !d.kept {
		problems = append(problems, d.problem("has a Retention and keeps no file: call Kept"))
	}
	if d.prunes && d.retention < time.Second {
		problems = append(problems, d.problem(fmt.Sprintf("has a Retention of %s, which isn't a second", d.retention)))
	}

	return d, errors.Join(problems...)
}

// made is a document's file, and the name that it opens and downloads under.
type made struct {
	name  string
	bytes []byte
}

// printed prints the document of record, in its language.
func (s *source[M, U]) printed(ctx context.Context, record *M, key string) (*made, error) {
	d := s.definition
	ctx = lang.WithLocale(ctx, d.localeOf(record))
	data, err := s.document.Data(ctx, record, key)
	if err != nil {
		return nil, err
	}
	file := pdf.From(ctx).View(d.view, data)
	if d.pdf != nil {
		d.pdf(file, record)
	}
	contents, err := file.Bytes(ctx)
	if err != nil {
		return nil, err
	}
	var name string
	if d.fileName != nil {
		name = d.fileName(ctx, record, key)
	} else {
		name = strings.TrimSpace(d.label.Message(ctx) + " " + keyOf(record) + " " + key)
	}

	return &made{name: fileName(name), bytes: contents}, nil
}

// fileName returns name with the extension, as a file system and a download's
// header take it.
func fileName(name string) string {
	runes := []rune(strings.Map(func(r rune) rune {
		switch {
		case strings.ContainsRune(`/\:*?"<>|`, r):
			return '-'
		case unicode.IsControl(r):
			return ' '
		}

		return r
	}, strings.TrimSuffix(name, ".pdf")))

	return strings.TrimSpace(string(runes[:min(len(runes), nameLength)])) + ".pdf"
}
