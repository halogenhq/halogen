package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// listPage answers the page of the list that query asks for, or that cursor goes on with, each record as the list shows it
// or as the exposure's representation builds it. A model reads a value best beside its label, where code compares it alone.
// It answers each one's model beside it, nil for a row of a store that has none, and counts every record that matches, as
// far as the list's limit or else mostCounted, however the list pages.
func (e exposed) listPage(r *web.Request, query url.Values, cursor *string, summaries bool) (*RecordList, []any, error) {
	if cursor != nil {
		if len(query) > 0 {
			return nil, nil, refusedInput("cursor", "A cursor reads on the list it came from: send it alone.")
		}
		var err error
		if query, err = e.readCursor(r, *cursor); err != nil {
			return nil, nil, err
		}
	}
	reads := maps.Clone(query)
	if summaries {
		reads.Set("summaries", "true")
	}
	request := e.within(listRequest(r, reads))
	listed, err := e.list(request)
	if err != nil {
		return nil, nil, err
	}
	answer := &RecordList{Records: []ListedRecord{}, Groups: listed.page.Groups, Summaries: listed.page.Summaries}
	list, _, err := e.listFor(r, reads)
	if err != nil {
		return nil, nil, err
	}
	if err := answer.count(listed.page.Page, list.resource.resolved.list.CountLimit); err != nil {
		return nil, nil, err
	}
	if answer.Count == nil && !list.resource.isStored() {
		if answer.Count, answer.IsCountCapped, err = list.resource.countMatching(request, listed.query); err != nil {
			return nil, nil, err
		}
	}
	following, ok, err := followingPage(listed.page.Page, query)
	if err != nil {
		return nil, nil, err
	}
	if ok {
		if answer.Next, err = e.cursor(r, following); err != nil {
			return nil, nil, err
		}
	}
	declared, err := list.resource.declaredFor(request)
	if err != nil {
		return nil, nil, err
	}
	var labels valueLabels
	if e.at == bind.InterfaceAI {
		if labels, err = labelsIn(declared.Table.Columns, "labels"); err != nil {
			return nil, nil, err
		}
	}
	represents := e.exposure().Represent != nil
	var represented []schema.ResourceRecord
	if represents {
		if represented, err = e.representedRows(request, listed.records); err != nil {
			return nil, nil, err
		}
	}
	versioned := !e.resource.withoutVersionCheck &&
		(hasEditableCells(declared.Table) || slices.ContainsFunc(bind.Actions(e.pages().placed(placeToolbar)), requiresVersion))
	var models []any
	for i, row := range listed.rows {
		key, _ := textIn(row[e.resource.resolved.routeKey])
		record := ListedRecord{Key: key, Title: e.rowTitle(row), Attributes: row}
		if represents && i < len(represented) {
			if record.Attributes = represented[i]; record.Attributes == nil {
				continue
			}
		}
		record.Attributes = e.shaped(record.Attributes)
		if e.at == bind.InterfaceAI {
			if record.Attributes, err = labels.attributes(record.Attributes); err != nil {
				return nil, nil, err
			}
		}
		if versioned && i < len(listed.records) && listed.records[i] != nil {
			if record.Version, err = e.resource.formVersion(request, listed.records[i]); err != nil {
				return nil, nil, err
			}
		}
		answer.Records = append(answer.Records, record)
		var model any
		if i < len(listed.records) {
			model = listed.records[i]
		}
		models = append(models, model)
	}

	return answer, models, nil
}

// The most records that a program's list counts where its own pages count none.
const mostCounted = 10_000

// countMatching counts the records of the list that query asks for, and tells whether more match than it counts.
func (r *resource) countMatching(ctx context.Context, query schema.TableQuery) (*int64, bool, error) {
	matching, err := r.matching(ctx, query)
	if err != nil {
		return nil, false, err
	}
	limit := mostCounted
	if own := r.resolved.list.CountLimit; own > 0 {
		limit = min(own, limit)
	}
	counts, err := bind.Counts(ctx, []*db.Query{matching.Reorder().Select(bind.TableOf(r.model.Type()) + "." + r.resolved.keyColumn)}, limit)
	if err != nil {
		return nil, false, err
	}

	return new(min(counts[0], int64(limit))), counts[0] > int64(limit), nil
}

// count reads how many records match. Past its limit, the count tells only that more match than the limit (D42), and a
// list that counts none has no total.
func (l *RecordList) count(page map[string]jsontext.Value, limit int) error {
	if total, ok := page["total"]; ok {
		if err := json.Unmarshal(total, &l.Count); err != nil {
			return err
		}
	}
	if l.Count != nil && limit > 0 && *l.Count > int64(limit) {
		l.Count, l.IsCountCapped = new(int64(limit)), true
	}

	return nil
}

func followingPage(page map[string]jsontext.Value, query url.Values) (url.Values, bool, error) {
	var at struct {
		Cursor *string `json:"next_cursor"`
		URL    *string `json:"next_page_url"`
		Page   int     `json:"current_page"`
	}
	if err := remarshal(page, &at); err != nil {
		return nil, false, err
	}
	query.Del("cursor")
	query.Del("page")
	switch {
	case at.Cursor != nil:
		query.Set("cursor", *at.Cursor)
	case at.URL != nil:
		query.Set("page", strconv.Itoa(max(at.Page, 1)+1))
	default:
		return nil, false, nil
	}

	return query, true, nil
}

const cursorLifetime = time.Hour

// listCursor is where a list goes on, sealed, for the user and the list that it came from.
type listCursor struct {
	Workplace string    `json:"workplace"`
	User      string    `json:"user"`
	Resource  string    `json:"resource"`
	Query     string    `json:"query"`
	Expires   time.Time `json:"expires"`
}

func (e exposed) cursor(r *web.Request, query url.Values) (string, error) {
	return crypt.Encrypt(r, listCursor{
		Workplace: originOf(r, e.panel, "").workplace(), User: auth.ID(r), Resource: e.resource.labels.Slug,
		Query: query.Encode(), Expires: date.Now(r).Add(cursorLifetime),
	})
}

func (e exposed) readCursor(r *web.Request, sealed string) (url.Values, error) {
	cursor, err := crypt.Decrypt[listCursor](r, sealed)
	if err != nil || cursor.Workplace != originOf(r, e.panel, "").workplace() || cursor.User != auth.ID(r) ||
		cursor.Resource != e.resource.labels.Slug || !cursor.Expires.After(date.Now(r)) {
		return nil, web.Errorf(http.StatusGone, "%s", "The cursor has expired or belongs to another list: list the records again.")
	}

	return url.ParseQuery(cursor.Query)
}

// rowTitle is the title that a row carries, from no field that the exposure keeps out.
func (e exposed) rowTitle(row schema.ResourceRecord) *string {
	kept, column := e.exposure().KeptOut, e.resource.resolved.titleColumn
	title, ok := textIn(row[schema.RecordTitle])
	if !ok || kept != nil {
		if column == "" || kept.Holds(column) {
			return nil
		}
		if ok && e.resource.titleFunc == nil {
			return &title
		}
		if title, ok = textIn(row[column]); !ok {
			return nil
		}
	}

	return &title
}

// title names the record from no field that the exposure keeps out, or by its key. The resource's own title may be
// computed from one of them.
func (e exposed) title(ctx context.Context, record any) (string, error) {
	if !e.reads() {
		return e.resource.routeKeyOf(record)
	}
	kept := e.exposure().KeptOut
	var title string
	var err error
	if kept == nil {
		title, err = e.resource.recordTitle(ctx, record)
	} else if !kept.Holds(e.resource.resolved.titleColumn) {
		title, err = e.resource.columnTitle(ctx, record)
	}
	if err != nil || title != "" {
		return title, err
	}

	return e.resource.routeKeyOf(record)
}

// viewedTitle is title for a record that the user may view, or else its key.
func (e exposed) viewedTitle(r *web.Request, record any) (string, error) {
	allowed, err := isAllowed(e.authorizeView(r, record))
	if err != nil {
		return "", err
	}
	if !allowed {
		return e.resource.routeKeyOf(record)
	}

	return e.title(r, record)
}

// relations are the relationships of the resource's model that a program may learn the related record's key from, each
// with the resource that shows the related records to it.
func (e exposed) relations(r *web.Request) (map[string]relatedResource, error) {
	access, err := e.resource.readerAccess(r, programReader)
	if err != nil {
		return nil, err
	}
	reachable := e.panel.reachable(r)
	relations := map[string]relatedResource{}
	for relation := range bind.BelongsTo(e.resource.modelType()) {
		column := relation.ForeignKey
		if relation.OwnerKey == "" || e.exposure().KeptOut.Holds(column) || access.IsHidden(column) {
			continue
		}
		if related, ok := e.panel.linkedResourceOf(relation.Related); ok && slices.Contains(reachable, related) {
			relations[column] = relatedResource{related, relation.OwnerKey}
		}
	}

	return relations, nil
}

type relatedResource struct {
	resource *resource
	ownerKey string
}

// addMorphs adds the polymorphic relationships of the resource's form to relations, each with the resource of the type
// that the record holds.
func (e exposed) addMorphs(r *web.Request, record any, relations map[string]relatedResource) error {
	access, err := e.resource.readerAccess(r, programReader)
	if err != nil {
		return err
	}
	for _, input := range e.resource.resolved.inputs {
		column := input.Field.Column
		if input.Morph == nil || e.exposure().KeptOut.Holds(column) || access.IsHidden(column) {
			continue
		}
		kind, err := columnValue(record, input.Morph.Kind.Column)
		if err != nil {
			return err
		}
		chosen := input.OfMorph(keyText(reflect.ValueOf(kind)))
		if chosen.Related == nil {
			continue
		}
		if related, ok := e.panel.linkedResourceOf(chosen.Related); ok && slices.Contains(e.panel.reachable(r), related) {
			relations[column] = relatedResource{related, related.resolved.keyColumn}
		}
	}

	return nil
}

// related names the records that the record belongs to, of those that reads lets the caller read.
func (e exposed) related(r *web.Request, record any, reads func(related *resource, one any) (bool, error)) ([]RelatedRecord, error) {
	related := []RelatedRecord{}
	if e.resource.isStored() {
		return related, nil
	}
	relations, err := e.relations(r)
	if err != nil {
		return nil, err
	}
	if err := e.addMorphs(r, record, relations); err != nil {
		return nil, err
	}
	for _, column := range slices.Sorted(maps.Keys(relations)) {
		of := relations[column]
		if _, ok := bind.ColumnField(e.resource.model.Type(), column); !ok {
			continue
		}
		value, err := columnValue(record, column)
		if err != nil {
			return nil, err
		}
		if held := reflect.ValueOf(value); held.Kind() == reflect.Pointer {
			if held.IsNil() {
				continue
			}
			value = held.Elem().Interface()
		}
		found, err := of.resource.includingTrash(r).WhereIn(of.ownerKey, []any{value}).Get(r)
		if err != nil {
			return nil, err
		}
		for _, one := range found {
			readable, err := reads(of.resource, one)
			if err != nil {
				return nil, err
			}
			if !readable {
				continue
			}
			key, err := of.resource.routeKeyOf(one)
			if err != nil {
				return nil, err
			}
			related = append(related, RelatedRecord{Field: column, Resource: of.resource.labels.Slug, Key: key})
		}
	}

	return related, nil
}
