package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// A managerOwner is the record whose page shows a relation manager, with its resource.
type managerOwner struct {
	resource *resource
	record   any
}

func (pg *resourcePages) tellDetached(ctx context.Context, record any) error {
	key, err := pg.resource.recordKeyOf(record)
	if err != nil {
		return err
	}

	return pg.tellLinks(ctx, nil, []string{fmt.Sprint(key)})
}

// tellLinks writes to the owner's timeline what a relation manager attached to it and detached through a join table, by
// the related records' keys. The writes of the related records tell of each of them there.
func (pg *resourcePages) tellLinks(ctx context.Context, attached, detached []string) error {
	p, owner := pg.panel, pg.managedBy
	if pg.manager == nil || !pg.manager.joins() || p.activity.log == nil || !owner.resource.hasActivityLog() || len(attached)+len(detached) == 0 {
		return nil
	}
	key, err := owner.resource.recordKeyOf(owner.record)
	if err != nil {
		return err
	}
	title, err := owner.resource.reportedTitle(ctx, owner.record)
	if err != nil {
		return err
	}
	change := FieldChange{Field: managerPrefix + pg.manager.name()}
	if change.Old, err = json.Marshal(append([]string{}, detached...)); err != nil {
		return err
	}
	if change.New, err = json.Marshal(append([]string{}, attached...)); err != nil {
		return err
	}
	titles, err := optionsOf(ctx, linkedInput(pg.manager, pg.resource), slices.Concat(attached, detached))
	if err != nil {
		return err
	}
	if len(titles) > 0 {
		change.Labels = map[string][]schema.SelectOption{change.Field: titles}
	}

	return p.recordActivity(ctx, Activity{
		Actor: auth.ID(ctx), Resource: owner.resource.logName(), RecordKey: fmt.Sprint(key), RecordTitle: strings.TrimSpace(title), Event: "updated", Changes: []FieldChange{change},
	})
}

func isLinked(change FieldChange) bool {
	return change.Label == "" && strings.HasPrefix(change.Field, managerPrefix)
}

// linkedInput names the records that a relation manager links, as a select of them would.
func linkedInput(manager *relationManager, related *resource) bind.Input {
	return bind.Input{Field: bind.Field{Column: managerPrefix + manager.name()}, Related: manager.relatedModel(), OptionLabels: func(ctx context.Context, scoped rows.Rows, keys []string) ([]schema.SelectOption, error) {
		of, err := keyFieldType(related.model.Type())
		parsed := bind.ParsedKeys(keys, of)
		if err != nil || len(parsed) == 0 {
			return nil, err
		}
		found, err := scoped.WhereIn(related.resolved.keyColumn, parsed).Get(ctx)
		if err != nil {
			return nil, err
		}
		titles := map[string]string{}
		for _, record := range found {
			key, err := related.recordKeyOf(record)
			if err != nil {
				return nil, err
			}
			if titles[fmt.Sprint(key)], err = related.reportedTitle(ctx, record); err != nil {
				return nil, err
			}
		}
		var options []schema.SelectOption
		for _, key := range keys {
			if title := titles[key]; title != "" {
				options = append(options, schema.SelectOption{Value: key, Label: title})
			}
		}

		return options, nil
	}}
}

// A shownManager is a relation manager whose related records the reader lists.
type shownManager struct {
	*relationManager
	label string
	input bind.Input
	shows func(owner any) bool
}

// isVisibleOn reports whether the manager shows on owner, or on any owner where that one is gone.
func (m shownManager) isVisibleOn(owner any) bool {
	if owner == nil {
		return m.visible == nil
	}

	return m.shows(owner)
}

func (r *resource) shownManagers(ctx context.Context) (map[string]shownManager, error) {
	p, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return nil, nil
	}
	shown := map[string]shownManager{}
	for _, entry := range r.relationManagers() {
		manager := entry.manager
		if !manager.joins() {
			continue
		}
		related, ok := p.resourceOf(manager.relatedModel())
		if !ok {
			continue
		}
		allowed, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if allowed {
			shown[managerPrefix+manager.name()] = shownManager{manager, manager.tab(ctx).Label, linkedInput(manager, related), func(owner any) bool {
				return manager.isVisibleFor(ctx, owner)
			}}
		}
	}

	return shown, nil
}
