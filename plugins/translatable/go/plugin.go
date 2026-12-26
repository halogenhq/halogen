// Package translatable is the Translatable plugin of Halogen panels: the
// panel's translatable fields, columns and entries read and write their
// values through github.com/spatie/laravel-translatable-go, so each locale's
// value goes through the model's own mutator, accessor and fallback, and the
// package's TranslationHasBeenSetEvent reaches the application's listeners.
//
// The panel names its content locales, and a model is translated by the
// translatable.Model methods that it implements:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		ContentLocale("en", "English").
//		ContentLocale("vi", "Tiếng Việt").
//		Plugins(translatable.New[models.User]())
//
// The plugin installs the package, with its settings, so the application
// doesn't list it.
package translatable

import (
	"context"
	"fmt"
	"slices"

	spatie "github.com/spatie/laravel-translatable-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
)

// Plugin reads and writes the panel's translatable fields through the
// package.
type Plugin[U auth.Authenticatable] struct {
	configure []func(*spatie.Config)
}

// New returns the plugin, with the package's settings that configure
// changes after the environment's.
func New[U auth.Authenticatable](configure ...func(*spatie.Config)) *Plugin[U] {
	return &Plugin[U]{configure: configure}
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "translatable" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install installs the package with its settings, once for the application.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	return spatie.New(p.configure...).Register(app)
}

// Register gives the panel the package's translation driver.
func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.TranslationDriver(driver{})
}

type driver struct{}

var _ halogen.TranslationDriver = driver{}

func (driver) IsTranslatable(model any, column string) bool {
	translated, ok := model.(spatie.Model)

	return ok && slices.Contains(translated.TranslatableAttributes(), column)
}

// The package reads a value without saying which locale gave it, so this
// follows its order: the locale asked for, the model's fallback, else the
// package's, then with FallbackAny the first that the record holds.
func (driver) GetTranslation(ctx context.Context, record any, column, locale string, fallback bool) (any, string, bool, error) {
	model, err := modelOf(record)
	if err != nil {
		return nil, "", false, err
	}
	config := *spatie.From(ctx)
	if policy, ok := model.(spatie.FallbackPolicy); ok && !policy.UseTranslationFallback() {
		fallback = false
	}
	translations := spatie.For(model, config)
	held, err := translations.GetTranslations(column, nil)
	if err != nil {
		return nil, "", false, err
	}
	from := ""
	if _, ok := held[locale]; ok {
		from = locale
	} else if fallback {
		configured := config.FallbackLocale
		if own, ok := model.(spatie.FallbackLocale); ok {
			configured = own.TranslationFallbackLocale()
		}
		if _, ok := held[configured]; ok {
			from = configured
		} else if config.FallbackAny {
			locales, err := translations.TranslatedLocales(column)
			if err != nil {
				return nil, "", false, err
			}
			if len(locales) > 0 {
				from = locales[0]
			}
		}
	}
	if from == "" {
		return nil, "", false, nil
	}
	value, err := translations.GetTranslation(ctx, column, locale, fallback)

	return value, from, err == nil, err
}

func (driver) SetTranslation(ctx context.Context, record any, column, locale string, value any) error {
	model, err := modelOf(record)
	if err != nil {
		return err
	}

	return spatie.ForModel(ctx, model).SetTranslation(ctx, column, locale, value)
}

func (driver) ForgetTranslation(ctx context.Context, record any, column, locale string) error {
	model, err := modelOf(record)
	if err != nil {
		return err
	}

	return spatie.ForModel(ctx, model).ForgetTranslation(ctx, column, locale)
}

// The search reads no record, and so no model's own fallback.
func (driver) FallbackLocale(ctx context.Context) string {
	return spatie.From(ctx).FallbackLocale
}

func modelOf(record any) (spatie.Model, error) {
	model, ok := record.(spatie.Model)
	if !ok {
		return nil, fmt.Errorf("translatable: %T isn't a translatable.Model of github.com/spatie/laravel-translatable-go", record)
	}

	return model, nil
}
