package halogen

import (
	"cmp"
	"context"
	"fmt"
	"log/slog"
	"net/http"
	"reflect"
	"slices"
	"strings"
	"sync"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/middleware"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/task"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// GlobalSearchGroup is a nonempty group of the command palette: a
// resource's records, under its navigation label, or a provider's results,
// under its label. It names the one or the other.
type GlobalSearchGroup struct {
	Resource string `json:"resource,omitzero"`
	Provider string `json:"provider,omitzero"`
	Label    string `json:"label"`
	// AllResultsURL opens the resource's list with the same search, when the
	// list finds more than Results by the same columns.
	AllResultsURL string               `json:"allResultsUrl,omitzero"`
	Results       []GlobalSearchResult `json:"results"`
}

// GlobalSearchResult is exactly what a resource shows of a matching record.
type GlobalSearchResult struct {
	Title   string               `json:"title"`
	URL     string               `json:"url"`
	Details []GlobalSearchDetail `json:"details,omitempty"`
	Actions []GlobalSearchAction `json:"actions,omitempty"`
}

// GlobalSearchDetail is one labelled line below a result's title.
type GlobalSearchDetail struct {
	Label string `json:"label"`
	Value string `json:"value"`
}

// GlobalSearchAction is a link beside a search result.
type GlobalSearchAction struct {
	Name            string `json:"name"`
	Label           string `json:"label"`
	URL             string `json:"url"`
	OpenURLInNewTab bool   `json:"openUrlInNewTab,omitzero"`
}

type globalSearch struct {
	fields  func(probe *bind.Probe) []any
	columns []string
	related []bind.RelatedColumn
	limit   *int
	order   int
	split   *bool
	ranks   bool
	modify  func(ctx context.Context, query rows.Rows, text string) rows.Rows
	details func(ctx context.Context, record any) []GlobalSearchDetail
	title   func(ctx context.Context, record any) string
	url     func(ctx context.Context, record any) (string, error)
	actions func(ctx context.Context, record any) ([]GlobalSearchAction, error)
	parent  bind.Relation
}

// GloballySearchableAttributes opts the resource into the palette. Each
// pointer names a field of the probe, or a text field of a belongs-to
// relationship's record, as in return []any{&p.Title, &p.Author.Name}.
func (r *Resource[M, U]) GloballySearchableAttributes(fields func(*M) []any) *Resource[M, U] {
	r.engine.search.fields = nil
	if fields != nil {
		r.engine.search.fields = func(probe *bind.Probe) []any { return fields(rows.As[M](probe.Value())) }
	}
	return r
}

// The related text column that ptr names through a belongs-to relationship, and whether it names one.
func searchedRelation(probe *bind.Probe, ptr any) (bind.RelatedColumn, bool, error) {
	named, name, err := probe.Related(ptr)
	if named == nil || err != nil {
		return bind.RelatedColumn{}, named != nil, err
	}
	relation, err := probe.Relation(named)
	if err != nil {
		return bind.RelatedColumn{}, true, err
	}
	if relation.Kind != "belongs_to" {
		return bind.RelatedColumn{}, true, fmt.Errorf("the global search looks through a belongs_to relationship, but %s is a %s", relation.Name, relation.Kind)
	}
	column, err := bind.ColumnOf(relation.Related, name)
	if err != nil {
		return bind.RelatedColumn{}, true, err
	}
	if bind.ValueType(column.Type).Kind() != reflect.String {
		return bind.RelatedColumn{}, true, fmt.Errorf("the global search looks in text, but the %s column of %s is a %s", name, relation.Name, column.Type)
	}

	return bind.RelatedColumn{
		Relation: relation.Name, Kind: relation.Kind, Table: bind.TableOf(relation.Related), Key: relation.OwnerKey,
		Owner: probe.Table(), ForeignKey: relation.ForeignKey, Column: name, Text: true,
	}, true, nil
}

// GlobalSearchResultsLimit sets the maximum number of matches, ten by
// default: the most relevant to a full-text search, then the highest keys.
func (r *Resource[M, U]) GlobalSearchResultsLimit(limit int) *Resource[M, U] {
	r.engine.search.limit = &limit
	return r
}

// GlobalSearchSort places the group before groups of a higher order.
func (r *Resource[M, U]) GlobalSearchSort(order int) *Resource[M, U] {
	r.engine.search.order = order
	return r
}

// SplitGlobalSearchTerms matches words independently, overriding the panel default.
func (r *Resource[M, U]) SplitGlobalSearchTerms() *Resource[M, U] {
	r.engine.search.split = new(true)
	return r
}

// WithoutSplitGlobalSearchTerms looks for the whole phrase in one column.
func (r *Resource[M, U]) WithoutSplitGlobalSearchTerms() *Resource[M, U] {
	r.engine.search.split = new(false)
	return r
}

// RankGlobalSearchResults puts a record that has exactly the search in one of
// the columns first, then one with a column that starts with it. The database
// reads every match to compare them.
func (r *Resource[M, U]) RankGlobalSearchResults() *Resource[M, U] {
	r.engine.search.ranks = true
	return r
}

// ModifyGlobalSearchQueryFunc tunes the scoped query for the request on ctx
// and the text that it searches for, for example to load the relations that
// a result's details read.
func (r *Resource[M, U]) ModifyGlobalSearchQueryFunc(modify func(ctx context.Context, query *model.Builder[M], search string) (*model.Builder[M], error)) *Resource[M, U] {
	r.engine.search.modify = nil
	if modify != nil {
		r.engine.search.modify = func(ctx context.Context, query rows.Rows, text string) rows.Rows {
			return query.Scope(rows.NarrowedOr(func(b *model.Builder[M]) (*model.Builder[M], error) { return modify(ctx, b, text) }))
		}
	}
	return r
}

// GlobalSearchResultDetailsFunc sets the lines under each title.
func (r *Resource[M, U]) GlobalSearchResultDetailsFunc(details func(context.Context, *M) []GlobalSearchDetail) *Resource[M, U] {
	r.engine.search.details = nil
	if details != nil {
		r.engine.search.details = func(ctx context.Context, record any) []GlobalSearchDetail { return details(ctx, rows.As[M](record)) }
	}
	return r
}

// GlobalSearchResultTitleFunc replaces the record's usual title with what
// title words for the request on ctx.
func (r *Resource[M, U]) GlobalSearchResultTitleFunc(title func(context.Context, *M) string) *Resource[M, U] {
	r.engine.search.title = valueIn(title)
	return r
}

// GlobalSearchResultURLFunc links a result to the URL that link returns, or to
// the record's own page where it returns none. A record that the user may view
// is a result by that URL without a page of its own too.
func (r *Resource[M, U]) GlobalSearchResultURLFunc(link func(ctx context.Context, record *M) (string, error)) *Resource[M, U] {
	r.engine.search.url = readOver(link)
	return r
}

// GlobalSearchResultActionsFunc gives each result the links the user may follow.
func (r *Resource[M, U]) GlobalSearchResultActionsFunc(actions func(context.Context, *M) ([]GlobalSearchAction, error)) *Resource[M, U] {
	r.engine.search.actions = readOver(actions)
	return r
}

func (r *resource) bootSearch(probe *bind.Probe) []error {
	s := &r.search
	if r.nested != nil {
		s.parent, _ = r.nested.relationship(probe)
	}
	if s.fields == nil {
		if s.limit != nil || s.order != 0 || s.details != nil || s.title != nil || s.modify != nil || s.url != nil || s.actions != nil || s.split != nil || s.ranks {
			return []error{fmt.Errorf("set GloballySearchableAttributes before configuring the global search")}
		}
		return nil
	}
	var problems []error
	if s.limit != nil && *s.limit < 1 {
		problems = append(problems, fmt.Errorf("GlobalSearchResultsLimit must be positive"))
	}
	fields, err := bind.Declared(func() ([]any, error) { return s.fields(probe), nil })
	if err != nil {
		return append(problems, callsite.Within("GloballySearchableAttributes", err))
	}
	for _, ptr := range fields {
		col, isRelated, err := searchedRelation(probe, ptr)
		if err != nil {
			problems = append(problems, callsite.Within("GloballySearchableAttributes", err))
			continue
		}
		if isRelated {
			if shown, ok := r.resolved.list.Related[col.Relation+"__"+col.Column]; ok {
				col.Exact = shown.Exact
			}
			s.related = append(s.related, col)
			continue
		}
		f, err := probe.Resolve(ptr)
		if err != nil {
			problems = append(problems, callsite.Within("GloballySearchableAttributes", err))
			continue
		}
		if r.resolved.ownerField != nil && f.Column == r.resolved.ownerField.Column {
			problems = append(problems, fmt.Errorf("leave the tenant column %s out of GloballySearchableAttributes", f.Column))
		}
		s.columns = append(s.columns, f.Column)
	}
	if len(s.columns)+len(s.related) == 0 {
		problems = append(problems, fmt.Errorf("give GloballySearchableAttributes at least one field"))
	}
	return problems
}

func (r *resource) globalSearchOrder() (int, bool) {
	return r.search.order, r.search.fields != nil
}

// foundRecord is a record that the search found, with the resource that holds it: under its parent's record for a
// nested one.
type foundRecord struct {
	resource *resource
	record   any
}

// searchRecords returns the records that the search finds, and the query string of the list with the same search when it
// has more, "" when it hasn't or searches another way.
func (r *resource) searchRecords(ctx context.Context, text string) ([]foundRecord, string, error) {
	if r.search.fields == nil || strings.TrimSpace(strings.ReplaceAll(text, `"`, "")) == "" {
		return nil, "", nil
	}
	if ok, err := isAllowed(r.authorizeViewAny(ctx)); !ok {
		return nil, "", err
	}
	table, err := r.tableFor(ctx)
	if err != nil {
		return nil, "", err
	}
	list, hidden := table.list, table.hidden
	s := &r.search
	searched := *list
	searched.Searchable = slices.DeleteFunc(slices.Clone(s.columns), func(name string) bool { return slices.Contains(hidden, name) })
	searched.SearchRelated = slices.DeleteFunc(slices.Clone(s.related), func(c bind.RelatedColumn) bool {
		return slices.Contains(hidden, c.Name()) || r.keptOut(ctx).Holds(c.Name())
	})
	if len(searched.Searchable)+len(searched.SearchRelated) == 0 {
		return nil, "", nil
	}
	if searched.SearchMode == schema.SearchModeEngine && (len(hidden) > 0 || !slices.Equal(searched.Searchable, list.Searchable)) {
		searched.SearchMode = schema.SearchModeContains
	}
	terms := text
	panel, _ := ctx.Value(panelKey{}).(*panel)
	if s.split != nil {
		searched.WholeSearch = !*s.split
	} else if panel != nil && panel.palette.withoutSplit {
		searched.WholeSearch = true
	}
	if searched.WholeSearch {
		terms = strings.ReplaceAll(text, `"`, "")
	}
	narrow := func(b rows.Rows) rows.Rows {
		b = r.underParents(ctx, b)
		if s.modify == nil {
			return b
		}
		return s.modify(ctx, b, text)
	}
	limit := 10
	if s.limit != nil {
		limit = *s.limit
	}
	reading, span := newTrace(r, "global_search").span(ctx, "query")
	records, err := bind.Found(reading, r.scoped(ctx), searched.Searched(), terms, r.resolved.keyColumn, narrow, s.ranks, limit+1)
	span.End()
	if err != nil {
		return nil, "", err
	}
	all := ""
	if len(records) > limit {
		records = records[:limit]
		if r.nested == nil && list.FindsLike(text, searched.Searched(), terms) {
			all, _ = list.QueryOfAll(text)
		}
	}
	var found []foundRecord
	for _, record := range records {
		resource, err := r.forParent(ctx, record)
		if err != nil {
			return nil, "", err
		}
		if resource != nil {
			found = append(found, foundRecord{resource, record})
		}
	}

	return found, all, nil
}

func (r *resource) searchGlobally(ctx context.Context, text string) (GlobalSearchGroup, error) {
	found, all, err := r.searchRecords(ctx, text)
	if err != nil {
		return GlobalSearchGroup{}, err
	}
	group := GlobalSearchGroup{Resource: r.labels.Slug, Label: r.Labels().In(ctx).NavigationLabel}
	for _, one := range found {
		result, err := one.resource.searchResult(ctx, one.record)
		if err != nil {
			return GlobalSearchGroup{}, err
		}
		if result != nil {
			group.Results = append(group.Results, *result)
		}
	}
	if all != "" {
		list, err := pageURL(ctx, r, "index", "")
		if err != nil {
			return GlobalSearchGroup{}, err
		}
		group.AllResultsURL = list + "?" + all
	}

	return group, nil
}

func (r *resource) searchResult(ctx context.Context, record any) (*GlobalSearchResult, error) {
	s := &r.search
	location, err := r.openURL(ctx, record)
	if err != nil {
		return nil, err
	}
	if location == "" {
		if s.url == nil {
			return nil, nil
		}
		if reached, err := r.reaches(ctx, record); !reached {
			return nil, err
		}
	}
	if s.url != nil {
		replaced, err := s.url(ctx, record)
		if err != nil {
			return nil, err
		}
		location = cmp.Or(replaced, location)
	}
	if location == "" {
		return nil, nil
	}
	if !safeurl.IsSafe(location) {
		laravel.Report(ctx, fmt.Errorf("halogen: %s returned an unsafe global search URL", r.labels.Slug))
		return nil, nil
	}
	result := &GlobalSearchResult{URL: location}
	if s.title != nil {
		result.Title = s.title(ctx, record)
	} else if result.Title, err = r.recordTitle(ctx, record); err != nil {
		return nil, err
	}
	if s.details != nil {
		result.Details = s.details(ctx, record)
	}
	if s.actions != nil {
		actions, err := s.actions(ctx, record)
		if err != nil {
			return nil, err
		}
		for _, action := range actions {
			if safeurl.IsSafe(action.URL) {
				result.Actions = append(result.Actions, action)
			}
		}
	}
	return result, nil
}

type searchPalette struct {
	disabled     bool
	withoutSplit bool
	debounce     *time.Duration
	bindings     []string
	providers    []searchProvider
}

// WithoutGlobalSearch leaves the records out of the command palette.
func (p *Panel[U]) WithoutGlobalSearch() *Panel[U] {
	p.engine.palette.disabled = true
	return p
}

// WithoutSplitGlobalSearchTerms makes the whole phrase the panel default.
func (p *Panel[U]) WithoutSplitGlobalSearchTerms() *Panel[U] {
	p.engine.palette.withoutSplit = true
	return p
}

// GlobalSearchDebounce sets how long the palette waits after a keystroke.
func (p *Panel[U]) GlobalSearchDebounce(delay time.Duration) *Panel[U] {
	p.engine.checks.sets("GlobalSearchDebounce")
	if delay < 0 || delay > 5*time.Second {
		p.engine.checks.problem(fmt.Errorf("GlobalSearchDebounce must be between zero and five seconds"))
	}
	p.engine.palette.debounce = &delay
	return p
}

// GlobalSearchKeyBindings sets the shortcuts that open the command palette,
// mod+k unless set, such as GlobalSearchKeyBindings("mod+k", "/"). The panel
// fails to boot without one, since the palette is how the keyboard reaches
// the panel's pages.
func (p *Panel[U]) GlobalSearchKeyBindings(keys ...string) *Panel[U] {
	p.engine.checks.sets("GlobalSearchKeyBindings")
	p.engine.palette.bindings = append([]string{}, keys...)
	return p
}

func (p *panel) paletteOptions() *schema.GlobalSearch {
	if p.palette.disabled {
		return nil
	}
	if len(p.palette.providers) == 0 && len(p.searched()) == 0 {
		return nil
	}
	delay := 500 * time.Millisecond
	if p.palette.debounce != nil {
		delay = *p.palette.debounce
	}
	return &schema.GlobalSearch{Debounce: delay.Milliseconds(), KeyBindings: cmp.Or(strings.Join(p.palette.bindings, " "), "mod+k")}
}

func (p *panel) searchRoute(route *routing.Router) {
	if p.paletteOptions() != nil {
		reading(route).Get("/global-search", p.globalSearch).Name("global-search").Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.global-search"))
	}
}

func (p *panel) globalSearch(r *web.Request) *web.Response {
	text := strings.TrimSpace(r.URL.Query().Get("search"))
	if chars := []rune(text); len(chars) > 1000 {
		text = strings.TrimSpace(string(chars[:1000]))
	}
	groups := []GlobalSearchGroup{}
	if text != "" {
		// The route passes the panel's own gate alone.
		searched, err := p.subscribedTo(r, p.searched())
		if err != nil {
			return web.Fail(err)
		}
		groups, err = p.searchGroups(r, text, searched, p.palette.providers)
		if err != nil {
			return web.Fail(err)
		}
	}
	return web.JSON(groups).WithHeader("Cache-Control", "no-store")
}

// subscribedTo leaves out of resources those that need a subscription which ctx's tenant lacks.
func (p *panel) subscribedTo(ctx context.Context, resources []*resource) ([]*resource, error) {
	var open []*resource
	for _, resource := range resources {
		err := p.refusesUnsubscribed(ctx, resource, bind.Operation{Kind: bind.OperationSearch})
		if web.StatusOf(err) == http.StatusPaymentRequired {
			continue
		}
		if err != nil {
			return nil, err
		}
		open = append(open, resource)
	}

	return open, nil
}

// The resources that the global search reads: a clone beside its resource shows the same records again.
func (p *panel) searched() []*resource {
	var searched []*resource
	seen := make(map[*resource]bool)
	for _, resource := range p.resources {
		if _, enabled := resource.globalSearchOrder(); enabled && !seen[resource.registered()] {
			seen[resource.registered()] = true
			searched = append(searched, resource)
		}
	}

	return searched
}

func (p *panel) searchGroups(ctx context.Context, text string, searched []*resource, providers []searchProvider) ([]GlobalSearchGroup, error) {
	byOrder := slices.SortedStableFunc(slices.Values(searched), func(a, b *resource) int { return cmp.Compare(a.search.order, b.search.order) })
	var searches []search[GlobalSearchGroup]
	for _, resource := range byOrder {
		searches = append(searches, search[GlobalSearchGroup]{"resource", resource.Labels().Slug, func(ctx context.Context) (GlobalSearchGroup, error) {
			return resource.searchGlobally(ctx, text)
		}})
	}
	for _, provider := range providers {
		searches = append(searches, search[GlobalSearchGroup]{"provider", provider.id(), func(ctx context.Context) (GlobalSearchGroup, error) {
			return providerGroup(ctx, provider, text)
		}})
	}
	groups, err := searchAll(ctx, searches)

	return slices.DeleteFunc(groups, func(g GlobalSearchGroup) bool { return len(g.Results) == 0 }), err
}

// search is what one resource or provider finds, under the kind and the name that the log gives it.
type search[T any] struct {
	kind, name string
	find       func(ctx context.Context) (T, error)
}

// searchAll answers what the searches find, in their order, four of them at once. One that runs over the two seconds
// that they share finds nothing.
func searchAll[T any](ctx context.Context, searches []search[T]) ([]T, error) {
	ctx, cancel := context.WithTimeout(ctx, 2*time.Second)
	defer cancel()
	found := make([]T, len(searches))
	failures := make([]error, len(searches))
	var wg sync.WaitGroup
	slots := make(chan struct{}, 4)
	for i, search := range searches {
		slots <- struct{}{}
		wg.Go(func() {
			defer func() { <-slots }()
			var result T
			// A panic of the application's code on this goroutine would end the process.
			err := task.Run(ctx, func(ctx context.Context) (err error) {
				result, err = search.find(ctx)
				return err
			})
			if ctx.Err() == context.DeadlineExceeded {
				slog.WarnContext(ctx, "Global search timed out", search.kind, search.name)
				return
			}
			found[i], failures[i] = result, err
		})
	}
	wg.Wait()
	for _, err := range failures {
		if err != nil {
			return nil, err
		}
	}

	return found, nil
}

func (r *resource) scopedKeys(ctx context.Context, column string) any {
	return r.scoped(ctx).Select(column)
}

// No URL names the parent here, so the parents' scope and View policy are checked before any child is returned.
func (r *resource) underParents(ctx context.Context, q rows.Rows) rows.Rows {
	if r.nested != nil {
		q = q.WhereIn(r.search.parent.ForeignKey, r.nested.parent.scopedKeys(ctx, r.search.parent.OwnerKey)).With(r.search.parent.Name)
	}
	return q
}

func (r *resource) forParent(ctx context.Context, record any) (*resource, error) {
	if r.nested == nil {
		return r, nil
	}
	owner := reflect.ValueOf(record).Elem().FieldByIndex(r.search.parent.Index)
	if owner.IsNil() {
		return nil, nil
	}
	if ok, err := isAllowed(r.nested.parent.authorize(ctx, schema.RecordAbilityView, owner.Interface())); !ok {
		return nil, err
	}
	key, err := r.nested.parent.routeKeyOf(owner.Interface())
	if err != nil {
		return nil, err
	}
	bound, nested := *r, *r.nested
	nested.key, nested.slug = key, r.labels.Slug
	bound.nested = &nested
	return &bound, nil
}
