package halogen

import (
	"context"
	"encoding/json/v2"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/localize"
)

// The words of the labels that the panel declares and each of its languages reads in English. A language's file may
// translate words as they are, as "Blog" in Vietnamese.
func (p *panel) untranslated(ctx context.Context) ([]doctor.Locale, error) {
	var missing []doctor.Locale
	for _, locale := range slices.Compact(slices.Sorted(slices.Values(append([]string{p.languages.panelLocale}, p.languages.offered...)))) {
		if locale == i18n.English {
			continue
		}
		read, misses := localize.WithMisses(lang.WithLocale(p.developing(ctx), locale))
		if err := p.readLabels(read); err != nil {
			return nil, err
		}
		written := writtenIn(config.From(ctx).App.BasePath, locale)
		words := slices.DeleteFunc(misses.Texts(), func(text string) bool { return written[text] })
		if len(words) > 0 {
			slices.Sort(words)
			missing = append(missing, doctor.Locale{Locale: locale, Words: words})
		}
	}

	return missing, nil
}

func (p *panel) readLabels(ctx context.Context) error {
	for _, resource := range p.resources {
		if _, err := resource.developmentSchema(ctx); err != nil {
			return err
		}
		resource.navigation.group.Message(ctx)
		for _, entry := range resource.relationManagers() {
			entry.manager.tab(ctx)
		}
	}
	for _, page := range p.pages {
		page.pageTitle(ctx)
		message(ctx, page.subheading, page.subheadingKey)
		message(ctx, page.submitLabel, page.submitLabelKey)
		page.navigation.group.Message(ctx)
		if _, err := bind.ResolveAdjustments(ctx, forEveryone(page.adjustments)); err != nil {
			return err
		}
		if _, err := actionSchema(ctx, page.boundHeader); err != nil {
			return err
		}
	}
	for _, page := range p.customPages {
		if page.title != nil {
			page.title(ctx)
		}
		page.navigation.group.Message(ctx)
		if _, err := actionSchema(ctx, page.bound); err != nil {
			return err
		}
	}
	for _, dashboard := range p.dashboards {
		if _, err := dashboard.declaredFor(ctx); err != nil {
			return err
		}
		if _, err := bind.ResolveAdjustments(ctx, forEveryone(dashboard.form.Adjustments)); err != nil {
			return err
		}
		message(ctx, dashboard.navigationLabel, dashboard.navigationLabelKey)
		dashboard.navigationGroup.Message(ctx)
	}
	for _, cluster := range p.clusters() {
		message(ctx, cluster.title, cluster.titleKey)
		message(ctx, cluster.label, cluster.labelKey)
		cluster.group.Message(ctx)
	}
	for _, group := range p.shell.groups {
		group.Label.Message(ctx)
	}
	for _, item := range p.shell.items {
		message(ctx, item.Label, item.LabelKey)
		item.Group.Message(ctx)
	}
	for _, item := range slices.Concat(p.shell.menu...) {
		message(ctx, item.Label, item.LabelKey)
	}

	return nil
}

// The texts that the application's own file of locale, or of its language, holds a translation of, those that it
// translates as they are included. A server without the lang directory lists those too.
func writtenIn(basePath, locale string) map[string]bool {
	language, _, _ := strings.Cut(locale, "-")
	written := map[string]bool{}
	directory := filepath.Join(basePath, "lang")
	entries, err := os.ReadDir(directory)
	if err != nil {
		return written
	}
	for _, entry := range entries {
		name, isLanguage := strings.CutSuffix(entry.Name(), ".json")
		tag := strings.ReplaceAll(name, "_", "-")
		if !isLanguage || !strings.EqualFold(tag, locale) && !strings.EqualFold(tag, language) {
			continue
		}
		data, err := os.ReadFile(filepath.Join(directory, entry.Name()))
		if err != nil {
			continue
		}
		var texts map[string]any
		if json.Unmarshal(data, &texts) != nil {
			continue
		}
		for text, translation := range texts {
			if translation != "" {
				written[text] = true
			}
		}
	}

	return written
}
