package activitylog

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type row struct {
	ID            string               `json:"id"`
	CreatedAt     time.Time            `json:"created_at"`
	Actor         *string              `json:"actor"`
	UserID        *string              `json:"user_id"`
	Resource      *string              `json:"resource"`
	ResourceLabel *string              `json:"resource_label"`
	RecordKey     *string              `json:"record_key"`
	Event         string               `json:"event"`
	Label         string               `json:"label"`
	Entry         schema.ActivityEntry `json:"entry" db:"-"`
}

type listing[U auth.Authenticatable] struct {
	panel       halogen.ActivityPanel[U]
	actors      map[string]*U
	resources   map[string]halogen.ResourceActivityLog
	projections map[string]*projection
}

func (l *Log[U]) listing(ctx context.Context, p halogen.ActivityPanel[U]) (*listing[U], bind.Table, error) {
	ids := db.Table(l.table).WhereEq("panel", p.Path).Select("user_id")
	actors, err := users(ctx, model.Query[U]().WhereIn(userKey[U](), ids))
	if err != nil {
		return nil, bind.Table{}, err
	}
	page := &listing[U]{panel: p, actors: actors, resources: map[string]halogen.ResourceActivityLog{}, projections: map[string]*projection{}}
	tr := func(name string) string { return p.Message(ctx, "activity."+name, nil) }
	var people, resources, kinds []schema.SelectOption
	for id, user := range actors {
		actor, err := p.User(user)
		if err != nil {
			return nil, bind.Table{}, err
		}
		people = append(people, schema.SelectOption{Value: id, Label: actor.Name})
	}
	slices.SortFunc(people, func(a, b schema.SelectOption) int { return strings.Compare(a.Value, b.Value) })
	for _, event := range events {
		kinds = append(kinds, schema.SelectOption{Value: event, Label: tr("event." + event)})
	}
	for _, resource := range p.Resources {
		res, ok := resource.(halogen.ResourceActivityLog)
		if !ok || !res.HasActivityLog() {
			continue
		}
		if err := res.AuthorizeViewAny(ctx); err != nil {
			var denied *auth.Denial
			if errors.As(err, &denied) {
				continue
			}
			return nil, bind.Table{}, err
		}
		labels := res.Labels()
		page.resources[labels.Slug] = res
		resources = append(resources, schema.SelectOption{Value: labels.Slug, Label: labels.In(ctx).NavigationLabel})
		pr, err := project(ctx, res)
		if err != nil {
			return nil, bind.Table{}, err
		}
		page.projections[labels.Slug] = pr
		for _, name := range slices.Sorted(maps.Keys(pr.actions)) {
			if !slices.ContainsFunc(kinds, func(option schema.SelectOption) bool { return option.Value == name }) {
				kinds = append(kinds, schema.SelectOption{Value: name, Label: pr.actions[name]})
			}
		}
	}
	probe, r := bind.NewProbe[row]()
	var filters []table.Filter
	if len(people) > 0 {
		filters = append(filters, table.NewSelectFilter(&r.UserID).Label(tr("column.actor")).Options(people...).Multiple().Searchable())
	}
	if len(resources) > 0 {
		filters = append(filters, table.NewSelectFilter(&r.Resource).Label(tr("column.resource")).Options(resources...).Multiple())
	}
	filters = append(filters,
		table.NewSelectFilter(&r.Event).Label(tr("column.event")).Options(kinds...).Multiple(),
		table.NewDateFilter(&r.CreatedAt).Label(tr("column.time")),
	)
	bound, err := table.New(
		table.NewTextColumn(&r.CreatedAt).Label(tr("column.time")).Since(),
		table.NewTextColumn(&r.Actor).Label(tr("column.actor")),
		table.NewTextColumn(&r.Label).Label(tr("column.event")),
		table.NewTextColumn(&r.ResourceLabel).Label(tr("column.resource")),
		table.NewTextColumn(&r.RecordKey).Label(tr("column.record")).Searchable(),
	).Filters(filters...).SearchPlaceholder(tr("search")).EmptyStateHeading(tr("empty")).Paginated(25, 50, 100).BindTable(probe, "")
	return page, bound, err
}

// Index renders the Activity page after the panel has checked its ability.
func (l *Log[U]) Index(r *web.Request, p halogen.ActivityPanel[U]) *web.Response {
	page, list, err := l.listing(r, p)
	if err != nil {
		return web.Fail(err)
	}
	query := bind.ParseQuery(r.URL.RawQuery, &list)
	q := db.Table(l.table).WhereEq("panel", p.Path).OrderByDesc("id")
	if query.Search != nil {
		q = q.WhereEq("record_key", *query.Search)
	}
	for _, filter := range list.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok {
			continue
		}
		constraints, err := filter.Constrain(r, value)
		if err != nil {
			return web.Fail(err)
		}
		for _, c := range constraints {
			switch c.Op {
			case bind.ConstraintEq, bind.ConstraintIn:
				q = q.WhereIn(c.Column, c.Values)
			case bind.ConstraintGe:
				q = q.WhereGe(c.Column, c.Values[0])
			case bind.ConstraintLe:
				q = q.WhereLe(c.Column, c.Values[0])
			case bind.ConstraintBetween:
				q = q.WhereBetween(c.Column, c.Values[0], c.Values[1])
			}
		}
	}
	records, links, err := page.records(r, l, q, *query.Page, *query.PerPage)
	if err != nil {
		return web.Fail(err)
	}
	title := p.Message(r, "activity.title", nil)
	resource := schema.Resource{Slug: "activity", NavigationLabel: title, PluralModelLabel: title, ModelLabel: p.Message(r, "activity.entry", nil), RecordRouteKeyName: "id", Table: list.Schema}
	return inertia.RenderPage(pages.ActivityIndex{
		Resource: resource, Records: schema.Records{Simple: &records}, RecordURLs: links, Can: schema.RecordAbilities{}, Query: query,
	})
}

func (page *listing[U]) reach(ctx context.Context, chunk []Entry) (map[string]map[string]halogen.ActivityReach, error) {
	keys := map[string][]string{}
	for _, entry := range chunk {
		if entry.Resource != nil && entry.RecordKey != nil && page.resources[*entry.Resource] != nil {
			slug := *entry.Resource
			if !slices.Contains(keys[slug], *entry.RecordKey) {
				keys[slug] = append(keys[slug], *entry.RecordKey)
			}
		}
	}
	result := map[string]map[string]halogen.ActivityReach{}
	for slug, ids := range keys {
		links, err := page.resources[slug].ActivityReach(ctx, ids)
		if err != nil {
			return nil, err
		}
		result[slug] = links
	}
	return result, nil
}

// Apply the offset only after policy checks. A hidden record must not
// shorten a page or contribute to a count.
func (page *listing[U]) records(ctx context.Context, l *Log[U], q *db.Query, number, size int64) (schema.SimplePaginator, schema.RecordURLs, error) {
	records := schema.SimplePaginator{CurrentPage: number, PerPage: size}
	links := schema.RecordURLs{}
	offset := (number - 1) * size
	skip := offset
	current := tenant(ctx)
	const chunkSize = 100
	for {
		chunk, err := q.Limit(chunkSize).Get[Entry](ctx)
		if err != nil {
			return records, nil, err
		}
		reach, err := page.reach(ctx, chunk)
		if err != nil {
			return records, nil, err
		}
		sizes, err := l.batchSizes(ctx, page.panel.Path, chunk)
		if err != nil {
			return records, nil, err
		}
		for _, stored := range chunk {
			var pr *projection
			var link *string
			if stored.Resource != nil {
				slug := *stored.Resource
				if page.resources[slug] == nil {
					continue
				}
				if stored.RecordKey != nil {
					record, visible := reach[slug][*stored.RecordKey]
					if !visible || record.Gone && current != nil && (stored.Tenant == nil || *stored.Tenant != *current) {
						continue
					}
					link = record.URL
					pr = page.projections[slug]
				}
			}
			if skip > 0 {
				skip--
				continue
			}
			entry, err := entryFor(ctx, page.panel, stored, pr, page.actors, sizes)
			if err != nil {
				return records, nil, err
			}
			entry.RecordURL = link
			item := row{ID: entry.ID, CreatedAt: stored.CreatedAt.UTC(), Event: entry.Event, Resource: entry.Resource, ResourceLabel: entry.ResourceLabel, RecordKey: entry.RecordKey, Label: entry.Label, Entry: entry}
			if entry.Actor != nil {
				item.Actor = &entry.Actor.Name
				item.UserID = stored.UserID
			}
			if entry.BatchSize != nil {
				item.Label = strings.ReplaceAll(page.panel.Choice(ctx, "activity.batch", int(*entry.BatchSize)), ":label", entry.Label)
			}
			data, err := json.Marshal(item)
			if err != nil {
				return records, nil, err
			}
			var row schema.ResourceRecord
			if err := json.Unmarshal(data, &row); err != nil {
				return records, nil, err
			}
			records.Data = append(records.Data, row)
			links[entry.ID] = link
			if int64(len(records.Data)) >= size {
				records.NextPageURL = new(fmt.Sprintf("?page=%d", number+1))
				break
			}
		}
		if len(chunk) < chunkSize || records.NextPageURL != nil {
			break
		}
		q = q.WhereLt("id", chunk[len(chunk)-1].ID)
	}
	if len(records.Data) > 0 {
		records.From = new(offset + 1)
		records.To = new(offset + int64(len(records.Data)))
	}
	if number > 1 {
		records.PrevPageURL = new(fmt.Sprintf("?page=%d", number-1))
	}
	return records, links, nil
}
