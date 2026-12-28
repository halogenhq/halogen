package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The page of record that the row of its resource's list opens for the user on ctx: its edit page, or else its View page,
// or "" for none.
func (r *resource) openURL(ctx context.Context, record any) (string, error) {
	verb, allowed := "edit", false
	var err error
	if !r.pages.withoutEdit {
		if allowed, err = isAllowed(r.authorize(ctx, schema.RecordAbilityUpdate, record)); err != nil {
			return "", err
		}
	}
	if !allowed {
		verb = "show"
		if allowed, err = isAllowed(r.authorizeViewPage(ctx, record)); !allowed {
			return "", err
		}
	}
	key, err := r.routeKeyOf(record)
	if err != nil {
		return "", err
	}

	return pageURL(ctx, r, verb, key)
}

// Whether the user on ctx may view record, or else update it, on a page or not.
func (r *resource) reaches(ctx context.Context, record any) (bool, error) {
	if allowed, err := isAllowed(r.authorize(ctx, schema.RecordAbilityView, record)); allowed || err != nil {
		return allowed, err
	}

	return isAllowed(r.authorize(ctx, schema.RecordAbilityUpdate, record))
}

// pageOf is the URL of the page where the user on ctx opens record, or nil for none.
func (e exposed) pageOf(ctx context.Context, record any) (*string, error) {
	// Without its parent's record, a nested resource has no pages.
	if record == nil || !e.resource.hasPages() || e.resource.isNested() && e.resource.nested.key == "" {
		return nil, nil
	}
	location, err := e.resource.openURL(ctx, record)
	if err != nil || location == "" {
		return nil, err
	}

	return &location, nil
}

// withPages puts into each of shown, the outcomes as the model reads them, the URL of the page of its record in keys, null
// for none.
func (e exposed) withPages(r *web.Request, keys []string, shown []map[string]jsontext.Value) error {
	records := map[string]any{}
	if e.resource.isStored() {
		for _, key := range keys {
			record, err := e.resource.find(r, key)
			if err != nil && web.StatusOf(err) != http.StatusNotFound {
				return err
			}
			if err == nil {
				records[key] = record
			}
		}
	} else {
		var err error
		if records, err = e.resource.selection(r, keys); err != nil {
			return err
		}
	}
	for i, key := range keys {
		location, err := e.pageOf(r, records[key])
		if err != nil {
			return err
		}
		if shown[i]["url"], err = json.Marshal(location); err != nil {
			return err
		}
	}

	return nil
}

// What gives the user on ctx a URL of record, or "" for none.
type recordURL func(r *resource, ctx context.Context, record any) (string, error)

// The URLs that urlOf gives records, by key, for those that the resource's query reaches.
func (r *resource) urlsOf(ctx context.Context, records []any, urlOf recordURL) (map[string]string, error) {
	keys := map[string]any{}
	for _, record := range records {
		key, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		keys[fmt.Sprint(key)] = key
	}
	if len(keys) == 0 {
		return nil, nil
	}
	reached, err := r.includingTrash(ctx).WhereIn(r.resolved.keyColumn, slices.Collect(maps.Values(keys))).Get(ctx)
	if err != nil {
		return nil, err
	}
	locations := map[string]string{}
	for _, record := range reached {
		key, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		location, err := urlOf(r, ctx, record)
		if err != nil {
			return nil, err
		}
		if location != "" {
			locations[fmt.Sprint(key)] = location
		}
	}

	return locations, nil
}

// A nested resource's pages need a parent record that the cell doesn't name.
func (p *panel) linkedResourceOf(model reflect.Type) (*resource, bool) {
	for _, resource := range p.resources {
		if resource.modelType() == model && !resource.isNested() && !resource.isStored() {
			return resource, true
		}
	}

	return nil, false
}

func (pg *resourcePages) linkCells(r *web.Request, listing recordList) error {
	list := pg.resource.resolved.list
	if len(list.RelatedLinks) == 0 && len(list.RelatedPeeks) == 0 || pg.panel.accounts.IsGuestRead(r) {
		return nil
	}
	table, err := pg.resource.tableFor(r)
	if err != nil {
		return err
	}
	if len(recordRows(listing.Records)) != len(listing.Rows) {
		return nil
	}
	for _, link := range table.list.RelatedLinks {
		err := pg.linkColumn(r, listing, link, (*resource).openURL, func(cell *schema.CellState, location string) { cell.URL = &location })
		if err != nil {
			return err
		}
	}
	for _, peek := range table.list.RelatedPeeks {
		err := pg.linkColumn(r, listing, peek.RelatedLink, peekURLOf(peek), func(cell *schema.CellState, location string) { cell.Peek = &location })
		if err != nil {
			return err
		}
	}

	return nil
}

func (pg *resourcePages) linkColumn(r *web.Request, listing recordList, link bind.RelatedLink, urlOf recordURL, set func(cell *schema.CellState, location string)) error {
	related, ok := pg.panel.linkedResourceOf(link.Model)
	if !ok {
		return nil
	}
	rows := recordRows(listing.Records)
	shown := map[int]any{}
	for i, record := range listing.Rows {
		if one := link.Related(record); one != nil && queryText(rows[i][link.Name]) != "" {
			shown[i] = one
		}
	}
	locations, err := related.urlsOf(r, slices.Collect(maps.Values(shown)), urlOf)
	if err != nil {
		return err
	}
	for i, one := range shown {
		key, err := related.recordKeyOf(one)
		if err != nil {
			return err
		}
		location, ok := locations[fmt.Sprint(key)]
		if !ok {
			continue
		}
		if err := withCell(rows[i], link.Name, func(cell *schema.CellState) { set(cell, location) }); err != nil {
			return err
		}
	}

	return nil
}

func withCell(row schema.ResourceRecord, column string, change func(cell *schema.CellState)) error {
	cells := map[string]schema.CellState{}
	if raw := row[schema.CellStates]; len(raw) > 0 {
		if err := json.Unmarshal(raw, &cells); err != nil {
			return err
		}
	}
	cell := cells[column]
	change(&cell)
	cells[column] = cell
	encoded, err := json.Marshal(cells)
	if err != nil {
		return err
	}
	row[schema.CellStates] = encoded

	return nil
}

func (p *panel) linkProblems(owner string, links []bind.RelatedLink) []error {
	var problems []error
	for _, link := range links {
		if _, ok := p.linkedResourceOf(link.Model); !ok {
			problems = append(problems, fmt.Errorf("halogen: %s: its %s column can't link to its related record: the panel has no resource of %s, or only one nested under a parent record. Drop URLToRelated, and add it back once `%s` wrote the resource, whose policy decides the page that the cell opens", owner, link.Name, link.Model, p.resourceCommand(link.Model)))
		}
	}

	return problems
}
