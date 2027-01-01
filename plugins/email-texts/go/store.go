package emailtexts

import (
	"context"
	"net/http"
	"slices"
	"strings"
	"time"

	"go.laravel.com/lang"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/richcontent"
)

// LanguageText is an email's text in one language, as the panel lists and edits
// it.
type LanguageText struct {
	// Locale is the language's tag, as pt-BR.
	Locale string `json:"locale"`
	// Language is the language's name.
	Language string `json:"language"`
	Subject  string `json:"subject"`
	Body     string `json:"body"`
	State    State  `json:"state"`
	// UpdatedAt is when the team last changed the text, nil for the default.
	UpdatedAt *time.Time `json:"updated_at"`

	// What its pages show beside it, which no list, API or tool reads.
	// own is the team's text of the language, nil for the default.
	own *stored
	// notice is why the text isn't sent.
	notice   string
	defaults wording
	preview  *preview
}

// texts are an email's, one for each language of the panel.
type texts[U User] struct {
	plugin *Plugin[U]
	email  *declaration
}

// scope is whose texts the panel writes.
func (p *Plugin[U]) scope(ctx context.Context) (string, error) {
	if p.tenantTexts {
		return tenantScope(ctx)
	}

	return application, nil
}

// scopes are whose texts the panel's emails read, the nearest first.
func (p *Plugin[U]) scopes(ctx context.Context) ([]string, error) {
	scope, err := p.scope(ctx)
	if err != nil || scope == application {
		return []string{scope}, err
	}

	return []string{scope, application}, nil
}

// Capabilities returns the column that the list sorts by.
func (texts[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"locale"}}
}

// Records returns the texts in the order that the plugin names the languages
// in, unless the user sorts them.
func (s texts[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[LanguageText], error) {
	own, applications, err := s.both(ctx, func(scope string) ([]stored, error) { return textsOf(ctx, scope, s.email.name) })
	if err != nil {
		return halogen.SourcePage[LanguageText]{}, err
	}
	rows := make([]LanguageText, len(s.plugin.locales))
	for i, locale := range s.plugin.locales {
		if rows[i], err = s.row(ctx, locale, own, applications); err != nil {
			return halogen.SourcePage[LanguageText]{}, err
		}
	}
	if len(query.Sort) > 0 {
		slices.SortFunc(rows, func(a, b LanguageText) int { return strings.Compare(a.Locale, b.Locale) })
		if query.Sort[0].Descending {
			slices.Reverse(rows)
		}
	}
	from := min(query.Offset(), len(rows))

	return halogen.SourcePage[LanguageText]{Rows: rows[from:min(from+query.PerPage, len(rows))], Total: new(len(rows))}, nil
}

// Find returns the text of the language key with its preview, or nil for a
// language that the emails don't go out in.
func (s texts[U]) Find(ctx context.Context, key string, _ *U) (*LanguageText, error) {
	locale, ok := s.plugin.locale(key)
	if !ok {
		return nil, nil
	}
	text, err := s.fresh(ctx, locale)
	if err != nil {
		return nil, err
	}
	text.preview = s.email.preview(ctx, text.Locale, wording{text.Subject, text.Body})

	return text, nil
}

// fresh returns the text of locale as the table has it, without its preview.
func (s texts[U]) fresh(ctx context.Context, locale language) (*LanguageText, error) {
	own, applications, err := s.both(ctx, func(scope string) ([]stored, error) { return fresh(ctx, scope, s.email.name) })
	if err != nil {
		return nil, err
	}
	text, err := s.row(ctx, locale, own, applications)
	if err != nil {
		return nil, err
	}

	return &text, nil
}

// Exists reports whether the emails go out in the language key.
func (s texts[U]) Exists(_ context.Context, key string) (bool, error) {
	_, ok := s.plugin.locale(key)

	return ok, nil
}

// Version returns the version of the team's text, or 0 for the default.
func (texts[U]) Version(text *LanguageText) string {
	if text.own == nil {
		return "0"
	}

	return text.own.version()
}

// Update writes the team's text of the language key, and refuses one that names
// a tag that the email hasn't or lacks one that it needs.
func (s texts[U]) Update(ctx context.Context, key, version string, data *form.FormData[LanguageText], _ *U) (halogen.Stored[LanguageText], error) {
	locale, ok := s.plugin.locale(key)
	if !ok {
		return halogen.Stored[LanguageText]{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	current, err := s.fresh(ctx, locale)
	if err != nil {
		return halogen.Stored[LanguageText]{}, err
	}
	if version != "" && version != s.Version(current) {
		return halogen.Stored[LanguageText]{Record: current, Stale: true}, nil
	}
	text := wording{current.Subject, current.Body}
	if subject, ok := data.Get(&data.Record().Subject); ok {
		text.subject = subject
	}
	if body, ok := data.Get(&data.Record().Body); ok {
		text.body = body
	}
	faults, err := s.email.faults(ctx, text)
	if err != nil {
		return halogen.Stored[LanguageText]{}, err
	}
	if err := refused(ctx, faults); err != nil {
		return halogen.Stored[LanguageText]{}, err
	}
	scope, err := s.plugin.scope(ctx)
	if err != nil {
		return halogen.Stored[LanguageText]{}, err
	}
	saved, err := save(ctx, scope, s.email.name, current.Locale, text, current.own)
	if err != nil {
		return halogen.Stored[LanguageText]{}, err
	}
	record, err := s.fresh(ctx, locale)

	return halogen.Stored[LanguageText]{Record: record, Stale: !saved}, err
}

// The form's rules refuse an unknown tag of the subject, and the editor drops
// one of the body.
func refused(ctx context.Context, found faults) error {
	if found.isEmpty() {
		return nil
	}
	var invalid validation.Errors
	if len(found.unknownInSubject) > 0 {
		invalid.Add("subject", lang.Get(ctx, "The email has no :tags.", "tags", listed(found.unknownInSubject)))
	}
	if len(found.unknownInBody) > 0 {
		invalid.Add("body", lang.Get(ctx, "The email has no :tags.", "tags", listed(found.unknownInBody)))
	}
	if len(found.missing) > 0 {
		invalid.Add("body", lang.Get(ctx, "Keep :tags in the text, since the email needs it.", "tags", listed(found.missing)))
	}

	return &web.InputError{Fields: invalid}
}

// both returns the texts that the panel writes, and under a tenant the
// application's.
func (s texts[U]) both(ctx context.Context, of func(scope string) ([]stored, error)) (own, applications []stored, err error) {
	scope, err := s.plugin.scope(ctx)
	if err != nil {
		return nil, nil, err
	}
	if own, err = of(scope); err != nil || scope == application {
		return own, nil, err
	}
	applications, err = of(application)

	return own, applications, err
}

func (s texts[U]) row(ctx context.Context, locale language, own, applications []stored) (LanguageText, error) {
	isOfLocale := func(text stored) bool { return isLocale(text.Locale, locale.tag) }
	// What goes out without a text of this language, as a send finds it.
	others := append(slices.DeleteFunc(slices.Clone(own), isOfLocale), applications...)
	defaults, err := s.email.outgoing(lang.WithLocale(ctx, locale.tag), others, func(stored, faults) {})
	if err != nil {
		return LanguageText{}, err
	}
	text := LanguageText{
		Locale: locale.tag, Language: locale.name.Message(ctx), State: StateDefault, defaults: defaults,
		Subject: defaults.subject, Body: defaults.body,
	}
	at := slices.IndexFunc(own, isOfLocale)
	if at < 0 {
		return text, nil
	}
	text.own = &own[at]
	found, err := s.email.faults(ctx, text.own.wording())
	if err != nil {
		return LanguageText{}, err
	}
	text.Subject, text.Body, text.UpdatedAt = text.own.Subject, text.own.Body, text.own.UpdatedAt
	text.State, text.notice = StateChanged, found.notice(ctx)
	if !found.isEmpty() {
		text.State = StateNeedsAttention
	}

	return text, nil
}

// needingAttention returns how many of the email's texts aren't sent.
func (s texts[U]) needingAttention(ctx context.Context) (int, error) {
	scope, err := s.plugin.scope(ctx)
	if err != nil {
		return 0, err
	}
	changed, err := textsOf(ctx, scope, s.email.name)
	if err != nil {
		return 0, err
	}
	count := 0
	for _, text := range changed {
		if _, ok := s.plugin.locale(text.Locale); !ok {
			continue
		}
		found, err := s.email.faults(ctx, text.wording())
		if err != nil {
			return 0, err
		}
		if !found.isEmpty() {
			count++
		}
	}

	return count, nil
}

// shown returns the default's words with each tag by its label, as the editor
// shows it.
func (d *declaration) shown(ctx context.Context) func(tag string) (string, bool) {
	return func(tag string) (string, bool) {
		label := tag
		for _, option := range d.tags {
			if option.Value == tag {
				label = option.Label.Message(ctx)
			}
		}

		return "{{ " + label + " }}", true
	}
}

func (d *declaration) shownSubject(ctx context.Context, text wording) string {
	return richcontent.FillMergeTags(text.subject, d.shown(ctx))
}

func (d *declaration) shownBody(ctx context.Context, text wording) (string, error) {
	return richcontent.NewRenderer().MergeTagsFunc(d.shown(ctx)).HTML(ctx, text.body)
}
