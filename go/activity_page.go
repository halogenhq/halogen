package halogen

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"fmt"
	"iter"
	"maps"
	"net/url"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/pagination"
	"go.laravel.com/routing"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"
)

const (
	activitySlug = "activity"
	// The store can't ask the policies, so the page reads the entries in chunks and keeps those that its reader may see.
	activityChunk = 100
	activityActor = "user_id"
	// A check of the tenant may cost a query, so a search asks it of this many of the people whom it finds.
	memberChecks = 200
	// As long as it has nobody to offer, it goes on up to this many.
	maxMemberChecks = 1000
)

type activityRow struct {
	ID        string    `json:"id"`
	CreatedAt time.Time `json:"created_at"`
	Actor     *string   `json:"actor"`
	UserID    *string   `json:"user_id"`
	Resource  *string   `json:"resource"`
	// The record's title, or its key, or else the resource or the page that the entry is about.
	Record     *string              `json:"record"`
	RecordKind *string              `json:"record_kind"`
	RecordKey  *string              `json:"record_key"`
	Event      string               `json:"event"`
	Label      string               `json:"label"`
	Entry      schema.ActivityEntry `json:"entry" db:"-"`
	// The filter of the logins, which no row holds.
	Logins bool `json:"logins,omitzero"`
}

var loginEvents = []string{"logged_in", "logged_out"}

// What the page's reader may see entries of, by name in the log and by path.
type activityListing struct {
	panel       *panel
	resources   map[string]*resource
	projections map[string]*activityProjection
	// What the filter by resource calls each.
	labels map[string]string
	// The labels of the panel's own actions.
	actions map[string]runLabel
	members tenantMembers
}

// Whether each user, by key, may access the request's tenant, asked once.
type tenantMembers map[string]bool

func (m tenantMembers) has(ctx context.Context, p *panel, user auth.Authenticatable) (bool, error) {
	current, ok := tenantOf(ctx)
	if p.tenancy == nil || !ok {
		return true, nil
	}
	if user == nil {
		return false, nil
	}
	key := user.AuthIdentifier()
	if member, asked := m[key]; asked {
		return member, nil
	}
	member, err := p.tenancy.isMember(ctx, user, current.Record)
	if err != nil {
		return false, err
	}
	m[key] = member

	return member, nil
}

func (p *panel) activityRoute(route *routing.Router) {
	if p.activity.page == nil {
		return
	}
	opened := func(handle func(*web.Request) *web.Response) func(*web.Request) *web.Response {
		return func(r *web.Request) *web.Response {
			if err := p.activity.page.Check(r); err != nil {
				return web.Fail(err)
			}

			return handle(r)
		}
	}
	route.Get("/"+activitySlug, opened(p.activityIndex)).Name(activitySlug + ".index")
	route.Get("/"+activitySlug+"/filters/"+activityActor+"/options", opened(p.activityActors)).Name(activitySlug + ".actors.options")
	if p.activity.export == nil {
		return
	}
	exported := func(handle func(*web.Request) *web.Response) func(*web.Request) *web.Response {
		return opened(func(r *web.Request) *web.Response {
			if err := p.activity.export.Check(r); err != nil {
				return web.Fail(err)
			}

			return handle(r)
		})
	}
	route.Post("/"+activitySlug+"/exports", exported(p.storeActivityExport)).Name(activitySlug + "." + exportsRoute + ".store")
	route.Get("/"+activitySlug+"/exports/stream", exported(p.streamActivityExport)).Name(activitySlug + "." + exportsRoute + ".stream")
}

// The options of the page's filter by user, as a resource's filters answer theirs.
func (p *panel) activityActors(r *web.Request) *web.Response {
	asked := optionsQueryOf(r)
	var found []schema.SelectOption
	var err error
	if len(asked.Values) > 0 {
		found, err = p.chosenActors(r, tenantMembers{}, asked.Values)
	} else {
		found, err = p.foundActors(r, asked.Search)
	}
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// The first people by name whose name holds search, whom the filter by user offers.
func (p *panel) foundActors(ctx context.Context, search string) ([]schema.SelectOption, error) {
	actors, err := p.activity.log.actors(ctx, p.rowsPath())
	if err != nil {
		return nil, err
	}
	type person struct {
		name   string
		user   auth.Authenticatable
		option schema.SelectOption
	}
	var people []person
	for _, user := range actors {
		option, err := p.actorOption(ctx, user)
		if err != nil {
			return nil, err
		}
		if name := strings.ToLower(option.Label); strings.Contains(name, strings.ToLower(search)) {
			people = append(people, person{name, user, option})
		}
	}
	slices.SortFunc(people, func(a, b person) int {
		return cmp.Or(cmp.Compare(a.name, b.name), cmp.Compare(a.option.Value, b.option.Value))
	})
	var found []schema.SelectOption
	members := tenantMembers{}
	for i, person := range people[:min(len(people), maxMemberChecks)] {
		if len(found) == optionsLimit || i >= memberChecks && len(found) > 0 {
			break
		}
		if member, err := members.has(ctx, p, person.user); err != nil {
			return nil, err
		} else if member {
			found = append(found, person.option)
		}
	}

	return found, nil
}

// Those of the users keys whom the filter offers: they have an entry, and may access the tenant.
func (p *panel) chosenActors(ctx context.Context, members tenantMembers, keys []string) ([]schema.SelectOption, error) {
	actors, err := p.activity.log.actors(ctx, p.rowsPath())
	if err != nil {
		return nil, err
	}
	var chosen []schema.SelectOption
	for _, user := range actors {
		if !slices.Contains(keys, user.AuthIdentifier()) {
			continue
		}
		if member, err := members.has(ctx, p, user); err != nil {
			return nil, err
		} else if !member {
			continue
		}
		option, err := p.actorOption(ctx, user)
		if err != nil {
			return nil, err
		}
		chosen = append(chosen, option)
	}

	return chosen, nil
}

func (p *panel) actorOption(ctx context.Context, user auth.Authenticatable) (schema.SelectOption, error) {
	actor, err := p.panelUser(ctx, user)

	return schema.SelectOption{Value: user.AuthIdentifier(), Label: actor.Name}, err
}

func (p *panel) activityIndex(r *web.Request) *web.Response {
	asked, err := p.activityAsked(r, r.URL.RawQuery)
	if err != nil {
		return web.Fail(err)
	}
	records, links, err := asked.listing.records(r, asked.query, max(1, optional.Value(asked.state.Page)), int64(asked.list.PageSize(asked.state)))
	if err != nil {
		return web.Fail(err)
	}
	if asked.list.Schema.Exporter, err = p.activityExporter(r); err != nil {
		return web.Fail(err)
	}
	resource := schema.Resource{
		Slug: activitySlug, NavigationLabel: p.trans(r, "activity.title", nil), ModelLabel: p.trans(r, "activity.entry", nil), PluralModelLabel: p.trans(r, "activity.entries", nil),
		RecordRouteKeyName: "id", Table: asked.list.Schema,
	}
	resource.IconNodes = icons.Of(resource)

	return pages.Render(pages.ActivityIndex{Resource: resource, Records: records, RecordURLs: links, RecordIconNodes: icons.Of(records), Query: asked.state}, nil)
}

// An askedActivity is what a query string asks of the log.
type askedActivity struct {
	listing *activityListing
	list    bind.Table
	state   schema.TableQuery
	query   ActivityQuery
}

func (p *panel) activityAsked(ctx context.Context, rawQuery string) (askedActivity, error) {
	sent, _ := url.ParseQuery(rawQuery)
	listing, list, err := p.activityListing(ctx, sent.Get("filter[record_key]"))
	if err != nil {
		return askedActivity{}, err
	}
	query := bind.ParseQuery(rawQuery, &list)
	asked := ActivityQuery{
		Panel: p.rowsPath(), Resources: append(slices.Sorted(maps.Keys(listing.projections)), activitySlug), WithoutRecord: true,
		Search: optional.Value(query.Search), Limit: activityChunk,
	}
	if key, ok := tenancy.Key[any](ctx); ok {
		asked.Tenant = fmt.Sprint(key)
		for slug, shared := range listing.resources {
			if shared.spansTenants() {
				asked.SharedResources = append(asked.SharedResources, slug)
			}
		}
		slices.Sort(asked.SharedResources)
	}
	for _, filter := range list.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok {
			continue
		}
		if filter.Name == activityActor && value.Fields == nil {
			chosen, err := p.chosenActors(ctx, listing.members, append([]string{value.Value}, value.Values...))
			if err != nil {
				return askedActivity{}, err
			}
			asked.Actors = make([]string, len(chosen))
			for i, actor := range chosen {
				asked.Actors[i] = actor.Value
			}
			continue
		}
		constraints, err := filter.Constrain(ctx, value)
		if err != nil {
			return askedActivity{}, err
		}
		for _, constraint := range constraints {
			narrowActivity(&asked, constraint)
		}
	}

	return askedActivity{listing, list, query, asked}, nil
}

// recordKey is the key that the query filters by, as a record's timeline links here, which the table then offers as its
// one choice.
func (p *panel) activityListing(ctx context.Context, recordKey string) (*activityListing, bind.Table, error) {
	listing := &activityListing{panel: p, resources: map[string]*resource{}, projections: map[string]*activityProjection{}, labels: map[string]string{}, members: tenantMembers{}}
	tr := func(name string) string { return p.trans(ctx, "activity."+name, nil) }
	var resources, kinds []form.SelectOption
	offer := func(path, label string) {
		resources = append(resources, form.Option(path, label))
		listing.labels[path] = label
	}
	reorders := false
	for _, written := range writeEvents {
		kinds = append(kinds, form.Option(written.event, tr("event."+written.event)))
	}
	for _, event := range securityEvents {
		kinds = append(kinds, form.Option(event, tr("event."+event)))
	}
	ran := func(actions map[string]runLabel) {
		for _, name := range slices.Sorted(maps.Keys(actions)) {
			if !slices.ContainsFunc(kinds, func(option form.SelectOption) bool { return option.Value == name }) {
				kinds = append(kinds, form.Option(name, p.runLabel(ctx, name, actions[name])))
			}
		}
	}
	for _, logged := range p.resources {
		if !logged.hasActivityLog() {
			continue
		}
		if allowed, err := isAllowed(logged.authorizeViewAny(ctx)); err != nil {
			return nil, bind.Table{}, err
		} else if !allowed {
			continue
		}
		pr, err := logged.activityProjection(ctx)
		if err != nil {
			return nil, bind.Table{}, err
		}
		name := logged.logName()
		listing.resources[name], listing.projections[name] = logged, pr
		reorders = reorders || logged.resolved.list.Reorder != nil
		offer(name, logged.Labels().In(ctx).NavigationLabel)
		ran(pr.actions)
	}
	for _, page := range p.loggedPages() {
		if allowed, err := isAllowed(page.allows(ctx)); err != nil {
			return nil, bind.Table{}, err
		} else if !allowed {
			continue
		}
		pr, err := page.projection(ctx)
		if err != nil {
			return nil, bind.Table{}, err
		}
		listing.projections[page.path] = pr
		offer(page.path, pr.label)
		ran(pr.actions)
	}
	if p.activity.export != nil {
		offer(activitySlug, tr("title"))
	}
	if reorders {
		kinds = slices.Insert(kinds, len(writeEvents)+len(securityEvents), form.Option(reorderEvent, tr("event."+reorderEvent)))
	}
	own, err := p.ownActionLabels(ctx)
	if err != nil {
		return nil, bind.Table{}, err
	}
	listing.actions = own
	ran(listing.actions)
	probe, row := bind.NewProbe[activityRow]()
	filters := []table.Filter{table.NewQuerySelectFilter(activityActor).Label(tr("column.actor")).Multiple().
		SearchResultsFunc(p.foundActors).
		OptionLabelsFunc(func(ctx context.Context, keys []string) ([]schema.SelectOption, error) {
			return p.chosenActors(ctx, listing.members, keys)
		})}
	if len(resources) > 0 {
		filters = append(filters, table.NewSelectFilter(&row.Resource).Label(tr("column.resource")).Options(resources...).Multiple())
	}
	filters = append(filters,
		table.NewSelectFilter(&row.Event).Label(tr("column.event")).Options(kinds...).Multiple(),
		table.NewTernaryFilter(&row.Logins).Label(tr("logins.label")).TrueLabel(tr("logins.only")).FalseLabel(tr("logins.hidden")).Default(false),
		table.NewDateFilter(&row.CreatedAt).Label(tr("column.time")),
	)
	if recordKey != "" {
		filters = append(filters, table.NewSelectFilter(&row.RecordKey).Label(tr("column.record")).Options(form.Option(recordKey, recordKey)))
	}
	bound, err := table.New(
		table.NewTextColumn(&row.Label).Label(tr("column.event")).CardTitle(),
		table.NewTextColumn(&row.Record).Label(tr("column.record")).Description(&row.RecordKind).Searchable().CardDescription(),
		table.NewTextColumn(&row.Actor).Label(tr("column.actor")).Wrap().CardMeta(),
		table.NewTextColumn(&row.CreatedAt).Label(tr("column.time")).Since().CardMeta(),
	).Filters(filters...).SearchPlaceholder(tr("search")).EmptyStateHeading(tr("empty")).Paginated(25, 50, 100).BindTable(probe, "")

	return listing, bound, err
}

func narrowActivity(query *ActivityQuery, constraint bind.Constraint) {
	switch constraint.Op {
	case bind.ConstraintGe:
		query.From = constraint.Values[0].(time.Time)
	case bind.ConstraintLe:
		query.Until = constraint.Values[0].(time.Time)
	case bind.ConstraintBetween:
		query.From, query.Until = constraint.Values[0].(time.Time), constraint.Values[1].(time.Time)
	case bind.ConstraintEq, bind.ConstraintIn:
		if constraint.Column == "logins" {
			if constraint.Values[0] == true {
				keepEvents(query, loginEvents)
			} else {
				query.WithoutEvents = loginEvents
			}
			return
		}
		values := make([]string, len(constraint.Values))
		for i, value := range constraint.Values {
			values[i] = fmt.Sprint(value)
		}
		switch constraint.Column {
		case "event":
			keepEvents(query, values)
		case "record_key":
			query.RecordKey = values[0]
		case "resource":
			query.Resources, query.WithoutRecord = values, false
		}
	}
}

func keepEvents(query *ActivityQuery, events []string) {
	if len(query.Events) == 0 {
		query.Events = events
		return
	}
	query.Events = slices.DeleteFunc(slices.Clone(query.Events), func(event string) bool { return !slices.Contains(events, event) })
	if len(query.Events) == 0 {
		query.Resources, query.WithoutRecord = nil, false
	}
}

// Apply the offset only after policy checks: a hidden record must not shorten a page or tell that another follows.
func (l *activityListing) records(r *web.Request, query ActivityQuery, number, size int64) (schema.Records, schema.RecordURLs, error) {
	var shown []shownRow
	links := schema.RecordURLs{}
	skip := (number - 1) * size
	follows := false
	for of, err := range l.seen(r, query) {
		if err != nil {
			return schema.Records{}, nil, err
		}
		if skip > 0 {
			skip--
			continue
		}
		if follows = int64(len(shown)) == size; follows {
			break
		}
		shown = append(shown, of)
		links[of.stored.id] = of.link
	}
	entries, err := l.rows(r, shown)
	if err != nil {
		return schema.Records{}, nil, err
	}
	rows := make([]schema.ResourceRecord, len(entries))
	for i, entry := range entries {
		data, err := json.Marshal(entry)
		if err == nil {
			err = json.Unmarshal(data, &rows[i])
		}
		if err != nil {
			return schema.Records{}, nil, err
		}
	}
	if follows {
		// NewSimple reads that another page follows from the row past the page.
		rows = append(rows, nil)
	}
	at := r.Page(int(size))
	at.Number = int(number)
	records, _, err := bind.PageRecords(pagination.NewSimple(rows, at).WithQueryString())

	return records, links, err
}

// seen returns the entries of query that the reader sees, newest first.
func (l *activityListing) seen(ctx context.Context, query ActivityQuery) iter.Seq2[shownRow, error] {
	return func(yield func(shownRow, error) bool) {
		// A filter by nobody whom it offers matches nothing.
		if query.Actors != nil && len(query.Actors) == 0 {
			return
		}
		for {
			chunk, err := l.panel.activity.log.list(ctx, query)
			if err != nil {
				yield(shownRow{}, err)
				return
			}
			reached, err := l.reach(ctx, chunk)
			if err != nil {
				yield(shownRow{}, err)
				return
			}
			for _, stored := range chunk {
				of, isSeen, err := l.shownTo(ctx, query, stored, reached[stored.Resource])
				if (isSeen || err != nil) && !yield(of, err) || err != nil {
					return
				}
			}
			if len(chunk) < query.Limit {
				return
			}
			query.Before = chunk[len(chunk)-1].id
		}
	}
}

// shownTo returns stored as the reader sees it, of whose resource they reach records, and whether they do.
func (l *activityListing) shownTo(ctx context.Context, query ActivityQuery, stored storedActivity, records map[string]reachedRecord) (shownRow, bool, error) {
	if l.panel.isUncertain(stored) {
		return shownRow{}, false, nil
	}
	pr, listed := l.projections[stored.Resource]
	elsewhere := query.Tenant != "" && stored.Tenant != query.Tenant
	record, reached := records[stored.RecordKey]
	switch {
	case stored.RecordKey != "":
		if !reached || record.Gone && elsewhere {
			return shownRow{}, false, nil
		}
	case stored.Resource != "":
		if !listed && stored.Resource != activitySlug || elsewhere {
			return shownRow{}, false, nil
		}
		// The profile page shows its viewer their own account alone.
		if stored.Event == pageSaved && l.panel.isProfile(stored.Resource) && stored.Actor != auth.ID(ctx) {
			stored.Changes = nil
		}
	// A login belongs to no tenant, but its user may access some.
	case stored.Tenant == "" && elsewhere:
		if member, err := l.members.has(ctx, l.panel, stored.user); err != nil || !member {
			return shownRow{}, false, err
		}
	case elsewhere:
		return shownRow{}, false, nil
	}
	if pr == nil || !pr.showsTitles {
		stored.RecordTitle = ""
	}
	// The store finds a title that the reader may not see, which a match would tell them.
	if query.Search != "" && stored.RecordTitle == "" && stored.RecordKey != query.Search {
		return shownRow{}, false, nil
	}

	return shownRow{stored, pr, record.URL, record.record}, true, nil
}

func (l *activityListing) reach(ctx context.Context, chunk []storedActivity) (map[string]map[string]reachedRecord, error) {
	keys := map[string][]string{}
	for _, entry := range chunk {
		if entry.RecordKey != "" && !slices.Contains(keys[entry.Resource], entry.RecordKey) {
			keys[entry.Resource] = append(keys[entry.Resource], entry.RecordKey)
		}
	}
	reached := map[string]map[string]reachedRecord{}
	for slug, keys := range keys {
		logged, known := l.resources[slug]
		if !known {
			continue
		}
		records, err := logged.activityReach(ctx, keys)
		if err != nil {
			return nil, err
		}
		reached[slug] = records
	}

	return reached, nil
}

// A shownRow is an entry that the reader sees on the page, with its record's URL and the record, nil for one that is gone.
type shownRow struct {
	stored storedActivity
	pr     *activityProjection
	link   *string
	record any
}

func (l *activityListing) rows(ctx context.Context, shown []shownRow) ([]activityRow, error) {
	entries := make([]schema.ActivityEntry, len(shown))
	named := map[*activityProjection][]shownChange{}
	for i, of := range shown {
		var opens openPages
		var err error
		if of.record != nil {
			if opens, err = l.resources[of.stored.Resource].openPages(ctx, of.record); err != nil {
				return nil, err
			}
		}
		if entries[i], err = l.panel.activityEntry(ctx, of.stored, of.pr, opens); err != nil {
			return nil, err
		}
		if of.pr != nil {
			named[of.pr] = append(named[of.pr], shownChanges(of.stored.Activity, entries[i].Changes)...)
		}
	}
	for pr, changes := range named {
		if err := pr.name(ctx, changes); err != nil {
			return nil, err
		}
	}
	rows := make([]activityRow, len(shown))
	for i, of := range shown {
		rows[i] = l.row(ctx, of, entries[i])
	}

	return rows, nil
}

func (l *activityListing) row(ctx context.Context, of shownRow, entry schema.ActivityEntry) activityRow {
	stored := of.stored
	if ran, ok := l.actions[stored.Event]; ok && stored.Resource == "" {
		entry.Label = l.panel.runLabel(ctx, stored.Event, ran)
	}
	entry.RecordURL = of.link
	row := activityRow{
		ID: entry.ID, CreatedAt: stored.createdAt.UTC(), Event: entry.Event, Resource: entry.Resource,
		Record: cmp.Or(optional.Of(stored.RecordTitle), entry.RecordKey), RecordKey: entry.RecordKey, Label: entry.Label, Entry: entry,
	}
	if of.pr != nil && entry.Kind != schema.ActivityKindSecurity {
		row.RecordKind = new(str.UpperFirst(of.pr.label))
	}
	if row.Record == nil {
		row.Record, row.RecordKind = row.RecordKind, nil
	}
	if entry.Actor != nil {
		row.Actor, row.UserID = new(l.panel.actorName(ctx, entry)), &stored.Actor
	}
	if entry.BatchSize != nil && *entry.BatchSize > 1 {
		row.Label = strings.ReplaceAll(l.panel.transChoice(ctx, "activity.with_others", int(*entry.BatchSize)-1), ":label", entry.Label)
	}

	return row
}

func (p *panel) actorName(ctx context.Context, entry schema.ActivityEntry) string {
	name := entry.Actor.Name
	switch origin := entry.Origin; {
	case origin == nil:
		return name
	case origin.Kind == schema.ActivityOriginKindAPI:
		return p.trans(ctx, "activity.via_api", map[string]string{"name": name})
	case origin.Kind == schema.ActivityOriginKindAssistant:
		return p.trans(ctx, "activity.via_assistant", map[string]string{"name": name})
	case origin.Kind == schema.ActivityOriginKindImpersonation && origin.Impersonator != nil:
		return p.trans(ctx, "activity.by", map[string]string{"name": name, "impersonator": *origin.Impersonator})
	case origin.Kind == schema.ActivityOriginKindImpersonation:
		return p.trans(ctx, "activity.by_someone_else", map[string]string{"name": name})
	case origin.Client == nil:
		return name
	default:
		return p.trans(ctx, "activity.via", map[string]string{"name": name, "client": *origin.Client})
	}
}

type reachedRecord struct {
	URL  *string
	Gone bool
	// The record, which the reader's View of it holds, and nil when it is gone.
	record any
}

// Only a deleted record falls back to the tenant recorded at write time.
func (r *resource) activityReach(ctx context.Context, keys []string) (map[string]reachedRecord, error) {
	return r.records.reach(ctx, r, keys)
}

func (tableRecords) reach(ctx context.Context, r *resource, keys []string) (map[string]reachedRecord, error) {
	found, err := r.underParents(ctx, r.includingTrash(ctx)).WhereIn(r.resolved.keyColumn, keys).Get(ctx)
	if err != nil {
		return nil, err
	}
	reached := map[string]reachedRecord{}
	for _, record := range found {
		parent, err := r.forParent(ctx, record)
		if err != nil {
			return nil, err
		}
		if parent == nil {
			continue
		}
		id, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		if err := r.reachActivity(ctx, reached, fmt.Sprint(id), record); err != nil {
			return nil, err
		}
	}
	if len(found) < len(keys) {
		live, err := r.model.Query().WhereIn(r.resolved.keyColumn, keys).Reading(ctx, r.resolved.keyColumn)
		if err != nil {
			return nil, err
		}
		existing := map[string]bool{}
		for _, record := range live {
			id, err := r.recordKeyOf(record)
			if err != nil {
				return nil, err
			}
			existing[fmt.Sprint(id)] = true
		}
		for _, key := range keys {
			if !existing[key] {
				reached[key] = reachedRecord{Gone: true}
			}
		}
	}
	return reached, nil
}

// A record that the store doesn't find may be outside the user's reach as well as gone, which only a StoreExister tells.
func (s *recordStore) reach(ctx context.Context, r *resource, keys []string) (map[string]reachedRecord, error) {
	reached := map[string]reachedRecord{}
	if s.find == nil {
		return reached, nil
	}
	for _, key := range keys {
		record, err := s.find(ctx, key)
		if err != nil {
			return nil, err
		}
		if record != nil {
			if err := r.reachActivity(ctx, reached, key, record); err != nil {
				return nil, err
			}
			continue
		}
		if s.exists == nil {
			continue
		}
		exists, err := s.exists(ctx, key)
		if err != nil {
			return nil, err
		}
		if !exists {
			reached[key] = reachedRecord{Gone: true}
		}
	}

	return reached, nil
}

// The policy alone says who reads a record's entries.
func (r *resource) reachActivity(ctx context.Context, reached map[string]reachedRecord, key string, record any) error {
	if allowed, err := isAllowed(r.authorizeActivity(ctx, record)); err != nil || !allowed {
		return err
	}

	return r.reach(ctx, reached, key, record)
}

// A resource without a View page has no link for the records that the user may view.
func (r *resource) reach(ctx context.Context, reached map[string]reachedRecord, key string, record any) error {
	allowed, err := isAllowed(r.authorize(ctx, schema.RecordAbilityView, record))
	if err != nil || !allowed {
		return err
	}
	if r.nested != nil || r.simple || r.pages.withoutView {
		reached[key] = reachedRecord{record: record}
		return nil
	}
	location, err := r.viewURL(ctx, record)
	reached[key] = reachedRecord{URL: &location, record: record}

	return err
}
