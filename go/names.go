package halogen

import (
	"cmp"
	"context"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
)

// Labels are a resource's slug and the labels that name its records, which
// derive from its model's declared name by the contract's naming rule unless
// the resource declares them. Each holds its English, and In reads it in a
// request's language.
type Labels struct {
	// Slug is the resource's URL segment and ID: "blog-posts".
	Slug string
	// ModelLabel names one record: "blog post".
	ModelLabel string
	// PluralModelLabel names several: "blog posts".
	PluralModelLabel string
	// NavigationLabel is the sidebar's: "Blog Posts".
	NavigationLabel string

	given givenLabels
}

// The labels that the resource declares with values or a count, beside their English.
type givenLabels struct {
	model, plural, navigation *i18n.Label
}

func labelsOf(name string) Labels {
	derived := names.LabelsOf(name)

	return Labels{Slug: derived.Slug, ModelLabel: derived.Model, PluralModelLabel: derived.Plural, NavigationLabel: derived.Navigation}
}

// over returns l with the words that a relation manager's table names its records with.
func (l Labels) over(table bind.TableLabels) Labels {
	if table.Model != "" {
		l.ModelLabel, l.given.model = table.Model, table.ModelKey
	}
	if table.Plural != "" {
		l.PluralModelLabel, l.given.plural = table.Plural, table.PluralKey
	}

	return l
}

// withDerived returns l with the labels that follow from another, as "articles" and "Articles" do from "article", each
// with a translation of its own.
func (l Labels) withDerived(isPluralSet, isNavigationSet bool) Labels {
	if !isPluralSet {
		l.PluralModelLabel, l.given.plural = names.Plural(l.ModelLabel), nil
	}
	if !isNavigationSet {
		l.NavigationLabel, l.given.navigation = names.Title(l.PluralModelLabel), nil
	}

	return l
}

// In returns the labels in the language of ctx, such as a request's.
func (l Labels) In(ctx context.Context) Labels {
	for text, label := range map[*string]*i18n.Label{&l.ModelLabel: l.given.model, &l.PluralModelLabel: l.given.plural, &l.NavigationLabel: l.given.navigation} {
		*text = cmp.Or(label, new(i18n.LabelOf(*text))).Message(ctx)
	}

	return l
}
