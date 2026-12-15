package halogentest

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// storePerPage is how many records each page of AssertStoreConforms's lists
// holds, few enough that the fixtures' records span several pages.
const storePerPage = 2

// storeMaxPages is how many pages AssertStoreConforms reads at most, which
// a store whose pages never end reaches.
const storeMaxPages = 1000

// StoreFixtures is what AssertStoreConforms runs a record store through, as
// a user sees it: the keys of every record that the store holds for them,
// and the search, the sort, the key outside their scope and the writes that
// it tries, typed by the store's record R.
type StoreFixtures[R any, U any] struct {
	user    *U
	key     string
	keys    []string
	search  *storeSearch
	sort    string
	outside *string
	create  *form.FormData[R]
	update  *storeUpdate[R]
}

type storeSearch struct {
	text string
	keys []string
}

type storeUpdate[R any] struct {
	key  string
	data *form.FormData[R]
}

// NewStoreFixtures returns the store as user sees it, holding the records
// whose keys, the values of the field that key points to, are keys, and no
// others:
//
//	halogentest.NewStoreFixtures(editor, func(i *stores.Image) *string { return &i.Name }, "cover.jpg", "hanoi.png", "saigon.png").
//		Search("png", "hanoi.png", "saigon.png").
//		Sort(func(i *stores.Image) *int64 { return &i.Size }).
//		Outside("../avatars/linh-tran.png").
//		Update("hanoi.png", data)
func NewStoreFixtures[R, U, K any](user *U, key func(p *R) *K, keys ...string) *StoreFixtures[R, U] {
	return &StoreFixtures[R, U]{user: user, key: column(key), keys: keys}
}

// Search searches for text, which finds the records whose keys are keys,
// and no others.
func (f *StoreFixtures[R, U]) Search(text string, keys ...string) *StoreFixtures[R, U] {
	f.search = &storeSearch{text: text, keys: keys}

	return f
}

// Sort sorts by the field that field points to, both ways, which two of the
// records at least hold the same value of, so that the store shows how it
// orders records whose sorted values tie.
func (f *StoreFixtures[R, U]) Sort[V any](field func(p *R) *V) *StoreFixtures[R, U] {
	f.sort = column(field)

	return f
}

// Outside sets a key that names no record that the user may see, such as a
// record outside the store's scope for them, which the store neither lists
// nor finds.
func (f *StoreFixtures[R, U]) Outside(key string) *StoreFixtures[R, U] {
	f.outside = &key

	return f
}

// Create sets the form's data that the store creates a record from.
func (f *StoreFixtures[R, U]) Create(data *form.FormData[R]) *StoreFixtures[R, U] {
	f.create = data

	return f
}

// Update sets the form's data that the store writes over the record whose
// key is key.
func (f *StoreFixtures[R, U]) Update(key string, data *form.FormData[R]) *StoreFixtures[R, U] {
	f.update = &storeUpdate[R]{key: key, data: data}

	return f
}

// column returns the column of the field of R that field points to, which
// a test misnames only by a mistake in the program.
func column[R, V any](field func(p *R) *V) string {
	probe, p := bind.NewProbe[R]()
	resolved, err := probe.Resolve(field(p))
	if err != nil {
		panic(fmt.Sprintf("halogentest: %v", err))
	}

	return resolved.Column
}

// AssertStoreConforms asserts that store keeps the record store's contract
// for the fixtures' user, which a resource over it relies on:
//
//   - it lists the fixtures' records and no others, over pages of two that
//     repeat none and miss none, in the same order each time, with a total
//     that counts them all when it gives one;
//   - when it searches, the fixtures' search finds their records and no
//     others;
//   - sorted by the fixtures' field both ways, it orders the records by that
//     field, and those whose values tie by their key, as its list by the key
//     alone orders them, so that no record moves between pages;
//   - it finds each record by its key as it lists it, and finds nothing for
//     the key outside the user's scope, which it doesn't list either;
//   - it creates a record from the fixtures' data, which it then finds and
//     lists;
//   - it refuses an update with a version that isn't the record's own, the
//     edit page's version that another save has overtaken, as Stale with the
//     record as it is, writing nothing, and saves one with the record's
//     version;
//   - it deletes the record that it created or updated, which it then
//     neither finds nor lists.
//
// Each step runs as far as the store's methods and capabilities say, and the
// fixtures must give each step that they say it takes what it runs on.
func AssertStoreConforms[R any, U any](t testing.TB, ctx context.Context, store halogen.TableSource[R, U], fixtures *StoreFixtures[R, U]) {
	t.Helper()
	check := storeCheck[R, U]{t: t, ctx: ctx, store: store, fixtures: fixtures, name: fmt.Sprintf("%T", store)}
	name := check.name
	capabilities := store.Capabilities()
	finder, finds := store.(halogen.StoreFinder[R, U])
	creator, creates := store.(halogen.StoreCreator[R, U])
	updater, updates := store.(halogen.StoreUpdater[R, U])
	deleter, deletes := store.(halogen.StoreDeleter[U])
	versioner, versioned := store.(halogen.StoreVersioner[R])

	byKey := []schema.SortLevel{{Name: fixtures.key}}
	listed := check.list("", byKey)
	keys := check.keys(listed)
	assertSameKeys(t, name, "lists", keys, fixtures.keys)
	if again := check.keys(check.list("", byKey)); !slices.Equal(again, keys) {
		t.Fatalf("the store %s lists its records in another order each time: %q, then %q", name, keys, again)
	}

	switch {
	case fixtures.search != nil && capabilities.Searchable:
		found := check.keys(check.list(fixtures.search.text, byKey))
		assertSameKeys(t, name, fmt.Sprintf("finds for the search %q", fixtures.search.text), found, fixtures.search.keys)
	case fixtures.search != nil:
		t.Fatalf("the fixtures search, but the store %s doesn't: drop Search", name)
	case capabilities.Searchable:
		t.Fatalf("the store %s searches, but the fixtures give no Search to run", name)
	}

	switch {
	case fixtures.sort != "":
		if !slices.Contains(capabilities.Sortable, fixtures.sort) {
			t.Fatalf("the fixtures sort by %s, which the store %s doesn't sort by", fixtures.sort, name)
		}
		for _, descending := range []bool{false, true} {
			sorted := check.list("", []schema.SortLevel{{Name: fixtures.sort, Descending: descending}, byKey[0]})
			check.assertSorted(fixtures.sort, descending, sorted, keys)
		}
	case slices.ContainsFunc(capabilities.Sortable, func(column string) bool { return column != fixtures.key }):
		t.Fatalf("the store %s sorts, but the fixtures give no Sort whose values tie to run", name)
	}

	if finds {
		for i := range listed {
			check.finds(finder, keys[i], &listed[i], "lists it")
		}
	}
	if fixtures.outside != nil {
		if slices.Contains(keys, *fixtures.outside) {
			t.Fatalf("the store %s lists %s, which is outside the user's scope", name, *fixtures.outside)
		}
		if finds {
			check.finds(finder, *fixtures.outside, nil, "it is outside the user's scope")
		}
	}

	written := ""
	switch {
	case fixtures.create != nil && creates:
		created, err := creator.Create(ctx, fixtures.create, fixtures.user)
		if err != nil || created == nil {
			t.Fatalf("the store %s creates %v, failing with %v", name, created, err)
		}
		written = check.key(created)
		if finds {
			check.finds(finder, written, created, "created it")
		}
		check.lists(written, true, "created it")
	case fixtures.create != nil:
		t.Fatalf("the fixtures create, but the store %s doesn't: drop Create", name)
	case creates:
		t.Fatalf("the store %s creates, but the fixtures give no Create to run", name)
	}

	switch {
	case fixtures.update != nil && updates:
		key := fixtures.update.key
		if !finds {
			t.Fatalf("the store %s updates, but finds no record to update: implement Find", name)
		}
		record, err := finder.Find(ctx, key, fixtures.user)
		if err != nil || record == nil {
			t.Fatalf("the store %s doesn't find %s, which the fixtures update: %v", name, key, err)
		}
		version := ""
		if versioned {
			version = versioner.Version(record)
			stale := version + "-stale"
			refused, err := updater.Update(ctx, key, stale, fixtures.update.data, fixtures.user)
			switch {
			case err != nil:
				t.Fatalf("the store %s fails to refuse a stale update of %s: %v", name, key, err)
			case !refused.Stale:
				t.Fatalf("the store %s saves %s with the version %s, which isn't its own", name, key, stale)
			case check.json(refused.Record) != check.json(record):
				t.Fatalf("the store %s refuses a stale update of %s, but with the record as %s, not as it is, %s", name, key, check.json(refused.Record), check.json(record))
			}
			check.finds(finder, key, record, "refused a stale update of it")
		}
		saved, err := updater.Update(ctx, key, version, fixtures.update.data, fixtures.user)
		switch {
		case err != nil:
			t.Fatalf("the store %s fails to update %s with its own version %q: %v", name, key, version, err)
		case saved.Stale:
			t.Fatalf("the store %s refuses to update %s with its own version %q, which it gave the record", name, key, version)
		case saved.Record == nil:
			t.Fatalf("the store %s updates %s and returns no record", name, key)
		}
		written = check.key(saved.Record)
		check.finds(finder, written, saved.Record, "updated it")
	case fixtures.update != nil:
		t.Fatalf("the fixtures update, but the store %s doesn't: drop Update", name)
	case updates:
		t.Fatalf("the store %s updates, but the fixtures give no Update to run", name)
	}

	if deletes {
		key := written
		if key == "" && len(keys) > 0 {
			key = keys[0]
		}
		if key == "" {
			t.Fatalf("the store %s deletes, but the fixtures hold no record to delete", name)
		}
		if err := deleter.Delete(ctx, key, fixtures.user); err != nil {
			t.Fatalf("the store %s fails to delete %s: %v", name, key, err)
		}
		if finds {
			check.finds(finder, key, nil, "deleted it")
		}
		check.lists(key, false, "deleted it")
	}
}

// storeCheck is the store under test, its fixtures and the test.
type storeCheck[R, U any] struct {
	t        testing.TB
	ctx      context.Context
	store    halogen.TableSource[R, U]
	fixtures *StoreFixtures[R, U]
	name     string
}

// list returns every record that the store lists for search and sort, page
// by page, checking that the pages repeat none of them and that each page's
// total counts them all.
func (c storeCheck[R, U]) list(search string, sort []schema.SortLevel) []R {
	c.t.Helper()
	var records []R
	var totals []int
	seen := map[string]bool{}
	for page := 1; page <= storeMaxPages; page++ {
		read, err := c.store.Records(c.ctx, halogen.SourceQuery{Search: search, Sort: sort, Filters: map[string]schema.FilterValue{}, Page: page, PerPage: storePerPage}, c.fixtures.user)
		if err != nil {
			c.t.Fatalf("the store %s fails to list page %d, sorted by %v: %v", c.name, page, sort, err)
		}
		if read.Total != nil {
			totals = append(totals, *read.Total)
		}
		// A store without a total returns the row after the page, which
		// tells that another page follows.
		shown := read.Rows[:min(len(read.Rows), storePerPage)]
		for i := range shown {
			key := c.key(&shown[i])
			if seen[key] {
				c.t.Fatalf("the store %s lists %s on page %d again, sorted by %v", c.name, key, page, sort)
			}
			seen[key] = true
			records = append(records, shown[i])
		}
		more := len(read.Rows) > storePerPage
		if read.Total != nil {
			more = len(shown) == storePerPage && len(records) < *read.Total
		}
		if !more {
			break
		}
		if page == storeMaxPages {
			c.t.Fatalf("the store %s lists more than %d full pages, sorted by %v", c.name, storeMaxPages, sort)
		}
	}
	for _, total := range totals {
		if total != len(records) {
			c.t.Fatalf("the store %s lists %d records, sorted by %v, but counts %v on its pages", c.name, len(records), sort, totals)
		}
	}

	return records
}

// finds checks that the store finds expected under key, or nothing when
// expected is nil, after it did what after says.
func (c storeCheck[R, U]) finds(finder halogen.StoreFinder[R, U], key string, expected *R, after string) {
	c.t.Helper()
	found, err := finder.Find(c.ctx, key, c.fixtures.user)
	switch {
	case err != nil:
		c.t.Fatalf("the store %s fails to find %s: %v", c.name, key, err)
	case found != nil && expected == nil:
		c.t.Fatalf("the store %s finds %s, but %s", c.name, key, after)
	case found == nil && expected != nil:
		c.t.Fatalf("the store %s doesn't find %s, but %s", c.name, key, after)
	case found != nil && c.json(found) != c.json(expected):
		c.t.Fatalf("the store %s finds %s as %s, but %s as %s", c.name, key, c.json(found), after, c.json(expected))
	}
}

// lists checks that the store's list holds key, or doesn't, after it did
// what after says.
func (c storeCheck[R, U]) lists(key string, held bool, after string) {
	c.t.Helper()
	if slices.Contains(c.keys(c.list("", []schema.SortLevel{{Name: c.fixtures.key}})), key) == held {
		return
	}
	if held {
		c.t.Fatalf("the store %s doesn't list %s, but %s", c.name, key, after)
	}
	c.t.Fatalf("the store %s lists %s, but %s", c.name, key, after)
}

// key returns record's key as text.
func (c storeCheck[R, U]) key(record *R) string {
	c.t.Helper()
	value, ok := c.attributes(record)[c.fixtures.key]
	if !ok {
		c.t.Fatalf("the store %s's record has no %s", c.name, c.fixtures.key)
	}
	var text string
	if json.Unmarshal(value, &text) == nil {
		return text
	}

	return string(value)
}

// keys returns the keys of records, in their order.
func (c storeCheck[R, U]) keys(records []R) []string {
	keys := make([]string, len(records))
	for i := range records {
		keys[i] = c.key(&records[i])
	}

	return keys
}

// attributes returns record's JSON members, as the resource's pages read
// them.
func (c storeCheck[R, U]) attributes(record *R) map[string]jsontext.Value {
	c.t.Helper()
	var members map[string]jsontext.Value
	if err := json.Unmarshal([]byte(c.json(record)), &members); err != nil {
		c.t.Fatalf("the store %s's record isn't a JSON object: %v", c.name, err)
	}

	return members
}

// json returns record as JSON, its members sorted.
func (c storeCheck[R, U]) json(record *R) string {
	c.t.Helper()
	encoded, err := json.Marshal(record, json.Deterministic(true))
	if err != nil {
		c.t.Fatalf("the store %s's record doesn't encode: %v", c.name, err)
	}

	return string(encoded)
}

// assertSorted checks that sorted, the records listed by field one way and
// then by their key, hold the records whose keys byKey lists in the store's
// order of keys: ordered by the field, and by that order of keys where the
// field's values tie, of which the fixtures must have one.
func (c storeCheck[R, U]) assertSorted(field string, descending bool, sorted []R, byKey []string) {
	c.t.Helper()
	direction := "ascending"
	if descending {
		direction = "descending"
	}
	keys := c.keys(sorted)
	assertSameKeys(c.t, c.name, fmt.Sprintf("lists, sorted by %s %s,", field, direction), keys, byKey)
	tied := false
	for i := 1; i < len(sorted); i++ {
		first, second := c.attributes(&sorted[i-1])[field], c.attributes(&sorted[i])[field]
		if string(first) == string(second) {
			tied = true
			if slices.Index(byKey, keys[i-1]) > slices.Index(byKey, keys[i]) {
				c.t.Fatalf("the store %s, sorted by %s %s, lists %s after %s, whose %s ties with it, but its list by the key puts %s first: records that tie must follow their key", c.name, field, direction, keys[i], keys[i-1], field, keys[i])
			}
			continue
		}
		order, ok := compareValues(first, second)
		if !ok {
			continue
		}
		if descending {
			order = -order
		}
		if order > 0 {
			c.t.Fatalf("the store %s, sorted by %s %s, lists %s (%s) before %s (%s)", c.name, field, direction, keys[i-1], first, keys[i], second)
		}
	}
	if !tied {
		c.t.Fatalf("the fixtures sort by %s, but none of the records that the store %s lists tie on it: give two of them the same value", field, c.name)
	}
}

// compareValues returns the order of two JSON values of a field when it
// doesn't depend on a collation: numbers by their value, and moments by
// their RFC 3339 text. Other text is left to the store.
func compareValues(first, second jsontext.Value) (int, bool) {
	var a, b float64
	if json.Unmarshal(first, &a) == nil && json.Unmarshal(second, &b) == nil {
		return cmp.Compare(a, b), true
	}
	var x, y time.Time
	if json.Unmarshal(first, &x) == nil && json.Unmarshal(second, &y) == nil {
		return x.Compare(y), true
	}

	return 0, false
}

// assertSameKeys fails t unless keys are expected's, in any order.
func assertSameKeys(t testing.TB, name, did string, keys, expected []string) {
	t.Helper()
	got, want := slices.Sorted(slices.Values(keys)), slices.Sorted(slices.Values(expected))
	if !reflect.DeepEqual(got, want) && (len(got) > 0 || len(want) > 0) {
		t.Fatalf("the store %s %s %q, but the fixtures expect %q", name, did, got, want)
	}
}
