package emailtexts

import (
	"context"
	"errors"
	"fmt"
	"html/template"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/lang"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/richcontent"
)

// Where the preview's element writes the draft into the email.
const (
	subjectSlot = "halogen-email-subject"
	bodySlot    = "<!--halogen-email-body-->"
)

// purpose is what the panel renders a sample for, which Message reads from the
// context.
type purpose struct {
	isPreview bool
	// scopes are whose texts a test reads.
	scopes []string
}

type purposeKey struct{}

func withPurpose(ctx context.Context, p purpose) context.Context {
	return context.WithValue(ctx, purposeKey{}, p)
}

// Message returns the message of email, with its subject and its body, in the
// language that Laravel builds the email in. The mailable's Build adds its
// attachments and headers to it.
//
// A text that names a tag that the email hasn't, or that lacks one it needs,
// isn't sent: the next one is, in the end the code's, and the error is
// reported. An error of ValueFunc fails the email as its view renders.
func (e *Email[M]) Message(ctx context.Context, email M) mail.Message {
	return e.declaration.message(ctx, []string{application}, email)
}

// TenantMessage returns the message of email as [Email.Message] does, with the
// texts of the tenant whose key is tenant, and the application's where the
// tenant has none. An email names its tenant itself, since many go out where no
// request has one:
//
//	return OrderShippedText.TenantMessage(ctx, m.Order.ShopID, m)
func (e *Email[M]) TenantMessage[K TenantKey](ctx context.Context, tenant K, email M) mail.Message {
	return e.declaration.message(ctx, []string{fmt.Sprint(tenant), application}, email)
}

// TenantKey is the key of a tenant, an integer or a string, such as a shop's ID.
type TenantKey interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~string
}

// frame is what the view around the body gets.
type frame struct {
	Subject string
	body    template.HTML
	err     error
}

// Body returns the body, or why the email has none, since a mailable's Build
// returns no error.
func (f frame) Body() (template.HTML, error) { return f.body, f.err }

func (d *declaration) message(ctx context.Context, scopes []string, email mail.Mailable) mail.Message {
	panels, isPanels := ctx.Value(purposeKey{}).(purpose)
	if panels.isPreview {
		return d.messageOf(frame{Subject: subjectSlot, body: bodySlot})
	}
	if isPanels {
		scopes = panels.scopes
	}
	text, err := d.worded(ctx, scopes)
	if err != nil {
		return d.messageOf(frame{err: err})
	}
	valueOf := func(tag string) (Value, error) { return d.value(ctx, email, tag) }
	subject, subjectErr := d.subjectOf(text.subject, valueOf)
	body, bodyErr := bodyOf(ctx, text.body, valueOf)
	if isPanels {
		subject = "[" + lang.Get(ctx, "Test") + "] " + subject
	}

	return d.messageOf(frame{Subject: subject, body: body, err: errors.Join(subjectErr, bodyErr)})
}

func (d *declaration) messageOf(f frame) mail.Message {
	return mail.Message{Subject: f.Subject, View: d.view, Data: f}
}

// worded returns the words that go out in the context's language, and reports
// the texts that it passes over.
func (d *declaration) worded(ctx context.Context, scopes []string) (wording, error) {
	var changed []stored
	for _, scope := range scopes {
		texts, err := textsOf(ctx, scope, d.name)
		if err != nil {
			return wording{}, err
		}
		changed = append(changed, texts...)
	}

	return d.outgoing(ctx, changed, func(text stored, found faults) {
		laravel.Report(ctx, fmt.Errorf("emailtexts: the text of the email %q in %q isn't sent: %s", d.name, text.Locale, found.reason()))
	})
}

// outgoing returns the words that go out in the context's language, out of the
// team's texts changed, the nearest scope's first: the team's in the language or
// in the one without its region, then the code's where the code has the
// language, then the team's in the fallback language, then the code's. refused
// hears of each text that is passed over.
func (d *declaration) outgoing(ctx context.Context, changed []stored, refused func(stored, faults)) (wording, error) {
	locale := lang.Locale(ctx)
	for _, tag := range chain(locale) {
		if text, ok, err := d.changedIn(ctx, changed, tag, refused); err != nil || ok {
			return text, err
		}
	}
	byDefault := d.defaults(ctx)
	fallback := config.From(ctx).App.FallbackLocale
	if isLocale(locale, fallback) || d.defaults(lang.WithLocale(ctx, fallback)) != byDefault {
		return byDefault, nil
	}
	if text, ok, err := d.changedIn(ctx, changed, fallback, refused); err != nil || ok {
		return text, err
	}

	return byDefault, nil
}

// changedIn returns the nearest scope's text in locale that may go out.
func (d *declaration) changedIn(ctx context.Context, changed []stored, locale string, refused func(stored, faults)) (wording, bool, error) {
	for _, text := range changed {
		if !isLocale(text.Locale, locale) {
			continue
		}
		found, err := d.faults(ctx, text.wording())
		if err != nil {
			return wording{}, false, err
		}
		if found.isEmpty() {
			return text.wording(), true, nil
		}
		refused(text, found)
	}

	return wording{}, false, nil
}

// chain returns locale, and the language without its region, but for Chinese,
// whose regions write two scripts.
func chain(locale string) []string {
	at := strings.IndexAny(locale, "-_")
	if at < 0 || strings.EqualFold(locale[:at], "zh") {
		return []string{locale}
	}

	return []string{locale, locale[:at]}
}

func (d *declaration) subjectOf(subject string, valueOf func(tag string) (Value, error)) (string, error) {
	var errs []error
	filled := richcontent.FillMergeTags(subject, func(tag string) (string, bool) {
		value, err := valueOf(tag)
		if err == nil && value.isHTML {
			err = fmt.Errorf("emailtexts: the tag %q of the email %q gives HTML to its subject: name it in HTMLTags", tag, d.name)
		}
		errs = append(errs, err)

		return value.text, true
	})

	// A header is one line.
	return strings.Join(strings.Fields(filled), " "), errors.Join(errs...)
}

func bodyOf(ctx context.Context, body string, valueOf func(tag string) (Value, error)) (template.HTML, error) {
	var errs []error
	var blocks []string
	filled, err := richcontent.NewRenderer().MergeTagsFunc(func(tag string) (string, bool) {
		value, err := valueOf(tag)
		errs = append(errs, err)
		if value.isHTML {
			blocks = append(blocks, string(value.html))

			return place(len(blocks) - 1), true
		}

		return value.text, true
	}).HTML(ctx, body)
	for at, block := range blocks {
		// A paragraph holds no table, which a button is, so one that holds the
		// tag alone gives way to it.
		filled = strings.ReplaceAll(filled, "<p>"+place(at)+"</p>", block)
		filled = strings.ReplaceAll(filled, place(at), block)
	}

	// The renderer sanitized the body and escaped each text, and an HTML value
	// is the application's own.
	return template.HTML(filled), errors.Join(append(errs, err)...)
}

// place is private use, which no one types and nothing escapes.
func place(at int) string { return fmt.Sprintf("\uE000%d\uE001", at) }
