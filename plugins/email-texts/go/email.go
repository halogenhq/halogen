package emailtexts

import (
	"context"
	"fmt"
	"html/template"
	"regexp"
	"slices"

	"go.laravel.com/mail"
	"go.laravel.com/view"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/richcontent"
)

const viewNamespace = "halogen-email-texts"

// Email is an email whose subject and body the team words in the panel. Name it
// once, beside the mailable M, which builds its message from it:
//
//	var OrderShippedText = emailtexts.NewEmail[OrderShipped]("order-shipped").
//		Label("Order shipped").
//		Tags(form.Option("customer_name", "Customer's name"), form.Option("track_button", "Track button")).
//		HTMLTags("track_button").
//		RequiredTags("track_button").
//		DefaultFunc(shippedText).
//		ValueFunc(shippedValue).
//		SampleFunc(sampleShipped)
//
//	func (m OrderShipped) Build(ctx context.Context) mail.Message {
//		return OrderShippedText.Message(ctx, m)
//	}
type Email[M mail.Mailable] struct{ declaration declaration }

// Declared is an [Email] of any mailable, as the plugin's Emails takes it.
type Declared interface{ declared() *declaration }

// declaration is an email without the type of its mailable.
type declaration struct {
	name        string
	label       *i18n.Label
	description *i18n.Label
	tags        []form.SelectOption
	required    []string
	html        []string
	view        string
	defaultText func(ctx context.Context) DefaultText
	value       func(ctx context.Context, email mail.Mailable, tag string) (Value, error)
	sample      func(ctx context.Context) (mail.Mailable, error)
}

// DefaultText is an email's text as the code has it: a subject, and a body in
// HTML, both with their tags as {{ name }}.
type DefaultText struct{ Subject, Body string }

// Value is what a tag reads in an email, as [Text], [HTML] and [Button] give it.
type Value struct {
	text   string
	html   template.HTML
	isHTML bool
}

// Text is the value of a tag that reads text, which the body escapes.
func Text(text string) Value { return Value{text: text} }

// HTML is the value of a tag that [Email.HTMLTags] names, such as a table of an
// order's items. Escape what it holds, as a view does.
func HTML(markup template.HTML) Value { return Value{html: markup, isHTML: true} }

// Button returns a button of Laravel's mail components, the value of a tag that
// [Email.HTMLTags] names.
func Button(ctx context.Context, label, url string) (Value, error) {
	markup, err := view.Render(ctx, viewNamespace+"::button", map[string]any{"Label": label, "URL": url})

	// The view escaped the label and the URL.
	return HTML(template.HTML(markup)), err
}

// NewEmail returns the email that the table and the URL call name, in kebab
// case. A text of another name is another email's.
func NewEmail[M mail.Mailable](name string) *Email[M] {
	return &Email[M]{declaration{name: name, view: viewNamespace + "::message"}}
}

// Label sets what the team calls the email, such as "Order shipped".
func (e *Email[M]) Label[T i18n.Words](label T) *Email[M] {
	e.declaration.label = new(i18n.LabelOf(label))

	return e
}

// Description says when the email goes out, in a line under the heading of its
// page.
func (e *Email[M]) Description[T i18n.Words](description T) *Email[M] {
	e.declaration.description = new(i18n.LabelOf(description))

	return e
}

// Tags sets the tags that a text may name, each a form.Option of its name and
// its label.
func (e *Email[M]) Tags(tags ...form.SelectOption) *Email[M] {
	e.declaration.tags = tags

	return e
}

// RequiredTags names the tags that a text keeps, such as the link that the
// email is for.
func (e *Email[M]) RequiredTags(names ...string) *Email[M] {
	e.declaration.required = names

	return e
}

// HTMLTags names the tags whose value is HTML, such as a button or a table,
// which the body alone takes.
func (e *Email[M]) HTMLTags(names ...string) *Email[M] {
	e.declaration.html = names

	return e
}

// View sets the view around the body, in place of Laravel's mail layout. It
// shows the body with {{.Body}}, and may read {{.Subject}}.
func (e *Email[M]) View(name string) *Email[M] {
	e.declaration.view = name

	return e
}

// DefaultFunc gives the text that goes out until the team changes it, in the
// language that lang.Locale(ctx) names.
func (e *Email[M]) DefaultFunc(text func(ctx context.Context) DefaultText) *Email[M] {
	e.declaration.defaultText = text

	return e
}

// ValueFunc gives what the tag named tag reads in email. An error fails the
// email.
func (e *Email[M]) ValueFunc(value func(ctx context.Context, email M, tag string) (Value, error)) *Email[M] {
	e.declaration.value = func(ctx context.Context, email mail.Mailable, tag string) (Value, error) {
		typed, ok := email.(M)
		if !ok {
			return Value{}, fmt.Errorf("emailtexts: the email %q is a %T, not a %T", e.declaration.name, email, typed)
		}

		return value(ctx, typed, tag)
	}

	return e
}

// SampleFunc gives an email with made-up values, for the preview and the test.
// Name no customer: whoever may see the texts sees the values. The preview says
// so when it fails.
func (e *Email[M]) SampleFunc(sample func(ctx context.Context) (M, error)) *Email[M] {
	e.declaration.sample = func(ctx context.Context) (mail.Mailable, error) { return sample(ctx) }

	return e
}

func (e *Email[M]) declared() *declaration { return &e.declaration }

var kebab = regexp.MustCompile(`^[a-z0-9]+(-[a-z0-9]+)*$`)

func (d *declaration) problems() []error {
	var problems []error
	refuse := func(format string, values ...any) {
		problems = append(problems, fmt.Errorf("its email %q "+format, append([]any{d.name}, values...)...))
	}
	if !kebab.MatchString(d.name) {
		refuse("needs a name in kebab case, such as order-shipped")
	}
	if d.label == nil {
		refuse("has no Label")
	}
	if d.defaultText == nil {
		refuse("has no DefaultFunc, which gives the text that goes out until the team changes it")
	}
	if d.value == nil {
		refuse("has no ValueFunc, which gives what each tag reads")
	}
	if d.sample == nil {
		refuse("has no SampleFunc, which the preview and the test show")
	}
	for _, name := range slices.Concat(d.required, d.html) {
		if !d.has(name) {
			refuse("has no tag %q that its RequiredTags or HTMLTags name: add it to Tags", name)
		}
	}

	return problems
}

func (d *declaration) has(tag string) bool {
	return slices.ContainsFunc(d.tags, func(option form.SelectOption) bool { return option.Value == tag })
}

func (d *declaration) isHTML(tag string) bool { return slices.Contains(d.html, tag) }

// subjectTags are the tags that the subject takes, those whose value is text.
func (d *declaration) subjectTags() []form.SelectOption {
	return slices.DeleteFunc(slices.Clone(d.tags), func(option form.SelectOption) bool { return d.isHTML(option.Value) })
}

// wording is a subject with its tags as {{ name }}, and a body as the rich
// editor stores it.
type wording struct{ subject, body string }

// defaults returns the code's text in ctx's language, as the editor stores one,
// where a tag of the body is an element.
func (d *declaration) defaults(ctx context.Context) wording {
	text := d.defaultText(ctx)

	return wording{subject: text.Subject, body: richcontent.FillMergeTags(text.Body, func(name string) (string, bool) {
		return fmt.Sprintf(`<span data-type="mergeTag" data-id="%s">{{ %s }}</span>`, name, name), true
	})}
}
