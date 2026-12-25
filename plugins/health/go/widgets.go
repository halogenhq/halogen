package health

import (
	"context"

	spatie "github.com/spatie/laravel-health-go"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

// HealthChecks shows a card for each check, with its last result and what it
// found.
type HealthChecks[U User] struct{}

// Content returns the cards.
func (HealthChecks[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	latest, err := spatie.From(ctx).Latest(ctx)
	if err != nil {
		return nil, err
	}
	var cards []*widgets.Stat
	if latest != nil {
		for _, check := range latest.CheckResults {
			cards = append(cards, card(ctx, check))
		}
	}

	return widgets.NewStatsOverview(cards...).EmptyState(
		widgets.NewEmptyState("No results yet").
			Description("The checks run when health:check does, or when you run them here.").
			Icon(schema.IconHeartPulse),
	), nil
}

func card(ctx context.Context, check spatie.Result) *widgets.Stat {
	icon, color := look(check.Status)
	stat := widgets.NewStat(checkLabel(ctx, check), checkSummary(ctx, check)).Icon(icon).Color(color)
	if message := checkMessage(ctx, check); message != "" {
		stat.Description(message)
	}

	return stat
}

func look(status spatie.Status) (schema.Icon, schema.Color) {
	switch status {
	case spatie.OK:
		return schema.IconCircleCheck, schema.ColorSuccess
	case spatie.Warning:
		return schema.IconTriangleExclamationPoint, schema.ColorWarning
	case spatie.Skipped:
		return schema.IconCircleMinus, schema.ColorGray
	default:
		return schema.IconCircleX, schema.ColorDanger
	}
}

// HealthSummary shows how many checks need attention on the home dashboard, whose
// card opens the Health page.
type HealthSummary[U User] struct{ page *halogen.Page[struct{}, U] }

// Content returns the card.
func (s HealthSummary[U]) Content(ctx context.Context, _ *widgets.Context[U, struct{}]) (*widgets.StatsOverview, error) {
	latest, err := spatie.From(ctx).Latest(ctx)
	if err != nil {
		return nil, err
	}
	url, err := s.page.URL(ctx)
	if err != nil {
		return nil, err
	}
	health := lang.Get(ctx, "Health")
	stat := widgets.NewStat(health, lang.Get(ctx, "No results yet"))
	if latest != nil {
		if found := problems(*latest); len(found) > 0 {
			stat = widgets.NewStat(lang.Get(ctx, "Checks that need attention"), len(found)).
				Description(labelsOf(ctx, found)).
				Color(schema.ColorDanger)
		} else {
			stat = widgets.NewStat(health, lang.Get(ctx, "All checks pass")).Color(schema.ColorSuccess)
		}
	}

	return widgets.NewStatsOverview(stat.Icon(schema.IconHeartPulse).URL(url)), nil
}
