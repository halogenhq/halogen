package emailtexts

import (
	"context"
	"fmt"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
)

// preview is the sample email, which the element fills with the words of the
// open form.
type preview struct {
	// Frame is the email's HTML with the slots in place of its words, or nil
	// when the sample fails.
	Frame   *string               `json:"frame"`
	Values  map[string]tagPreview `json:"values"`
	Subject string                `json:"subject"`
	Body    string                `json:"body"`
}

type tagPreview struct {
	Text *string `json:"text,omitzero"`
	HTML *string `json:"html,omitzero"`
}

type previewProps struct {
	SubjectSlot string        `json:"subjectSlot"`
	BodySlot    string        `json:"bodySlot"`
	Labels      previewLabels `json:"labels"`
}

type previewLabels struct {
	Subject string `json:"subject"`
	Width   string `json:"width"`
	Desktop string `json:"desktop"`
	Phone   string `json:"phone"`
	Failed  string `json:"failed"`
}

func previewPropsIn(ctx context.Context) (any, error) {
	return previewProps{SubjectSlot: subjectSlot, BodySlot: bodySlot, Labels: previewLabels{
		Subject: lang.Get(ctx, "Subject"),
		Width:   lang.Get(ctx, "Width of the preview"),
		Desktop: lang.Get(ctx, "Desktop"),
		Phone:   lang.Get(ctx, "Phone"),
		Failed:  lang.Get(ctx, "The preview can't be drawn. The application's log says why."),
	}}, nil
}

// preview returns the sample in the language locale, around the saved text.
func (d *declaration) preview(ctx context.Context, locale string, text wording) *preview {
	shown := &preview{Values: map[string]tagPreview{}, Subject: text.subject, Body: text.body}
	frame, values, err := d.draw(withPurpose(lang.WithLocale(ctx, locale), purpose{isPreview: true}))
	if err != nil {
		laravel.Report(ctx, err)

		return shown
	}
	shown.Frame, shown.Values = &frame, values

	return shown
}

func (d *declaration) draw(ctx context.Context) (string, map[string]tagPreview, error) {
	sample, err := d.sample(ctx)
	if err != nil {
		return "", nil, err
	}
	values := make(map[string]tagPreview, len(d.tags))
	for _, tag := range d.tags {
		value, err := d.value(ctx, sample, tag.Value)
		if err != nil {
			return "", nil, err
		}
		if value.isHTML {
			values[tag.Value] = tagPreview{HTML: new(string(value.html))}
		} else {
			values[tag.Value] = tagPreview{Text: &value.text}
		}
	}
	email, err := mail.Render(ctx, sample)
	if err != nil {
		return "", nil, err
	}
	if !strings.Contains(email.HTML, bodySlot) {
		return "", nil, fmt.Errorf("emailtexts: the email %q shows no body in its view %q: write it with {{.Body}}, and build the message with Email.Message", d.name, d.view)
	}

	return email.HTML, values, nil
}
