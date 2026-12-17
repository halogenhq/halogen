package i18n

import (
	"context"
	"fmt"
	"sync"
	"time"

	"go.laravel.com/log"
	"go.laravel.com/web"
	"halogenhq.dev/halogen/internal/localize"
)

// The values are hidden, so they stay out of the logs, and the jobs that the request dispatches inherit them.
const (
	localeKey           = "halogen.locale"
	timezoneKey         = "halogen.timezone"
	formattingLocaleKey = "halogen.formatting_locale"
)

// ChosenLocale returns the locale that the user chose in the panel's user
// menu, which the browser keeps, or "" for none: what a panel's LocaleFunc
// reads for a guest, or for a user whose own setting is unset.
//
//	panel.LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
//		if user != nil && user.Locale != nil {
//			return *user.Locale, nil
//		}
//		return i18n.ChosenLocale(r), nil
//	})
func ChosenLocale(r *web.Request) string {
	return r.CookieValue(localize.Cookie)
}

// WithLocale returns a copy of ctx whose locale is tag.
func WithLocale(ctx context.Context, tag string) context.Context {
	return log.WithHidden(ctx, localeKey, tag)
}

// Locale returns the locale of ctx, such as a panel request's, whose
// messages its pages show: the one that the panel's Locale or LocaleFunc
// chose, or else en, as in a console command.
func Locale(ctx context.Context) string {
	if tag, ok := log.Hidden[string](ctx, localeKey); ok && tag != "" {
		return tag
	}

	return English
}

// WithTimezone returns a copy of ctx whose time zone is zone.
func WithTimezone(ctx context.Context, zone *time.Location) context.Context {
	return log.WithHidden(ctx, timezoneKey, zone.String())
}

// Timezone returns the time zone of ctx, such as a panel request's, which
// the panel shows and reads dates in: the one that the panel's Timezone or
// TimezoneFunc chose, or else UTC, as in a console command. A host's page
// buckets its records into the user's days with it, as the panel's columns
// show them:
//
//	day := date.Of(meetup.StartsAt.In(i18n.Timezone(r)))
func Timezone(ctx context.Context) *time.Location {
	if name, ok := log.Hidden[string](ctx, timezoneKey); ok {
		if zone, err := LoadZone(name); err == nil {
			return zone
		}
	}

	return time.UTC
}

// WithFormattingLocale returns a copy of ctx whose formatting locale is tag.
func WithFormattingLocale(ctx context.Context, tag string) context.Context {
	return log.WithHidden(ctx, formattingLocaleKey, tag)
}

// FormattingLocale returns the BCP 47 locale that ctx, such as a panel
// request's, writes its numbers, amounts of money and dates in, such as vi
// or en-GB: the one that the panel's FormattingLocale or
// FormattingLocaleFunc chose, or else its [Locale]. The renderer passes it
// to Intl.NumberFormat and Intl.DateTimeFormat.
func FormattingLocale(ctx context.Context) string {
	if tag, ok := log.Hidden[string](ctx, formattingLocaleKey); ok && tag != "" {
		return tag
	}

	return Locale(ctx)
}

var zones sync.Map

// LoadZone returns the time zone of the IANA database named name, such as
// Asia/Ho_Chi_Minh. Laravel for Go embeds the database in every
// application, so every name loads on a server that has none installed.
func LoadZone(name string) (*time.Location, error) {
	if zone, ok := zones.Load(name); ok {
		return zone.(*time.Location), nil
	}
	zone, err := time.LoadLocation(name)
	if err == nil && (name == "" || name == "Local") {
		err = fmt.Errorf("unknown time zone %q", name)
	}
	if err != nil {
		return nil, fmt.Errorf("%q isn't a time zone of the IANA database, such as \"Asia/Ho_Chi_Minh\": %w", name, err)
	}
	zones.Store(name, zone)

	return zone, nil
}
