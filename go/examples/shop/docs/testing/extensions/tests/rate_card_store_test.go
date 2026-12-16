package tests

import (
	"cmp"
	"context"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"shop/models"
)

// rateCards stands in for the shipping service, whose cards the store reads.
type rateCards []RateCard

func (rateCards) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"service", "zone"}, Searchable: true}
}

func (s rateCards) Records(_ context.Context, q halogen.SourceQuery, _ *models.User) (halogen.SourcePage[RateCard], error) {
	var found []RateCard
	for _, card := range s {
		if strings.Contains(card.Service, strings.ToLower(q.Search)) {
			found = append(found, card)
		}
	}
	slices.SortFunc(found, func(a, b RateCard) int {
		for _, level := range q.Sort {
			order := cmp.Compare(a.Service, b.Service)
			if level.Name == "zone" {
				order = cmp.Compare(a.Zone, b.Zone)
			}
			if level.Descending {
				order = -order
			}
			if order != 0 {
				return order
			}
		}
		return cmp.Compare(a.Service, b.Service)
	})
	total := len(found)
	start := min(q.Offset(), total)

	return halogen.SourcePage[RateCard]{Rows: found[start:min(start+q.PerPage, total)], Total: &total}, nil
}

func (s rateCards) Find(_ context.Context, key string, _ *models.User) (*RateCard, error) {
	for _, card := range s {
		if card.Service == key {
			return &card, nil
		}
	}

	return nil, nil
}

func TestTheRateCardsConform(t *testing.T) {
	admin := &models.User{ID: 1, Role: models.RoleAdmin}
	store := rateCards{
		{Service: "dhl-express", Zone: "international"},
		{Service: "ups-ground", Zone: "domestic"},
		{Service: "usps-priority", Zone: "domestic"},
	}

	halogentest.AssertStoreConforms(t, t.Context(), store, fixtures(admin))
}
