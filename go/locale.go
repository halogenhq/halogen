package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cookie"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/assets"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
)

// A registeredCatalog is a catalog that the panel registered: plugin is the
// ID of the plugin whose Register did, whose catalog needs en alone, since a
// plugin can't know the locales of the panels that install it.
type registeredCatalog struct {
	catalog i18n.AnyCatalog
	plugin  string
}

type languages struct {
	locale               string
	localeFunc           func(r *web.Request, user auth.Authenticatable) (string, error)
	translations         []translation
	applicationCatalogs  []registeredCatalog
	catalogTranslations  []catalogTranslation
	timezone             string
	timezoneFunc         func(user auth.Authenticatable) string
	preferredLocaleFunc  func(ctx context.Context, user auth.Authenticatable) string
	formattingLocale     string
	formattingLocaleFunc func(r *web.Request, user auth.Authenticatable) (string, error)
	locales              []string
	onLocaleChanged      func(ctx context.Context, user auth.Authenticatable, locale string) error
	contentLocales       []contentLocale
	translationDriver    TranslationDriver

	// What Register sets up.
	translator  *messages.Translator
	panelLocale string
	zone        *time.Location
	modules     map[string]assets.Generated
	offered     []string
	// The host's catalog translations, by catalog name and by locale, which each request's and job's ctx carries.
	translated localize.Translations
}

type translation struct {
	locale  string
	catalog []byte
}

// Locale shows the panel in locale, a BCP 47 tag such as vi or pt-BR. It is
// en unless set. Halogen ships en and vi. Other languages need messages
// from Translations, or the panel fails to boot.
// <html lang dir> follows the locale, and the catalog's layout.direction
// message sets the direction, ltr or rtl.
func (p *Panel[U]) Locale(locale string) *Panel[U] {
	p.engine.checks.sets("Locale")
	p.engine.languages.locale = locale

	return p
}

// LocaleFunc picks each request's locale, such as from the user's settings
// or the Accept-Language header. A request whose locale is "", or has no
// messages, gets the panel's Locale. A tag without messages of its own takes
// its language's, as vi-VN takes vi's:
//
//	panel.LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
//		if user != nil {
//			return user.Locale, nil
//		}
//		return r.Header.Get("Accept-Language"), nil
//	})
func (p *Panel[U]) LocaleFunc(locale func(r *web.Request, user *U) (string, error)) *Panel[U] {
	p.engine.checks.sets("LocaleFunc")
	p.engine.languages.localeFunc = nil
	if locale != nil {
		p.engine.languages.localeFunc = func(r *web.Request, user auth.Authenticatable) (string, error) { return locale(r, users.As[U](user)) }
	}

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
//	panel.Locale("vi").Locales("vi", "en")
//
// The panel fails to boot when a locale isn't a language tag or has no
// messages, or when the locales leave out the panel's own.
func (p *Panel[U]) Locales(locales ...string) *Panel[U] {
	p.engine.languages.locales = locales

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
	p.engine.checks.sets("OnLocaleChanged")
	p.engine.languages.onLocaleChanged = nil
	if save != nil {
		p.engine.languages.onLocaleChanged = func(ctx context.Context, user auth.Authenticatable, locale string) error {
			return save(ctx, users.As[U](user), locale)
		}
	}

	return p
}

// Translations adds locale's messages, or rewords some of Halogen's: a JSON
// object from the keys of Halogen's en catalog to messages, such as
// {"resources.created": "Creado."}, which an application embeds:
//
//	//go:embed lang/es.json
//	var es []byte
//
//	panel.Translations("es", es)
//
// Omitted keys keep their translation or fall back to English.
//
// Two kinds of keys hold names of the application's own:
// validation.attributes.<column>, what the panel calls a column, and
// activity.event.<event>, what the activity log calls an event that the
// application records.
//
// The panel fails to boot when locale isn't a language
// tag, or catalog isn't an object of strings, or names another key that
// Halogen has no message for, as a misspelt key does.
func (p *Panel[U]) Translations(locale string, catalog []byte) *Panel[U] {
	p.engine.languages.translations = append(p.engine.languages.translations, translation{locale: locale, catalog: catalog})

	return p
}

// Catalog registers the application's own catalog, whose messages its code
// looks up with the catalog's Message in the request's locale. The panel
// needs en and each locale set by Locale, Locales or Translations. It fails
// to boot when the catalog lacks a required locale or the message of one of its
// keys, and when the catalog's messages name a key that it doesn't declare.
// A catalog that a plugin registers from its Register needs en alone: in a
// locale that it lacks, its keys read in en.
func (p *Panel[U]) Catalog(catalog i18n.AnyCatalog) *Panel[U] {
	plugin := ""
	if p.engine.checks.plugin != nil {
		plugin = p.engine.checks.plugin.id
	}
	catalogs := p.engine.languages.applicationCatalogs
	if i := slices.IndexFunc(catalogs, func(registered registeredCatalog) bool { return registered.catalog == catalog }); i >= 0 {
		if plugin == "" {
			catalogs[i].plugin = ""
		}
		return p
	}
	p.engine.languages.applicationCatalogs = append(catalogs, registeredCatalog{catalog: catalog, plugin: plugin})

	return p
}

// CatalogTranslations gives catalog, such as a plugin's, the messages of
// locale that the application keeps, as Laravel keeps a package's in
// lang/vendor/<package>/<locale>.json, in this panel alone: a locale that the
// catalog lacks, or the rewording of some of its messages, which the catalog,
// its labels and its counted messages read before their own:
//
//	//go:embed lang/vendor/halogen-backup/vi.json
//	var backupVi []byte
//
//	panel.CatalogTranslations(backup.Catalog, "vi", backupVi)
//
// The panel fails to boot when the JSON isn't an object of messages, when it
// names a key that the catalog doesn't declare, and when one of the panel's
// locales still lacks a message of the catalog's.
func (p *Panel[U]) CatalogTranslations(catalog i18n.AnyCatalog, locale string, messages []byte) *Panel[U] {
	p.engine.languages.catalogTranslations = append(p.engine.languages.catalogTranslations, catalogTranslation{catalog: catalog, locale: locale, messages: messages})

	return p
}

type catalogTranslation struct {
	catalog  i18n.AnyCatalog
	locale   string
	messages []byte
}

// Timezone shows and reads dates in the IANA time zone zone, such as
// Asia/Ho_Chi_Minh, whatever the browser's: the date and time columns and
// entries, and the pickers that set no zone of their own. It is UTC unless
// set. A host's code reads the request's zone with [i18n.Timezone]. The
// panel fails to boot when zone isn't a zone of the IANA database.
func (p *Panel[U]) Timezone(zone string) *Panel[U] {
	p.engine.checks.sets("Timezone")
	p.engine.languages.timezone = zone

	return p
}

// TimezoneFunc picks the time zone of each logged-in user, such as from
// their settings. A user whose zone is "", or isn't a zone of the IANA
// database, and a guest get the panel's Timezone:
//
//	panel.Timezone("Asia/Ho_Chi_Minh").TimezoneFunc(func(user *models.User) string { return user.Timezone })
func (p *Panel[U]) TimezoneFunc(zone func(user *U) string) *Panel[U] {
	p.engine.checks.sets("TimezoneFunc")
	p.engine.languages.timezoneFunc = nil
	if zone != nil {
		p.engine.languages.timezoneFunc = func(user auth.Authenticatable) string { return zone(users.As[U](user)) }
	}

	return p
}

// PreferredLocaleFunc picks the locale of a user whom a notification goes
// to, outside their own requests, as Laravel's HasLocalePreference:
// [Notification.SendToDatabase] and [Notification.Broadcast] word a
// notification in it. A user whose locale is "", or isn't one that the panel
// has messages for, gets the locale of the request or the job that sends it:
//
//	panel.PreferredLocaleFunc(func(ctx context.Context, user *models.User) string { return user.Locale })
func (p *Panel[U]) PreferredLocaleFunc(locale func(ctx context.Context, user *U) string) *Panel[U] {
	p.engine.checks.sets("PreferredLocaleFunc")
	p.engine.languages.preferredLocaleFunc = nil
	if locale != nil {
		p.engine.languages.preferredLocaleFunc = func(ctx context.Context, user auth.Authenticatable) string {
			// A notification goes to a user as the application found them, a model's value or a pointer to it.
			switch held := any(user).(type) {
			case *U:
				return locale(ctx, held)
			case U:
				return locale(ctx, &held)
			}

			return ""
		}
	}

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
	p.engine.checks.sets("FormattingLocale")
	p.engine.languages.formattingLocale = locale

	return p
}

// FormattingLocaleFunc picks each request's formatting locale, such as from
// the user's settings. A request whose locale is "", or isn't a BCP 47
// language tag, gets the panel's FormattingLocale, or else the request's
// locale.
func (p *Panel[U]) FormattingLocaleFunc(locale func(r *web.Request, user *U) (string, error)) *Panel[U] {
	p.engine.checks.sets("FormattingLocaleFunc")
	p.engine.languages.formattingLocaleFunc = nil
	if locale != nil {
		p.engine.languages.formattingLocaleFunc = func(r *web.Request, user auth.Authenticatable) (string, error) { return locale(r, users.As[U](user)) }
	}

	return p
}

// A translation of a catalog that the panel doesn't register checks nothing, so it fails the boot.
func (l *languages) catalogTranslated() (localize.Translations, []error) {
	translated := localize.Translations{}
	var problems []error
	for _, added := range l.catalogTranslations {
		name := added.catalog.Name()
		if !slices.ContainsFunc(l.applicationCatalogs, func(registered registeredCatalog) bool { return registered.catalog == added.catalog }) {
			problems = append(problems, fmt.Errorf("the %s catalog's %s translations are for a catalog that the panel doesn't register: add it with Catalog", name, added.locale))
			continue
		}
		var messages map[string]string
		if err := json.Unmarshal(added.messages, &messages); err != nil {
			problems = append(problems, fmt.Errorf("the panel's %s translations of the %s catalog aren't a JSON object of messages: %w", added.locale, name, err))
			continue
		}
		tag := strings.ReplaceAll(added.locale, "_", "-")
		if translated[name] == nil {
			translated[name] = map[string]map[string]string{}
		}
		if translated[name][tag] == nil {
			translated[name][tag] = map[string]string{}
		}
		maps.Copy(translated[name][tag], messages)
	}

	return translated, problems
}

func (l *languages) boot() []error {
	var problems []error
	translator, err := messages.New()
	if err != nil {
		return []error{err}
	}
	// Application labels cover the panel's configured languages, even when core ships more.
	locales := []string{i18n.English}
	for _, translation := range l.translations {
		if err := translator.Add(translation.locale, translation.catalog); err != nil {
			problems = append(problems, err)
		} else if tag, ok := translator.Negotiate(translation.locale); ok {
			locales = append(locales, tag)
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
		if err := localize.CheckTag(l.formattingLocale); err != nil {
			problems = append(problems, fmt.Errorf("the panel's formatting locale: %w", err))
		}
	}
	translated, translationProblems := l.catalogTranslated()
	problems = append(problems, translationProblems...)
	if attributes := translator.Attributes(); len(attributes) > 0 {
		translated[localize.Attributes] = attributes
	}
	if panelLocale != "" {
		locales = append(locales, panelLocale)
	}
	locales = append(locales, offered...)
	slices.Sort(locales)
	locales = slices.Compact(locales)
	for _, registered := range l.applicationCatalogs {
		catalog := registered.catalog
		if registered.plugin == "" {
			problems = append(problems, catalog.Problems(locales, translated[catalog.Name()])...)
			continue
		}
		for _, problem := range catalog.Problems([]string{i18n.English}, translated[catalog.Name()]) {
			problems = append(problems, fmt.Errorf("the %s plugin: %w", registered.plugin, problem))
		}
	}
	modules := map[string]assets.Generated{}
	for _, locale := range translator.Locales() {
		messages, err := json.Marshal(translator.Catalog(locale), json.Deterministic(true))
		if err != nil {
			problems = append(problems, err)
			continue
		}
		modules[locale] = assets.Generate(locale+".js", fmt.Appendf(nil, "export default %s;\n", messages))
	}
	l.translator, l.panelLocale, l.zone, l.modules, l.offered, l.translated = translator, panelLocale, zone, modules, offered, translated

	return problems
}

func offeredLocales(translator *messages.Translator, locales []string, locale, own string) ([]string, []error) {
	var problems []error
	var offered []string
	for _, requested := range locales {
		if err := localize.CheckTag(requested); err != nil {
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

func (l *languages) offeredLocale(requested string) (string, bool) {
	tag, ok := l.translator.Negotiate(requested)
	if !ok || !slices.Contains(l.offered, tag) {
		return "", false
	}

	return tag, true
}

// localize runs after the user's guard and before Inertia, which computes the shared props before the handler runs.
func (p *panel) localize(r *web.Request, next web.Next) *web.Response {
	ctx, err := p.languages.resolve(r, p.users.Current(r))
	if err != nil {
		return web.Fail(err)
	}

	return next(r.WithContext(asksOnce(p.forms(ctx, r.URL.RawQuery), r)))
}

func (l *languages) resolve(r *web.Request, user auth.Authenticatable) (context.Context, error) {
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
		if requested != "" && localize.CheckTag(requested) == nil {
			formatting = requested
		}
	}
	ctx := messages.With(localize.WithTranslations(i18n.WithTimezone(i18n.WithLocale(r, locale), zone), l.translated), l.translator)
	if formatting != "" {
		ctx = i18n.WithFormattingLocale(ctx, formatting)
	}

	return ctx, nil
}

// A guest switches the locale too, and an OnLocaleChanged hook keeps a user's choice beside the cookie.
func (p *panel) updateLocale(r *web.Request) *web.Response {
	var input struct {
		Locale string `json:"locale"`
	}
	if err := r.ValidateInto(&input, validate.Worded(rule.Field(&input.Locale, rule.Required, rule.Max(35)))...); err != nil {
		return web.Fail(err)
	}
	locale, ok := p.languages.offeredLocale(input.Locale)
	if !ok {
		return web.Invalid("locale", p.trans(r, "layout.user_menu.unknown_locale", nil))
	}
	if user := p.users.Current(r); user != nil && p.languages.onLocaleChanged != nil {
		if err := p.languages.onLocaleChanged(r, user, locale); err != nil {
			return web.Fail(err)
		}
	}
	chosen := cookie.Forever(localize.Cookie, locale)
	chosen.Path = p.path

	return web.Back().WithCookie(chosen)
}

func (p *panel) localeRoute(route *routing.Router) *routing.Route {
	if len(p.languages.offered) == 0 {
		return nil
	}

	return route.Put("/locale", p.updateLocale)
}

// The panel's path holds no tenant, so every tenant's pages, and those on a tenant's own domain, load the same module.
func (p *panel) catalogURL(ctx context.Context) string {
	return p.catalogURLOf(i18n.Locale(ctx))
}

func (p *panel) catalogURLOf(locale string) string {
	return p.catalogPath(locale) + "?id=" + p.languages.modules[locale].Hash()
}

func (p *panel) catalogPath(locale string) string {
	return p.basePath() + "/lang/" + locale + ".js"
}

func (p *panel) trans(ctx context.Context, key string, replace map[string]string) string {
	return localize.Replace(p.languages.translator.Message(i18n.Locale(ctx), key), replace)
}

func (p *panel) transChoice(ctx context.Context, key string, count int) string {
	return localize.Replace(p.languages.translator.Choice(i18n.Locale(ctx), key, count), map[string]string{"count": strconv.Itoa(count)})
}
