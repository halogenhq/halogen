package halogen

import (
	"cmp"
	"context"
	"fmt"
	"log/slog"
	"reflect"
	"slices"
	"strings"
	"sync"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/middleware"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// GlobalSearchGroup is a nonempty group of the command palette: a
// resource's records, under its navigation label, or a provider's results,
// under its label. It names the one or the other.
type GlobalSearchGroup struct {
	Resource string               `json:"resource,omitzero"`
	Provider string               `json:"provider,omitzero"`
	Label    string               `json:"label"`
	Results  []GlobalSearchResult `json:"results"`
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
	Name                  string `json:"name"`
	Label                 string `json:"label"`
	URL                   string `json:"url"`
	ShouldOpenURLInNewTab bool   `json:"shouldOpenUrlInNewTab,omitzero"`
}

// ResourceGlobalSearch is the optional capability of a resource that the
// command palette searches.
type ResourceGlobalSearch interface {
	GlobalSearchOrder() (int, bool)
	Search(ctx context.Context, text string) ([]GlobalSearchResult, error)
}

type globalSearch[M any] struct {
	fields  func(*M) []any
	columns []string
	related []bind.RelatedColumn
	limit   *int
	order   int
	split   *bool
	modify  func(*model.Builder[M], string) *model.Builder[M]
	details func(context.Context, *M) []GlobalSearchDetail
	title   func(*M) string
	url     func(*M) string
	actions func(context.Context, *M) ([]GlobalSearchAction, error)
	parent  bind.Relation
}

// GloballySearchableAttributes opts the resource into the palette. Each
// pointer names a field of the probe, as in return []any{&p.Title, &p.Excerpt}.
func (r *Resource[M, U]) GloballySearchableAttributes(fields func(*M) []any) *Resource[M, U] {
	r.search.fields = fields
	return r
}

type searchRelation func(*bind.Probe) (bind.RelatedColumn, error)

// GlobalSearchRelationship names a text column of a belongs-to relation
// alongside the model's fields in GloballySearchableAttributes.
func GlobalSearchRelationship[R, V any](relation **R, field func(*R) *V) any {
	return searchRelation(func(probe *bind.Probe) (bind.RelatedColumn, error) {
		rel, err := probe.Relation(relation)
		if err != nil {
			return bind.RelatedColumn{}, err
		}
		if rel.Kind != "belongs_to" {
			return bind.RelatedColumn{}, fmt.Errorf("global search needs a belongs-to relation, got %s", rel.Name)
		}
		related, p := bind.NewProbe[R]()
		col, err := related.Resolve(field(p))
		if err != nil {
			return bind.RelatedColumn{}, err
		}
		typ := col.Type
		if typ.Kind() == reflect.Pointer {
			typ = typ.Elem()
		}
		if typ.Kind() != reflect.String {
			return bind.RelatedColumn{}, fmt.Errorf("global search needs a text column on %s", rel.Name)
		}
		return bind.RelatedColumn{Relation: rel.Name, Table: related.Table(), Key: rel.OwnerKey, Owner: probe.Table(), ForeignKey: rel.ForeignKey, Column: col.Column, Text: true}, nil
	})
}

// GlobalSearchResultsLimit sets the maximum number of matches, ten by default.
func (r *Resource[M, U]) GlobalSearchResultsLimit(limit int) *Resource[M, U] {
	r.search.limit = &limit
	return r
}

// GlobalSearchSort places the group before groups of a higher order.
func (r *Resource[M, U]) GlobalSearchSort(order int) *Resource[M, U] {
	r.search.order = order
	return r
}

// SplitGlobalSearchTerms matches words independently, overriding the panel default.
func (r *Resource[M, U]) SplitGlobalSearchTerms() *Resource[M, U] {
	r.search.split = new(true)
	return r
}

// WithoutSplitGlobalSearchTerms looks for the whole phrase in one column.
func (r *Resource[M, U]) WithoutSplitGlobalSearchTerms() *Resource[M, U] {
	r.search.split = new(false)
	return r
}

// ModifyGlobalSearchQueryFunc tunes the scoped query, for example to load
// the relations that a result's details read.
func (r *Resource[M, U]) ModifyGlobalSearchQueryFunc(modify func(*model.Builder[M], string) *model.Builder[M]) *Resource[M, U] {
	r.search.modify = modify
	return r
}

// GlobalSearchResultDetailsFunc sets the lines under each title.
func (r *Resource[M, U]) GlobalSearchResultDetailsFunc(details func(context.Context, *M) []GlobalSearchDetail) *Resource[M, U] {
	r.search.details = details
	return r
}

// GlobalSearchResultTitleFunc replaces the record's usual title.
func (r *Resource[M, U]) GlobalSearchResultTitleFunc(title func(*M) string) *Resource[M, U] {
	r.search.title = title
	return r
}

// GlobalSearchResultURLFunc replaces a result's link when it returns a URL.
func (r *Resource[M, U]) GlobalSearchResultURLFunc(link func(*M) string) *Resource[M, U] {
	r.search.url = link
	return r
}

// GlobalSearchResultActionsFunc gives each result the links the user may follow.
func (r *Resource[M, U]) GlobalSearchResultActionsFunc(actions func(context.Context, *M) ([]GlobalSearchAction, error)) *Resource[M, U] {
	r.search.actions = actions
	return r
}

func (r *Resource[M, U]) bootSearch(probe *bind.Probe, p *M) []error {
	s := &r.search
	if r.nested != nil {
		s.parent, _ = r.nested.relationship(probe, p)
	}
	if s.fields == nil {
		if s.limit != nil || s.order != 0 || s.details != nil || s.title != nil || s.modify != nil || s.url != nil || s.actions != nil || s.split != nil {
			return []error{fmt.Errorf("set GloballySearchableAttributes before configuring the global search")}
		}
		return nil
	}
	var problems []error
	if s.limit != nil && *s.limit < 1 {
		problems = append(problems, fmt.Errorf("GlobalSearchResultsLimit must be positive"))
	}
	for _, ptr := range s.fields(p) {
		if relation, ok := ptr.(searchRelation); ok {
			col, err := relation(probe)
			if err != nil {
				problems = append(problems, fmt.Errorf("GloballySearchableAttributes: %w", err))
				continue
			}
			if shown, ok := r.list.Related[col.Relation+"__"+col.Column]; ok {
				col.Exact = shown.Exact
			}
			s.related = append(s.related, col)
			continue
		}
		f, err := probe.Resolve(ptr)
		if err != nil {
			problems = append(problems, fmt.Errorf("GloballySearchableAttributes: %w", err))
			continue
		}
		if r.ownerField != nil && f.Column == r.ownerField.Column {
			problems = append(problems, fmt.Errorf("leave the tenant column %s out of GloballySearchableAttributes", f.Column))
		}
		s.columns = append(s.columns, f.Column)
	}
	if len(s.columns)+len(s.related) == 0 {
		problems = append(problems, fmt.Errorf("give GloballySearchableAttributes at least one field"))
	}
	return problems
}

// GlobalSearchOrder returns the order of the group and whether the resource participates.
func (r *Resource[M, U]) GlobalSearchOrder() (int, bool) {
	return r.search.order, r.search.fields != nil
}

// Search finds the records whose pages the user may open, within the same
// scope and column visibility as the list.
func (r *Resource[M, U]) Search(ctx context.Context, text string) ([]GlobalSearchResult, error) {
	if r.search.fields == nil || strings.TrimSpace(strings.ReplaceAll(text, `"`, "")) == "" {
		return nil, nil
	}
	if ok, err := isAllowed(r.AuthorizeViewAny(ctx)); !ok {
		return nil, err
	}
	list, hidden, err := r.list.For(ctx)
	if err != nil {
		return nil, err
	}
	s := &r.search
	searched := *list
	searched.Searchable = slices.DeleteFunc(slices.Clone(s.columns), func(name string) bool { return slices.Contains(hidden, name) })
	searched.SearchRelated = slices.DeleteFunc(slices.Clone(s.related), func(c bind.RelatedColumn) bool { return slices.Contains(hidden, c.Relation+"__"+c.Column) })
	if len(searched.Searchable)+len(searched.SearchRelated) == 0 {
		return nil, nil
	}
	if searched.SearchMode == schema.SearchModeEngine && (len(hidden) > 0 || !slices.Equal(searched.Searchable, list.Searchable)) {
		searched.SearchMode = schema.SearchModeContains
	}
	terms := text
	panel, _ := ctx.Value(panelKey{}).(*Panel[U])
	if (s.split != nil && !*s.split) || (s.split == nil && panel != nil && panel.palette.withoutSplit) {
		terms = `"` + strings.ReplaceAll(text, `"`, "") + `"`
	}
	match := searched.Searched()
	q, _, err := bind.Search(ctx, r.scoped(ctx), match, terms)
	if err != nil {
		return nil, err
	}
	if match.Mode == schema.SearchModeFullText {
		q = bind.Relevance(ctx, q, match, terms)
	}
	q = r.underParents(ctx, q)
	if s.modify != nil {
		q = q.Scope(func(b *model.Builder[M]) *model.Builder[M] { return s.modify(b, text) })
	}
	limit := 10
	if s.limit != nil {
		limit = *s.limit
	}
	records, err := q.Limit(limit).Get(ctx)
	if err != nil {
		return nil, err
	}
	var results []GlobalSearchResult
	for i := range records {
		record := &records[i]
		resource, err := r.forParent(ctx, record)
		if err != nil {
			return nil, err
		}
		if resource == nil {
			continue
		}
		result, err := resource.searchResult(ctx, record)
		if err != nil {
			return nil, err
		}
		if result != nil {
			results = append(results, *result)
		}
	}
	return results, nil
}

func (r *Resource[M, U]) searchResult(ctx context.Context, record *M) (*GlobalSearchResult, error) {
	verb := "edit"
	if r.policy.View != nil && !r.simple {
		allowed, err := isAllowed(r.Authorize(ctx, schema.RecordAbilityView, record))
		if err != nil {
			return nil, err
		}
		if allowed {
			verb = "show"
		}
	}
	if verb == "edit" {
		if r.withoutEdit {
			return nil, nil
		}
		if ok, err := isAllowed(r.Authorize(ctx, schema.RecordAbilityUpdate, record)); !ok {
			return nil, err
		}
	}
	key, err := r.RouteKey(record)
	if err != nil {
		return nil, err
	}
	location, err := pageURL(ctx, r, verb, key)
	if err != nil {
		return nil, err
	}
	s := &r.search
	if s.url != nil {
		location = cmp.Or(s.url(record), location)
	}
	if !safeurl.IsSafe(location) {
		laravel.Report(ctx, fmt.Errorf("halogen: %s returned an unsafe global search URL", r.labels.Slug))
		return nil, nil
	}
	result := &GlobalSearchResult{URL: location}
	if s.title != nil {
		result.Title = s.title(record)
	} else if result.Title, err = r.recordTitle(record); err != nil {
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

type searchPalette[U any] struct {
	disabled     bool
	withoutSplit bool
	debounce     *time.Duration
	// bindings is nil unless set.
	bindings  []string
	providers []GlobalSearchProvider[U]
}

// WithoutGlobalSearch leaves the records out of the command palette.
func (p *Panel[U]) WithoutGlobalSearch() *Panel[U] {
	p.palette.disabled = true
	return p
}

// WithoutSplitGlobalSearchTerms makes the whole phrase the panel default.
func (p *Panel[U]) WithoutSplitGlobalSearchTerms() *Panel[U] {
	p.palette.withoutSplit = true
	return p
}

// GlobalSearchDebounce sets how long the palette waits after a keystroke.
func (p *Panel[U]) GlobalSearchDebounce(delay time.Duration) *Panel[U] {
	p.checks.sets("GlobalSearchDebounce")
	if delay < 0 || delay > 5*time.Second {
		p.checks.problem(fmt.Errorf("GlobalSearchDebounce must be between zero and five seconds"))
	}
	p.palette.debounce = &delay
	return p
}

// GlobalSearchKeyBindings sets the shortcuts that open the command palette,
// mod+k unless set, such as GlobalSearchKeyBindings("mod+k", "/"). The panel
// fails to boot without one, since the palette is how the keyboard reaches
// the panel's pages.
func (p *Panel[U]) GlobalSearchKeyBindings(keys ...string) *Panel[U] {
	p.checks.sets("GlobalSearchKeyBindings")
	p.palette.bindings = append([]string{}, keys...)
	return p
}

func (p *Panel[U]) paletteOptions() *schema.GlobalSearch {
	if p.palette.disabled {
		return nil
	}
	searched := len(p.palette.providers) > 0
	for _, resource := range p.resources {
		if search, ok := resource.(ResourceGlobalSearch); ok {
			if _, enabled := search.GlobalSearchOrder(); enabled {
				searched = true
			}
		}
	}
	if !searched {
		return nil
	}
	delay := 500 * time.Millisecond
	if p.palette.debounce != nil {
		delay = *p.palette.debounce
	}
	return &schema.GlobalSearch{Debounce: delay.Milliseconds(), KeyBindings: cmp.Or(strings.Join(p.palette.bindings, " "), "mod+k")}
}

func (p *Panel[U]) searchRoute(route *routing.Router) {
	if p.paletteOptions() != nil {
		route.Get("/global-search", p.globalSearch).Name("global-search").Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.global-search"))
	}
}

func (p *Panel[U]) globalSearch(r *web.Request) *web.Response {
	text := strings.TrimSpace(r.URL.Query().Get("search"))
	if chars := []rune(text); len(chars) > 1000 {
		text = strings.TrimSpace(string(chars[:1000]))
	}
	groups := []GlobalSearchGroup{}
	if text != "" {
		var err error
		groups, err = p.searchGroups(r, text)
		if err != nil {
			return web.Fail(err)
		}
	}
	return web.JSON(groups).WithHeader("Cache-Control", "no-store")
}

func (p *Panel[U]) searchGroups(ctx context.Context, text string) ([]GlobalSearchGroup, error) {
	type target struct {
		search ResourceGlobalSearch
		order  int
		labels Labels
	}
	var targets []target
	for _, resource := range p.resources {
		if search, ok := resource.(ResourceGlobalSearch); ok {
			if order, enabled := search.GlobalSearchOrder(); enabled {
				targets = append(targets, target{search, order, resource.Labels()})
			}
		}
	}
	slices.SortStableFunc(targets, func(a, b target) int { return cmp.Compare(a.order, b.order) })
	ctx, cancel := context.WithTimeout(ctx, 2*time.Second)
	defer cancel()
	providers := p.searchProviders()
	groups := make([]GlobalSearchGroup, len(targets)+len(providers))
	failures := make([]error, len(groups))
	var wg sync.WaitGroup
	slots := make(chan struct{}, 4)
	for i, t := range targets {
		slots <- struct{}{}
		wg.Go(func() {
			defer func() { <-slots }()
			results, err := t.search.Search(ctx, text)
			if ctx.Err() == context.DeadlineExceeded {
				slog.WarnContext(ctx, "Global search timed out", "resource", t.labels.Slug)
				return
			}
			failures[i] = err
			groups[i] = GlobalSearchGroup{Resource: t.labels.Slug, Label: t.labels.In(ctx).NavigationLabel, Results: results}
		})
	}
	for i, provider := range providers {
		slots <- struct{}{}
		wg.Go(func() {
			defer func() { <-slots }()
			group, err := providerGroup(ctx, provider, text)
			if ctx.Err() == context.DeadlineExceeded {
				slog.WarnContext(ctx, "Global search timed out", "provider", provider.ID())
				return
			}
			failures[len(targets)+i], groups[len(targets)+i] = err, group
		})
	}
	wg.Wait()
	for _, err := range failures {
		if err != nil {
			return nil, err
		}
	}
	return slices.DeleteFunc(groups, func(g GlobalSearchGroup) bool { return len(g.Results) == 0 }), nil
}
