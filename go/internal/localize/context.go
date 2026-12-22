package localize

import (
	"context"
	"time"

	"go.laravel.com/log"
)

// The values are hidden, so they stay out of the logs, and the jobs that the request dispatches inherit them.
const (
	timezoneKey         = "halogen.timezone"
	formattingLocaleKey = "halogen.formatting_locale"
)

// WithTimezone returns a copy of ctx whose time zone is zone.
func WithTimezone(ctx context.Context, zone *time.Location) context.Context {
	return log.WithHidden(ctx, timezoneKey, zone.String())
}

// Timezone returns the name of the time zone of ctx, if it has one.
func Timezone(ctx context.Context) (string, bool) {
	return log.Hidden[string](ctx, timezoneKey)
}

// WithFormattingLocale returns a copy of ctx whose formatting locale is tag.
func WithFormattingLocale(ctx context.Context, tag string) context.Context {
	return log.WithHidden(ctx, formattingLocaleKey, tag)
}

// FormattingLocale returns the formatting locale of ctx, or "" for none.
func FormattingLocale(ctx context.Context) string {
	tag, _ := log.Hidden[string](ctx, formattingLocaleKey)

	return tag
}
