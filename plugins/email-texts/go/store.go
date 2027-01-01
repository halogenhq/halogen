package emailtexts

import (
	"context"
	"net/http"
	"slices"
	"strconv"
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
	revision int64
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
	own, applications, err := s.both(ctx, func(scope string) ([]stored, error) { return find(ctx, scope, s.email.name, locale.tag) })
	if err != nil {
		return nil, err
	}
	text, err := s.row(ctx, locale, own, applications)
	if err != nil {
		return nil, err
	}
	text.preview = s.email.preview(ctx, text.Locale, wording{text.Subject, text.Body})

	return &text, nil
}

// Exists reports whether the emails go out in the language key.
func (s texts[U]) Exists(_ context.Context, key string) (bool, error) {
	_, ok := s.plugin.locale(key)

	return ok, nil
}

// Version returns how many saves the text has, 0 for the default.
func (texts[U]) Version(text *LanguageText) string { return strconv.FormatInt(text.revision, 10) }

// Update writes the team's text of the language key, and refuses one that names
// a tag that the email hasn't or lacks one that it needs.
func (s texts[U]) Update(ctx context.Context, key, version string, data *form.FormData[LanguageText], user *U) (halogen.Stored[LanguageText], error) {
	current, err := s.found(ctx, key, user)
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
	saved, err := save(ctx, scope, s.email.name, current.Locale, text, current.revision)
	if err != nil {
		return halogen.Stored[LanguageText]{}, err
	}
	record, err := s.found(ctx, key, user)

	return halogen.Stored[LanguageText]{Record: record, Stale: !saved}, err
}

func (s texts[U]) found(ctx context.Context, key string, user *U) (*LanguageText, error) {
	text, err := s.Find(ctx, key, user)
	if err == nil && text == nil {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}

	return text, err
}

// The form's rules refuse an unknown tag of the subject, and the editor drops
// one of the body.
func refused(ctx context.Context, found faults) error {
	var invalid validation.Errors
	switch {
	case len(found.missing) > 0:
		invalid.Add("body", lang.Get(ctx, "Keep :tags in the text, since the email needs it.", "tags", listed(found.missing)))
	case len(found.unknown) > 0:
		invalid.Add("body", lang.Get(ctx, "The email has no :tags.", "tags", listed(found.unknown)))
	default:
		return nil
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
	text := LanguageText{Locale: locale.tag, Language: locale.name, State: StateDefault, defaults: s.email.defaults(lang.WithLocale(ctx, locale.tag))}
	isOfLocale := func(text stored) bool { return isLocale(text.Locale, locale.tag) }
	if at := slices.IndexFunc(applications, isOfLocale); at >= 0 {
		found, err := s.email.faults(ctx, applications[at].wording())
		if err != nil {
			return LanguageText{}, err
		}
		if found.isEmpty() {
			text.defaults = applications[at].wording()
		}
	}
	text.Subject, text.Body = text.defaults.subject, text.defaults.body
	at := slices.IndexFunc(own, isOfLocale)
	if at < 0 {
		return text, nil
	}
	found, err := s.email.faults(ctx, own[at].wording())
	if err != nil {
		return LanguageText{}, err
	}
	text.Subject, text.Body, text.UpdatedAt, text.revision = own[at].Subject, own[at].Body, own[at].UpdatedAt, own[at].Revision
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
