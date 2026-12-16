package halogen

import (
	"context"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
)

// Labels are a resource's slug and the labels that name its records, which
// derive from its model's declared name by the contract's naming rule unless
// the resource declares them. A label that a catalog gives holds its en
// message, and In reads it in a request's locale.
type Labels struct {
	// Slug is the resource's URL segment and ID: "blog-posts".
	Slug string
	// ModelLabel names one record: "blog post".
	ModelLabel string
	// PluralModelLabel names several: "blog posts".
	PluralModelLabel string
	// NavigationLabel is the sidebar's: "Blog Posts".
	NavigationLabel string

	catalog labelCatalog
}

type labelCatalog struct {
	model, plural, navigation *i18n.Label
}

func labelsOf(name string) Labels {
	derived := names.LabelsOf(name)

	return Labels{Slug: derived.Slug, ModelLabel: derived.Model, PluralModelLabel: derived.Plural, NavigationLabel: derived.Navigation}
}

// over returns l with the words that a relation manager's table names its records with.
func (l Labels) over(table bind.TableLabels) Labels {
	if table.Model != "" {
		l.ModelLabel, l.catalog.model = table.Model, table.ModelKey
	}
	if table.Plural != "" {
		l.PluralModelLabel, l.catalog.plural = table.Plural, table.PluralKey
	}

	return l
}

// In returns the labels in the locale of ctx, such as a request's: a label
// that a catalog gives reads in it, and words stay as they are.
func (l Labels) In(ctx context.Context) Labels {
	for text, label := range map[*string]*i18n.Label{&l.ModelLabel: l.catalog.model, &l.PluralModelLabel: l.catalog.plural, &l.NavigationLabel: l.catalog.navigation} {
		if label != nil {
			*text = label.Message(ctx)
		}
	}

	return l
}
