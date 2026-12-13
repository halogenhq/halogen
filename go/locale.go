package halogen

import (
	"context"
	"fmt"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cookie"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
)

// languages is the panel's locale, translations, time zone and formatting
// locale, fixed or per request.
type languages[U any] struct {
	locale               string
	localeFunc           func(r *web.Request, user *U) (string, error)
	translations         []translation
	applicationCatalogs  []i18n.AnyCatalog
	timezone             string
	timezoneFunc         func(user *U) string
	formattingLocale     string
	formattingLocaleFunc func(r *web.Request, user *U) (string, error)
	locales              []string
	onLocaleChanged      func(ctx context.Context, user *U, locale string) error

	// What Register sets up.
	translator  *i18n.Translator
	panelLocale string
	zone        *time.Location
	catalogs    map[string]catalog
	// offered is the tags of the catalogs of the locales that the user menu
	// offers, none when it offers fewer than two.
	offered []string
}

// translation is a locale's messages, as Translations takes them.
type translation struct {
	locale  string
	catalog []byte
}

// catalog is a locale's messages over en's, as the pages share them, and
// the key that the browser keeps them under until one changes.
type catalog struct {
	messages map[string]string
	key      string
}

// Locale shows the panel in locale, a BCP 47 tag such as vi or pt-BR. It is
// en unless set, the locale of the messages that Halogen ships; another
// needs its messages from Translations, or the panel fails to boot.
// <html lang dir> follows the locale, and the catalog's layout.direction
// message sets the direction, ltr or rtl.
func (p *Panel[U]) Locale(locale string) *Panel[U] {
	p.checks.sets("Locale")
	p.languages.locale = locale

	return p
}

// LocaleFunc picks each request's locale, such as from the user's settings
// or the Accept-Language header. A request whose locale is "", or has no
// messages, gets the panel's Locale. A tag without messages of its own takes
// its language's, as vi-VN takes vi's:
//
//	panel.Translations("vi", vi).LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
//		if user != nil {
//			return user.Locale, nil
//		}
//		return r.Header.Get("Accept-Language"), nil
//	})
func (p *Panel[U]) LocaleFunc(locale func(r *web.Request, user *U) (string, error)) *Panel[U] {
	p.checks.sets("LocaleFunc")
	p.languages.localeFunc = locale

	return p
}

// Locales offers locales in the user menu, in this order, each named in its
// own language, as "Tiếng Việt" and "English": BCP 47 tags such as vi and
// en, the panel's own Locale among them. A panel with one locale offers no
// choice.
//
// The user's choice keeps the page and its unsaved input. The browser keeps
// it, in a cookie of the panel's path, which the request's locale is read
// from when the panel has no LocaleFunc; one that does reads it with
// [i18n.ChosenLocale], and saves a logged-in user's choice with
// OnLocaleChanged:
//
//	panel.Locale("vi").Locales("vi", "en").Translations("vi", vi)
//
// The panel fails to boot when a locale isn't a language tag or has no
// messages, or when the locales leave out the panel's own.
func (p *Panel[U]) Locales(locales ...string) *Panel[U] {
	p.languages.locales = locales

	return p
}

// OnLocaleChanged saves the locale that a logged-in user chooses in the
// user menu with their own settings, which LocaleFunc reads back, so that it
// follows them to another browser. An error fails the request, and the
// browser keeps its choice only once it is saved:
//
//	panel.OnLocaleChanged(func(ctx context.Context, user *models.User, locale string) error {
//		return model.Update(ctx, user, db.Values{"locale": locale})
//	})
func (p *Panel[U]) OnLocaleChanged(save func(ctx context.Context, user *U, locale string) error) *Panel[U] {
	p.checks.sets("OnLocaleChanged")
	p.languages.onLocaleChanged = save

	return p
}

// Translations adds locale's messages, or rewords some of Halogen's: a JSON
// object from the keys of Halogen's en catalog to messages, such as
// {"resources.created": "Đã tạo."}, which an application embeds:
//
//	//go:embed lang/halogen/vi.json
//	var vi []byte
//
//	panel.Translations("vi", vi)
//
// A key that catalog leaves out keeps its en message. Pass en to reword the
// English messages. The panel fails to boot when locale isn't a language
// tag, or catalog isn't an object of strings, or names a key that Halogen
// has no message for, as a misspelt key does.
func (p *Panel[U]) Translations(locale string, catalog []byte) *Panel[U] {
	p.languages.translations = append(p.languages.translations, translation{locale: locale, catalog: catalog})

	return p
}

// Catalog registers the application's own catalog, whose messages its code
// looks up with the catalog's Message in the request's locale. The panel
// fails to boot when a locale of the panel, en or one that Translations
// adds, has no messages in the catalog or lacks the message of one of its
// keys, and when the catalog's messages name a key that it doesn't declare.
func (p *Panel[U]) Catalog(catalog i18n.AnyCatalog) *Panel[U] {
	p.languages.applicationCatalogs = append(p.languages.applicationCatalogs, catalog)

	return p
}

// Timezone shows and reads dates in the IANA time zone zone, such as
// Asia/Ho_Chi_Minh, whatever the browser's: the date and time columns and
// entries, and the pickers that set no zone of their own. It is UTC unless
// set. A host's code reads the request's zone with [i18n.Timezone]. The
// panel fails to boot when zone isn't a zone of the IANA database.
func (p *Panel[U]) Timezone(zone string) *Panel[U] {
	p.checks.sets("Timezone")
	p.languages.timezone = zone

	return p
}

// TimezoneFunc picks the time zone of each logged-in user, such as from
// their settings. A user whose zone is "", or isn't a zone of the IANA
// database, and a guest get the panel's Timezone:
//
//	panel.Timezone("Asia/Ho_Chi_Minh").TimezoneFunc(func(user *models.User) string { return user.Timezone })
func (p *Panel[U]) TimezoneFunc(zone func(user *U) string) *Panel[U] {
	p.checks.sets("TimezoneFunc")
	p.languages.timezoneFunc = zone

	return p
}

// FormattingLocale writes numbers, amounts of money and dates in the BCP 47
// locale locale, such as vi-VN, apart from the locale of the panel's
// messages, as for a panel in English whose staff read Vietnamese numbers.
// Without it, a request writes them in its own locale. The renderer passes
// it to every Intl.NumberFormat and Intl.DateTimeFormat, and a host's code
// reads the request's with [i18n.FormattingLocale]. The panel fails to boot
// when locale isn't a BCP 47 language tag, such as vi_VN.
func (p *Panel[U]) FormattingLocale(locale string) *Panel[U] {
	p.checks.sets("FormattingLocale")
	p.languages.formattingLocale = locale

	return p
}

// FormattingLocaleFunc picks each request's formatting locale, such as from
// the user's settings. A request whose locale is "", or isn't a BCP 47
// language tag, gets the panel's FormattingLocale, or else the request's
// locale.
func (p *Panel[U]) FormattingLocaleFunc(locale func(r *web.Request, user *U) (string, error)) *Panel[U] {
	p.checks.sets("FormattingLocaleFunc")
	p.languages.formattingLocaleFunc = locale

	return p
}

// boot builds the panel's catalogs and resolves its locale and time zone,
// with every problem of them.
func (l *languages[U]) boot() []error {
	var problems []error
	translator, err := i18n.NewTranslator()
	if err != nil {
		return []error{err}
	}
	for _, translation := range l.translations {
		if err := translator.Add(translation.locale, translation.catalog); err != nil {
			problems = append(problems, err)
		}
	}
	locale := l.locale
	if locale == "" {
		locale = i18n.English
	}
	panelLocale, err := translator.PanelLocale(locale)
	if err != nil {
		problems = append(problems, err)
	}
	offered, offerProblems := offeredLocales(translator, l.locales, locale, panelLocale)
	problems = append(problems, offerProblems...)
	zone := time.UTC
	if l.timezone != "" {
		if loaded, err := i18n.LoadZone(l.timezone); err != nil {
			problems = append(problems, fmt.Errorf("the panel's time zone: %w", err))
		} else {
			zone = loaded
		}
	}
	if l.formattingLocale != "" {
		if err := i18n.CheckTag(l.formattingLocale); err != nil {
			problems = append(problems, fmt.Errorf("the panel's formatting locale: %w", err))
		}
	}
	for _, catalog := range l.applicationCatalogs {
		problems = append(problems, catalog.Problems(translator.Locales())...)
	}
	catalogs := map[string]catalog{}
	for _, locale := range translator.Locales() {
		catalogs[locale] = catalog{
			messages: translator.Catalog(locale),
			key:      "halogen.translations." + locale + "." + translator.Version(locale),
		}
	}
	l.translator, l.panelLocale, l.zone, l.catalogs, l.offered = translator, panelLocale, zone, catalogs, offered

	return problems
}

// offeredLocales returns the tags of the catalogs of locales, those that the
// user menu offers, none for fewer than two, with the problems of a locale
// without messages and of locales that leave out the panel's own, locale,
// whose catalog is own, so that the menu would show none of them chosen.
func offeredLocales(translator *i18n.Translator, locales []string, locale, own string) ([]string, []error) {
	var problems []error
	var offered []string
	for _, requested := range locales {
		if err := i18n.CheckTag(requested); err != nil {
			problems = append(problems, fmt.Errorf("the panel's locales: %w", err))
			continue
		}
		tag, ok := translator.Negotiate(requested)
		if !ok {
			problems = append(problems, fmt.Errorf("the user menu's locale %q has no messages: add them with Translations(%q, ...)", requested, requested))
			continue
		}
		offered = append(offered, tag)
	}
	if own != "" && len(locales) > 0 && !slices.Contains(offered, own) {
		problems = append(problems, fmt.Errorf("the panel's locales %q leave out its own locale %q: add it to Locales", locales, locale))
	}
	if len(locales) < 2 {
		return nil, problems
	}

	return offered, problems
}

// offeredLocale returns the tag of the catalog of the offered locale that
// requested stands for, such as vi for VI, if the user menu offers one.
func (l *languages[U]) offeredLocale(requested string) (string, bool) {
	tag, ok := l.translator.Negotiate(requested)
	if !ok || !slices.Contains(l.offered, tag) {
		return "", false
	}

	return tag, true
}

// localize puts the request's locale, time zone and formatting locale on
// its context, with the panel's FormDefaults, which the shared props, the
// handlers and the jobs that it dispatches read. It runs after the user's guard and before Inertia, which
// computes the shared props before the handler runs.
func (p *Panel[U]) localize(r *web.Request, next web.Next) *web.Response {
	ctx, err := p.languages.resolve(r, auth.User[U](r))
	if err != nil {
		return web.Fail(err)
	}

	return next(r.WithContext(bind.WithFormDefaults(ctx, p.formDefaults)))
}

// resolve returns r's context with the locale, the time zone and the
// formatting locale of r, whose user is user, nil for a guest: the locale
// that LocaleFunc picks, or without it the one that the user chose in the
// user menu, when the menu offers it, or else the panel's.
func (l *languages[U]) resolve(r *web.Request, user *U) (context.Context, error) {
	locale := l.panelLocale
	if l.localeFunc != nil {
		requested, err := l.localeFunc(r, user)
		if err != nil {
			return nil, err
		}
		if tag, ok := l.translator.Negotiate(requested); ok {
			locale = tag
		}
	} else if tag, ok := l.offeredLocale(i18n.ChosenLocale(r)); ok {
		locale = tag
	}
	zone := l.zone
	if l.timezoneFunc != nil && user != nil {
		if name := l.timezoneFunc(user); name != "" {
			if userZone, err := i18n.LoadZone(name); err == nil {
				zone = userZone
			}
		}
	}
	formatting := l.formattingLocale
	if l.formattingLocaleFunc != nil {
		requested, err := l.formattingLocaleFunc(r, user)
		if err != nil {
			return nil, err
		}
		if requested != "" && i18n.CheckTag(requested) == nil {
			formatting = requested
		}
	}
	ctx := i18n.WithTimezone(i18n.WithLocale(r, locale), zone)
	if formatting != "" {
		ctx = i18n.WithFormattingLocale(ctx, formatting)
	}

	return ctx, nil
}

// updateLocale switches the panel to one of the locales that its user menu
// offers, PUT {panel}/locale with {"locale": "vi"}, which a guest reaches
// too, then goes back to the page it came from, whose unsaved input the
// renderer keeps. The browser keeps the choice in a cookie of the panel's
// path, and a logged-in user's goes to the panel's OnLocaleChanged as well.
// Another locale is invalid input on locale.
func (p *Panel[U]) updateLocale(r *web.Request) *web.Response {
	var input struct {
		Locale string `json:"locale"`
	}
	if err := r.ValidateInto(&input, rule.Field(&input.Locale, rule.Required, rule.Max(35))); err != nil {
		return web.Fail(err)
	}
	locale, ok := p.languages.offeredLocale(input.Locale)
	if !ok {
		return web.Invalid("locale", p.trans(r, "layout.user_menu.unknown_locale", nil))
	}
	if user := auth.User[U](r); user != nil && p.languages.onLocaleChanged != nil {
		if err := p.languages.onLocaleChanged(r, user, locale); err != nil {
			return web.Fail(err)
		}
	}
	chosen := cookie.Forever(i18n.LocaleCookie, locale)
	chosen.Path = p.path

	return web.Back().WithCookie(chosen)
}

// localeRoute registers the language switcher under route, in a panel whose
// user menu offers locales.
func (p *Panel[U]) localeRoute(route *routing.Router) *routing.Route {
	if len(p.languages.offered) == 0 {
		return nil
	}

	return route.Put("/locale", p.updateLocale)
}

// catalog returns the messages of the request's locale over en's.
func (l *languages[U]) catalog(ctx context.Context) catalog {
	if found, ok := l.catalogs[i18n.Locale(ctx)]; ok {
		return found
	}

	return l.catalogs[i18n.English]
}

// trans returns the message of key in the request's locale, with each :name
// placeholder replaced by its value in replace.
func (p *Panel[U]) trans(ctx context.Context, key string, replace map[string]string) string {
	return i18n.Replace(p.languages.translator.Message(i18n.Locale(ctx), key), replace)
}

// transChoice returns the form of the plural message key for count in the
// request's locale, with its :count replaced.
func (p *Panel[U]) transChoice(ctx context.Context, key string, count int) string {
	return i18n.Replace(p.languages.translator.Choice(i18n.Locale(ctx), key, count), map[string]string{"count": strconv.Itoa(count)})
}
