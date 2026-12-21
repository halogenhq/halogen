package halogen

import (
	"context"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/config"

	"halogenhq.dev/halogen/schema"
)

func TestAPanelMarksEveryEnvironmentButProduction(t *testing.T) {
	everyone := func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }
	indicator := NewPanel("admin", everyone).EnvironmentIndicator().engine.look.environment
	if shown := indicator(config.Production); shown != nil {
		t.Errorf("production shows %q", shown.label)
	}
	if shown := indicator(config.Staging); shown == nil || shown.label != "Staging" {
		t.Errorf("staging shows %v", shown)
	}
}

func TestAnEnvironmentHasItsNameAndItsColor(t *testing.T) {
	for environment, want := range map[config.Environment]schema.EnvironmentIndicator{
		config.Local:      {Label: "Local", Color: schema.ColorInfo},
		config.Testing:    {Label: "Testing", Color: schema.ColorInfo},
		config.Staging:    {Label: "Staging", Color: schema.ColorWarning},
		config.Production: {Label: "Production", Color: schema.ColorDanger},
		"pre-release":     {Label: "Pre Release", Color: schema.ColorInfo},
	} {
		if got := EnvironmentIndicatorOf(environment).schema(t.Context()); got != want {
			t.Errorf("%s shows %+v, want %+v", environment, got, want)
		}
	}
}
