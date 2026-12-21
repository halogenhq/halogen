package halogen

import (
	"context"

	"go.laravel.com/config"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// EnvironmentIndicator is the mark of the environment that a panel runs in,
// which a function of [Panel.EnvironmentIndicatorFunc] returns: a badge with
// its label, and a line of its color along the top of the window.
type EnvironmentIndicator struct {
	label    string
	labelKey *i18n.Label
	color    schema.Color
}

// NewEnvironmentIndicator returns an indicator that names the environment
// label: words, or a key of a catalog in the request's locale.
func NewEnvironmentIndicator[T i18n.Words](label T) *EnvironmentIndicator {
	words, key := messages.WordsOf(label)

	return &EnvironmentIndicator{label: words, labelKey: key, color: schema.ColorInfo}
}

// EnvironmentIndicatorOf returns the indicator of environment: its name, such
// as "Staging", in red for production, amber for staging and blue for any
// other.
func EnvironmentIndicatorOf(environment config.Environment) *EnvironmentIndicator {
	indicator := NewEnvironmentIndicator(names.Headline(string(environment)))
	switch environment {
	case config.Production:
		return indicator.Color(schema.ColorDanger)
	case config.Staging:
		return indicator.Color(schema.ColorWarning)
	}

	return indicator
}

// Color sets the color of the badge and of the line, schema.ColorInfo unless
// set.
func (i *EnvironmentIndicator) Color(color schema.Color) *EnvironmentIndicator {
	i.color = color

	return i
}

func (i *EnvironmentIndicator) schema(ctx context.Context) schema.EnvironmentIndicator {
	label := i.label
	if i.labelKey != nil {
		label = i.labelKey.Message(ctx)
	}

	return schema.EnvironmentIndicator{Color: i.color, Label: label}
}

// EnvironmentIndicator names the application's environment, APP_ENV, on every
// page: a badge such as "Staging" in the top bar, and a line of its color
// along the top of the window. Staging is amber and any other environment
// blue. Production shows nothing, which [Panel.EnvironmentIndicatorFunc] can
// change.
func (p *Panel[U]) EnvironmentIndicator() *Panel[U] {
	return p.EnvironmentIndicatorFunc(func(environment config.Environment) *EnvironmentIndicator {
		if environment == config.Production {
			return nil
		}

		return EnvironmentIndicatorOf(environment)
	})
}

// EnvironmentIndicatorFunc marks the environments that indicator returns an
// [EnvironmentIndicator] for, production included, with its label and color,
// and none that it returns nil for:
//
//	panel.EnvironmentIndicatorFunc(func(environment config.Environment) *halogen.EnvironmentIndicator {
//		switch environment {
//		case config.Local:
//			return nil
//		case config.Production:
//			return halogen.NewEnvironmentIndicator("Live").Color(schema.ColorDanger)
//		}
//		return halogen.EnvironmentIndicatorOf(environment)
//	})
func (p *Panel[U]) EnvironmentIndicatorFunc(indicator func(environment config.Environment) *EnvironmentIndicator) *Panel[U] {
	p.engine.checks.sets("EnvironmentIndicator")
	p.engine.look.environment = indicator

	return p
}
