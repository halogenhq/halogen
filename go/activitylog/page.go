package activitylog

import (
	"context"
	"encoding/json/v2"
	"errors"
	"maps"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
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
	resources   map[string]halogen.ActivityResource
	pages       map[string]halogen.ActivityPage
	projections map[string]*projection
}

func (l *Log[U]) listing(ctx context.Context, p halogen.ActivityPanel[U]) (*listing[U], bind.Table, error) {
	ids := db.Table(l.table).WhereEq("panel", p.Path).Select("user_id")
	actors, err := users(ctx, model.Query[U]().WhereIn(userKey[U](), ids))
	if err != nil {
		return nil, bind.Table{}, err
	}
	page := &listing[U]{panel: p, actors: actors, resources: map[string]halogen.ActivityResource{}, pages: map[string]halogen.ActivityPage{}, projections: map[string]*projection{}}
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
	for _, res := range p.Resources {
		if !res.Logged {
			continue
		}
		if allowed, err := allows(res.AuthorizeViewAny(ctx)); err != nil {
			return nil, bind.Table{}, err
		} else if !allowed {
			continue
		}
		labels := res.Labels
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
	for _, shown := range p.Pages {
		if !shown.Logged {
			continue
		}
		if allowed, err := allows(shown.Authorize(ctx)); err != nil {
			return nil, bind.Table{}, err
		} else if !allowed {
			continue
		}
		pr, err := projectPage(ctx, shown)
		if err != nil {
			return nil, bind.Table{}, err
		}
		page.pages[shown.Path], page.projections[shown.Path] = shown, pr
		resources = append(resources, schema.SelectOption{Value: shown.Path, Label: pr.label})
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

func allows(err error) (bool, error) {
	if _, denied := errors.AsType[*auth.Denial](err); denied {
		return false, nil
	}

	return err == nil, err
}

// Index renders the Activity page after the panel has checked its ability.
func (l *Log[U]) Index(r *web.Request, p halogen.ActivityPanel[U]) *web.Response {
	page, list, err := l.listing(r, p)
	if err != nil {
		return web.Fail(err)
	}
	query := bind.ParseQuery(r.URL.RawQuery, &list)
	q := db.Table(l.table).WhereEq("panel", p.Path)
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
	resource.IconNodes = icons.Of(resource)
	return inertia.RenderPage(pages.ActivityIndex{
		Resource: resource, Records: records, RecordURLs: links, Can: schema.RecordAbilities{}, Query: query,
	})
}

func (page *listing[U]) reach(ctx context.Context, chunk []Entry) (map[string]map[string]halogen.ActivityReach, error) {
	keys := map[string][]string{}
	for _, entry := range chunk {
		if entry.Resource == nil || entry.RecordKey == nil {
			continue
		}
		if _, known := page.resources[*entry.Resource]; known {
			slug := *entry.Resource
			if !slices.Contains(keys[slug], *entry.RecordKey) {
				keys[slug] = append(keys[slug], *entry.RecordKey)
			}
		}
	}
	result := map[string]map[string]halogen.ActivityReach{}
	for slug, ids := range keys {
		links, err := page.resources[slug].Reach(ctx, ids)
		if err != nil {
			return nil, err
		}
		result[slug] = links
	}
	return result, nil
}

func actorName[U auth.Authenticatable](ctx context.Context, p halogen.ActivityPanel[U], entry schema.ActivityEntry) string {
	name := entry.Actor.Name
	switch origin := entry.Origin; {
	case origin == nil:
		return name
	case origin.Kind == schema.ActivityOriginKindAPI:
		return p.Message(ctx, "activity.via_api", map[string]string{"name": name})
	case origin.Kind == schema.ActivityOriginKindAssistant:
		return p.Message(ctx, "activity.via_assistant", map[string]string{"name": name})
	case origin.Client == nil:
		return name
	default:
		return p.Message(ctx, "activity.via", map[string]string{"name": name, "client": *origin.Client})
	}
}

// Apply the offset only after policy checks: a hidden record must not shorten a page or tell that another follows.
func (page *listing[U]) records(r *web.Request, l *Log[U], q *db.Query, number, size int64) (schema.Records, schema.RecordURLs, error) {
	var rows []schema.ResourceRecord
	links := schema.RecordURLs{}
	skip := (number - 1) * size
	current := tenant(r)
read:
	for chunk, err := range q.ChunkByIDDesc[Entry](r, 100, "id") {
		if err != nil {
			return schema.Records{}, nil, err
		}
		reach, err := page.reach(r, chunk)
		if err != nil {
			return schema.Records{}, nil, err
		}
		sizes, err := l.batchSizes(r, page.panel.Path, chunk)
		if err != nil {
			return schema.Records{}, nil, err
		}
		for _, stored := range chunk {
			var pr *projection
			var link *string
			if stored.Resource != nil && stored.Event == pageSaved {
				saved, known := page.pages[*stored.Resource]
				// The page may hold its tenant's own settings.
				if !known || current != nil && (stored.Tenant == nil || *stored.Tenant != *current) {
					continue
				}
				pr = page.projections[saved.Path]
				// The profile page shows its viewer their own account alone.
				if saved.IsProfile && (stored.UserID == nil || *stored.UserID != auth.ID(r)) {
					stored.Changes.V = nil
				}
			} else if stored.Resource != nil {
				slug := *stored.Resource
				if _, known := page.resources[slug]; !known {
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
			if int64(len(rows)) == size {
				// A visible entry after the page's: NewSimple reads that
				// another page follows from the row past the page.
				rows = append(rows, nil)
				break read
			}
			entry, err := entryFor(r, page.panel, stored, pr, page.actors, sizes)
			if err != nil {
				return schema.Records{}, nil, err
			}
			entry.RecordURL = link
			item := row{ID: entry.ID, CreatedAt: stored.CreatedAt.UTC(), Event: entry.Event, Resource: entry.Resource, ResourceLabel: entry.ResourceLabel, RecordKey: entry.RecordKey, Label: entry.Label, Entry: entry}
			if entry.Actor != nil {
				item.Actor = new(actorName(r, page.panel, entry))
				item.UserID = stored.UserID
			}
			if entry.BatchSize != nil {
				item.Label = strings.ReplaceAll(page.panel.Choice(r, "activity.batch", int(*entry.BatchSize)), ":label", entry.Label)
			}
			data, err := json.Marshal(item)
			if err != nil {
				return schema.Records{}, nil, err
			}
			var row schema.ResourceRecord
			if err := json.Unmarshal(data, &row); err != nil {
				return schema.Records{}, nil, err
			}
			rows = append(rows, row)
			links[entry.ID] = link
		}
	}
	at := r.Page(int(size))
	at.Number = int(number)
	records, _, err := bind.PageRecords(pagination.NewSimple(rows, at).WithQueryString())

	return records, links, err
}
