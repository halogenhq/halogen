package health

import (
	"context"

	spatie "github.com/spatie/laravel-health-go"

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
		widgets.NewEmptyState(Catalog.Label(textNoResults)).
			Description(Catalog.Label(textNoResultsDescription)).
			Icon(schema.IconHeartPulse),
	), nil
}

// A card shows what the check measured, such as 3 ms, or else its status in
// words, as Healthy rather than the check's "ok".
func card(ctx context.Context, check spatie.Result) *widgets.Stat {
	icon, color := look(check.Status)
	value := check.ShortSummary
	// A run writes the status, as "ok", in place of a summary that a check
	// left empty.
	if value == "" || value == string(check.Status) {
		value = Catalog.Message(ctx, verdict(check.Status))
	}
	stat := widgets.NewStat(checkLabel(ctx, check), value).Icon(icon).Color(color)
	if check.NotificationMessage != "" {
		stat.Description(check.NotificationMessage)
	}

	return stat
}

func verdict(status spatie.Status) text {
	switch status {
	case spatie.OK:
		return textHealthy
	case spatie.Warning:
		return textWarning
	case spatie.Skipped:
		return textSkipped
	default:
		return textFailing
	}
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
	health := Catalog.Message(ctx, textHealth)
	stat := widgets.NewStat(health, Catalog.Message(ctx, textSummaryNoResults))
	if latest != nil {
		if found := problems(*latest); len(found) > 0 {
			stat = widgets.NewStat(Catalog.Message(ctx, textSummaryAttention), len(found)).
				Description(labelsOf(ctx, found)).
				Color(schema.ColorDanger)
		} else {
			stat = widgets.NewStat(health, Catalog.Message(ctx, textSummaryAllPass)).Color(schema.ColorSuccess)
		}
	}

	return widgets.NewStatsOverview(stat.Icon(schema.IconHeartPulse).URL(url)), nil
}
