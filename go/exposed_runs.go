package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// under moves the fields of an invalid input under member, as a program's body nests them.
func under(member string, err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	moved := make(validation.Errors, 0, len(invalid.Fields))
	for _, field := range invalid.Fields {
		switch {
		case field.Field == "" || field.Field == member:
		case member == "selection" && field.Field == "selection":
		default:
			field.Field = member + "." + field.Field
		}
		moved = append(moved, field)
	}

	return &web.InputError{Fields: moved}
}

// keysIn reads a list of keys, each a string or a number.
func keysIn(value jsontext.Value) ([]string, bool) {
	var items []jsontext.Value
	if json.Unmarshal(value, &items) != nil {
		return nil, false
	}
	keys := []string{}
	for _, item := range items {
		if key, ok := keyIn(item); ok {
			keys = append(keys, key)
		}
	}

	return keys, true
}

func keyIn(value jsontext.Value) (string, bool) {
	switch value.Kind() {
	case '"':
		var key string
		return key, json.Unmarshal(value, &key) == nil
	case '0':
		return string(value), true
	}

	return "", false
}

// programSelection is the records that a program's run selects.
type programSelection struct {
	keys, except []string
	all          bool
	filters      map[string]jsontext.Value
	tab, lens    *string
	search       *string
}

func selectionOf(value jsontext.Value) (programSelection, error) {
	var selected programSelection
	if len(value) == 0 || value.Kind() == 'n' {
		return selected, nil
	}
	var members map[string]jsontext.Value
	if value.Kind() != '{' || json.Unmarshal(value, &members) != nil {
		return selected, refusedInput("selection", "The selection must be an object.")
	}
	var invalid validation.Errors
	for _, name := range slices.Sorted(maps.Keys(members)) {
		value, at := members[name], "selection."+name
		wrongType := false
		switch name {
		case "keys", "except":
			keys, ok := keysIn(value)
			if !ok {
				invalid.Add(at, "It must be a list of keys.")
			} else if name == "keys" {
				selected.keys = keys
			} else {
				selected.except = keys
			}
		case "all":
			wrongType = json.Unmarshal(value, &selected.all) != nil
		case "filters":
			wrongType = value.Kind() != '{' || json.Unmarshal(value, &selected.filters) != nil
		case "search", "tab", "lens":
			var text string
			wrongType = value.Kind() != '"' || json.Unmarshal(value, &text) != nil
			switch name {
			case "search":
				selected.search = &text
			case "tab":
				selected.tab = &text
			case "lens":
				selected.lens = &text
			}
		default:
			invalid.Add(at, fmt.Sprintf("`%s` isn't part of a selection.", name))
		}
		if wrongType {
			invalid.Add(at, "It isn't of the type that it takes.")
		}
	}
	if len(invalid) > 0 {
		return selected, &web.InputError{Fields: invalid}
	}

	return selected, nil
}

type runTarget int

const (
	runsOnResource runTarget = iota
	runsOnRecord
	runsOnRecords
)

// String is the target's name on the wire.
func (t runTarget) String() string {
	return [...]string{runsOnResource: "resource", runsOnRecord: "record", runsOnRecords: "records"}[t]
}

// programRun is what a program's run runs on: the resource, one record, or a selection of records, with the versions
// that the program sent of them.
type programRun struct {
	target    runTarget
	key       string
	selection programSelection
	versions  sentVersions
	// Whether it is checked alone, for the user to confirm it, which counts no run.
	asks bool
	// offersUndo keeps what an undoable run changed, and its toast with the Undo that the panel's own run offers, for
	// a caller that shows it, as the assistant's step does.
	offersUndo bool
}

func runOn(bulk bool, selected programSelection) (programRun, error) {
	if bulk {
		narrows := selected.tab != nil || selected.lens != nil || selected.search != nil || len(selected.filters) > 0 || len(selected.except) > 0
		if selected.all && len(selected.keys) == 0 || !selected.all && !narrows {
			return programRun{target: runsOnRecords, selection: selected}, nil
		}
		return programRun{}, refusedInput("selection", "A selection is `keys`, or `all` with an optional `tab` or `lens`, `search`, `filters` and `except`.")
	}
	if selected.all || len(selected.keys) > 1 {
		return programRun{}, refusedInput("selection.keys", "This action runs on one record: name its key alone.")
	}
	if len(selected.keys) == 1 {
		return programRun{target: runsOnRecord, key: selected.keys[0]}, nil
	}

	return programRun{target: runsOnResource}, nil
}

// sentVersions are the versions that a program sent of the records that it runs on, as a read gave them.
type sentVersions struct {
	// sent is whether the program sent any.
	sent bool
	// any runs on the records whatever their versions.
	any bool
	of  func(key string) (string, bool)
}

// missingVersions is a run of an action that requires its records' versions, of which the program sent none of keys.
type missingVersions struct {
	keys []string
}

func (e *missingVersions) Error() string {
	return "halogen: the run lacks the versions of the records " + strings.Join(e.keys, ", ")
}

// changedVersion is a run over versions that the records of keys no longer have.
type changedVersion struct {
	keys  []string
	cause error
}

func (e *changedVersion) Error() string {
	return e.cause.Error()
}

func (e *changedVersion) Unwrap() error {
	return e.cause
}

// readyRun is a run that the policies, the records' versions, the action's rate limit and the input let through. Nothing
// has run yet.
type readyRun struct {
	keys []string
	run  func() (ranAction, error)
}

// ranAction is what a run did: the outcome of each record with the action's data, or the batch of the queue that runs
// it on so many records, under its label.
type ranAction struct {
	outcomes []schema.RecordOutcome
	// routeKeys find the records of outcomes that name another key, nil when they name the route's.
	routeKeys []string
	data      jsontext.Value
	batch     string
	label     string
	records   int
	// toast is what the panel's own run would have told, with its Undo, for a caller that offers it.
	toast *offeredToast
}

// The run's data is null without any.
func ranWith(outcomes []schema.RecordOutcome, result *bind.Result) (ranAction, error) {
	ran := ranAction{outcomes: outcomes, data: jsontext.Value("null")}
	if ran.outcomes == nil {
		ran.outcomes = []schema.RecordOutcome{}
	}
	if result != nil {
		if result.DataErr != nil {
			return ranAction{}, fmt.Errorf("the action's data doesn't encode: %w", result.DataErr)
		}
		if len(result.Data) > 0 {
			ran.data = result.Data
		}
	}

	return ran, nil
}

// action is the action that the run names where it runs: a record's, the resource's, or the toolbar's. A program runs
// neither a link nor an action that opens a page, and deletes through the record's own delete.
func (e exposed) action(name string, target runTarget) (*bind.Action, error) {
	pg := e.pages()
	ran := func(action *bind.Action) bool {
		switch action.Builtin {
		case bind.BuiltinNone, bind.BuiltinRestore, bind.BuiltinForceDelete:
			return true
		}
		return false
	}
	switch target {
	case runsOnRecords:
		if action, ok := findAction(pg.placed(placeToolbar), name); ok && action.Kind == bind.ActionBulk && (ran(action) || action.Builtin == bind.BuiltinDelete) {
			return action, nil
		}
	case runsOnRecord:
		if action, ok := pg.recordAction(name); ok && action.Kind == bind.ActionRecord && ran(action) {
			return action, nil
		}
	case runsOnResource:
		if action, ok := pg.recordLessAction(name); ok && action.Builtin == bind.BuiltinNone {
			return action, nil
		}
	}

	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

// A program can't give the password that an action asks for, nor download the file that one answers with, nor upload the
// one that another requires. It would put the values that one reveals in an answer that it may keep, or lose them.
func refuseProgramRun(ctx context.Context, action *bind.Action) error {
	if confirms := action.Schema.RequiresPasswordConfirmation; confirms != nil && *confirms {
		return web.Errorf(http.StatusLocked, "%s", "This action asks for the user's password, which only the panel's pages take: run it there.")
	}
	if action.Downloads && !isQueued(action) {
		return web.Errorf(http.StatusNotAcceptable, "%s", "This action answers with a file, which only the panel's pages download: run it there.")
	}
	if action.Reveals {
		return web.Errorf(http.StatusNotAcceptable, "%s", "This action answers with values that only the panel's pages show: run it there.")
	}
	requires := slices.DeleteFunc(slices.Clone(action.Inputs), func(input bind.Input) bool { return !requiresFile(input) })
	if len(requires) == 0 {
		return nil
	}
	access, err := bind.ResolveAccess(ctx, requires)
	if err != nil {
		return err
	}
	if slices.ContainsFunc(requires, func(input bind.Input) bool { return !access.IsHidden(input.Field.Column) }) {
		return web.Errorf(http.StatusNotAcceptable, "%s", "This action takes a file, which only the panel's pages upload: run it there.")
	}

	return nil
}

func requiresFile(input bind.Input) bool {
	for _, field := range bind.FieldsOf([]bind.Input{input}, "") {
		if (holdsFiles(field) || handsFiles(field)) && slices.Contains(field.RequiredOn, schema.OperationCreate) {
			return true
		}
	}

	return false
}

// ready checks the run as the pages that show the action check theirs, and answers what runs it.
func (e exposed) ready(r *web.Request, action *bind.Action, run programRun, input jsontext.Value) (readyRun, error) {
	if err := refuseProgramRun(r.Context(), action); err != nil {
		return readyRun{}, err
	}
	pg, name := e.pages(), action.Schema.Name
	switch run.target {
	case runsOnRecord:
		if err := pg.refuseReadOnly(r, name, runRecord); err != nil {
			return readyRun{}, err
		}
		return e.readyOnRecord(r, pg, action, run, input)
	case runsOnResource:
		if err := pg.refuseReadOnly(r, name, runNoRecord); err != nil {
			return readyRun{}, err
		}
		return e.readyOnResource(r, pg, action, run, input)
	}
	if err := pg.refuseReadOnly(r, name, runSelection); err != nil {
		return readyRun{}, err
	}

	return e.readyOnRecords(r, pg, action, run, input)
}

func (e exposed) requiresVersions(action *bind.Action) bool {
	return requiresVersion(action) && !e.resource.withoutVersionCheck
}

// takesVersions reports whether the run goes by its records' versions: where the action requires them, or wherever the
// application's own code sends one.
func (e exposed) takesVersions(action *bind.Action, sent sentVersions) bool {
	if e.at == bind.InterfaceProgram {
		return sent.sent && !e.resource.withoutVersionCheck
	}

	return e.requiresVersions(action)
}

// A program sends the version that a read gave, and the run takes the record's own, which it compares again on the
// record that it locks.
func (e exposed) ownVersion(r *web.Request, record any, key, sent string) (string, error) {
	current, err := e.resource.formVersion(r, record)
	if err != nil {
		return "", err
	}
	if current.String() != sent {
		return "", e.staleRecords(r, []string{key}, []any{record})
	}
	own, err := e.resource.recordVersion(r, record)

	return own.String(), err
}

// staleRecords refuses a run over the versions that records, those of keys, no longer have, by up to three of their
// titles: nothing ran, and the model asks the user again over the records as they are.
func (e exposed) staleRecords(r *web.Request, keys []string, records []any) error {
	var named []string
	for _, record := range records[:min(len(records), namedRecords)] {
		title, err := e.viewedTitle(r, record)
		if err != nil {
			return err
		}
		named = append(named, "“"+title+"”")
	}
	titles := strings.Join(named, ", ")
	if more := len(records) - len(named); more > 0 {
		titles = e.panel.trans(r, "bulk_actions.records_and_more", map[string]string{"records": titles, "more": strconv.Itoa(more)})
	}
	message := localize.Replace(e.panel.transChoice(r, "ai.errors.stale", len(records)), map[string]string{"records": titles})

	return &changedVersion{keys: keys, cause: web.Errorf(http.StatusConflict, "%s", message)}
}

func (e exposed) readyOnRecord(r *web.Request, pg *resourcePages, action *bind.Action, run programRun, input jsontext.Value) (readyRun, error) {
	key := run.key
	record, err := e.resource.find(r, key)
	if err != nil {
		return readyRun{}, err
	}
	if err := pg.offers(r, action, record); err != nil {
		return readyRun{}, err
	}
	var version string
	if e.takesVersions(action, run.versions) {
		if !run.versions.sent {
			return readyRun{}, &missingVersions{[]string{key}}
		}
		routeKey, err := e.resource.routeKeyOf(record)
		if err != nil {
			return readyRun{}, err
		}
		if run.versions.any {
			var own schema.StoredVersion
			own, err = e.resource.recordVersion(r, record)
			version = own.String()
		} else {
			// The version of another record is none of this one's.
			sent, _ := run.versions.of(routeKey)
			version, err = e.ownVersion(r, record, key, sent)
		}
		if err != nil {
			return readyRun{}, err
		}
	}
	if !run.asks {
		if err := pg.throttleRun(r, action, key); err != nil {
			return readyRun{}, err
		}
	}
	asked, err := pg.prepareProgram(r, action, input)
	if err != nil {
		return readyRun{}, err
	}
	asked.version = version

	return readyRun{keys: []string{key}, run: func() (ranAction, error) {
		if isQueued(action) {
			label, batch, err := pg.enqueue(r, asked, queuedRecord, []string{key}, "")
			return ranAction{batch: batch, label: label, records: 1}, err
		}
		running := r
		if run.offersUndo {
			running = pg.collectUndo(r, action)
		}
		var result *bind.Result
		var err error
		if action.Builtin == bind.BuiltinNone {
			var ran runAnswer
			ran, err = pg.run(running, asked.onRecord(key, record))
			result = ran.result
		} else {
			err = db.Transaction(running, func(ctx context.Context) error {
				current, err := e.resource.lockRecord(ctx, record)
				if err != nil {
					return err
				}
				return pg.runRecovery(ctx, action, current, "")
			})
		}
		if _, changed := errors.AsType[*changedVersion](err); changed {
			return ranAction{}, e.staleRecords(r, []string{key}, []any{record})
		}
		if err != nil {
			return ranAction{}, under("input", err)
		}
		ran, err := ranWith([]schema.RecordOutcome{{Key: key, Outcome: schema.OutcomeSucceeded}}, result)
		if err == nil && run.offersUndo && (action.Undoable || result != nil && result.Undo != nil) {
			ran.toast, err = keptToast(running, func(r *web.Request) error {
				return pg.offerRecordUndo(r, pg.panel.toastOf(r, result), result, key)
			})
		}

		return ran, err
	}}, nil
}

func (e exposed) readyOnResource(r *web.Request, pg *resourcePages, action *bind.Action, run programRun, input jsontext.Value) (readyRun, error) {
	if err := pg.offers(r, action, nil); err != nil {
		return readyRun{}, err
	}
	if !run.asks {
		if err := pg.throttleRun(r, action, ""); err != nil {
			return readyRun{}, err
		}
	}
	asked, err := pg.prepareProgram(r, action, input)
	if err != nil {
		return readyRun{}, err
	}

	return pg.readyAlone(r, asked, onResource(pg.resource.Labels().Slug, action.Schema.Name)), nil
}

// prepareProgram validates input, what a program sends for the action's modal.
func (pg *resourcePages) prepareProgram(ctx context.Context, action *bind.Action, input jsontext.Value) (actionRun, error) {
	values, err := validate.Members(input)
	if err != nil {
		return actionRun{}, err
	}
	run, err := pg.prepare(ctx, actionRun{action: action, values: values})

	return run, under("input", err)
}

func (pg *resourcePages) readyAlone(r *web.Request, run actionRun, place runPlace) readyRun {
	return readyRun{run: func() (ranAction, error) {
		if isQueued(run.action) && place.queued != "" {
			label, batch, err := pg.enqueue(r, run, place.queued, nil, place.page)
			return ranAction{batch: batch, label: label}, err
		}
		ran, err := pg.run(r, run.at(place))
		if err != nil {
			return ranAction{}, under("input", err)
		}
		return ranWith(nil, ran.result)
	}}
}

// A program's run checks every version that it sent before any record runs, where the panel's skips each record that
// changed. One that changes between the check and its lock is still skipped.
func (e exposed) readyOnRecords(r *web.Request, pg *resourcePages, action *bind.Action, run programRun, input jsontext.Value) (readyRun, error) {
	if err := pg.panel.accounts.CheckAction(r, action.Schema, nil, false); err != nil {
		return readyRun{}, err
	}
	keys, err := e.selectedKeys(r, action, run.selection)
	if err != nil {
		return readyRun{}, err
	}
	var versions map[string]string
	if e.takesVersions(action, run.versions) && !run.versions.any {
		if versions, err = e.ownVersions(r, keys, run.versions); err != nil {
			return readyRun{}, err
		}
	}
	if !run.asks {
		if err := pg.throttleRun(r, action, ""); err != nil {
			return readyRun{}, err
		}
	}
	asked, err := pg.prepareProgram(r, action, input)
	if err != nil {
		return readyRun{}, err
	}
	asked.versions, asked.batch, asked.withoutTitles = versions, str.ULID(), !e.reads()
	pg.namesViewed = true

	return readyRun{keys: keys, run: func() (ranAction, error) {
		if isQueued(action) {
			label, batch, err := pg.enqueue(r, asked, queuedBulk, keys, "")
			return ranAction{batch: batch, label: label, records: len(keys)}, err
		}
		ctx, tell := gather(r.Context())
		defer tell()
		running := r.WithContext(ctx)
		if run.offersUndo {
			running = pg.collectUndo(running, action)
		}
		answer, err := pg.run(running, asked.onKeys(keys))
		outcomes, result := answer.outcomes, answer.result
		if err != nil {
			return ranAction{}, under("input", err)
		}
		var toast *offeredToast
		if run.offersUndo {
			if toast, err = keptToast(running, func(r *web.Request) error { return pg.bulkToast(r, action, outcomes) }); err != nil {
				return ranAction{}, err
			}
		}
		if e.exposure().KeptOut != nil || !e.reads() {
			untitle(outcomes)
		}
		ran, err := ranWith(outcomes, result)
		ran.toast = toast

		return ran, err
	}}, nil
}

// A record that is gone has no version to compare, and its run rejects it. The application's own code may send the versions
// of some records alone.
func (e exposed) ownVersions(r *web.Request, keys []string, sent sentVersions) (map[string]string, error) {
	missing := &missingVersions{}
	asked := map[string]string{}
	for _, key := range keys {
		if version, ok := sent.of(key); ok {
			asked[key] = version
		} else if e.at != bind.InterfaceProgram {
			missing.keys = append(missing.keys, key)
		}
	}
	if len(missing.keys) > 0 || !sent.sent {
		return nil, missing
	}
	// Every version is checked before any refusal, which names each record that changed.
	versions := map[string]string{}
	var staleKeys []string
	var stale []any
	for _, key := range keys {
		if _, ok := asked[key]; !ok {
			continue
		}
		record, err := e.resource.find(r, key)
		if web.StatusOf(err) == http.StatusNotFound {
			continue
		}
		if err != nil {
			return nil, err
		}
		current, err := e.resource.formVersion(r, record)
		if err != nil {
			return nil, err
		}
		if current.String() != asked[key] {
			staleKeys, stale = append(staleKeys, key), append(stale, record)
			continue
		}
		own, err := e.resource.recordVersion(r, record)
		if err != nil {
			return nil, err
		}
		versions[key] = own.String()
	}
	if len(stale) > 0 {
		return nil, e.staleRecords(r, staleKeys, stale)
	}

	return versions, nil
}

// untitle takes the records' titles out of outcomes, which a title's function may compute from a field that the program
// doesn't read.
func untitle(outcomes []schema.RecordOutcome) {
	for i := range outcomes {
		outcomes[i].Title = nil
	}
}

// selectedKeys resolves a selection to its records' keys, up to the most that a run takes.
func (e exposed) selectedKeys(r *web.Request, action *bind.Action, selected programSelection) ([]string, error) {
	asked := url.Values{}
	for name, text := range map[string]*string{"tab": selected.tab, "lens": selected.lens} {
		if text != nil {
			asked.Set(name, *text)
		}
	}
	list, asked, err := e.listFor(r, asked)
	if err != nil {
		return nil, err
	}
	most := int(list.resource.declaration().schema.Table.MaxSelectableRecords)
	if isQueued(action) {
		most = maxQueuedRecords
	}
	tooMany := refusedInput("selection", fmt.Sprintf("The selection holds more than %d records.", most))
	if !selected.all {
		keys, seen := []string{}, map[string]bool{}
		for _, key := range selected.keys {
			if !seen[key] {
				seen[key], keys = true, append(keys, key)
			}
		}
		if len(keys) > most {
			return nil, tooMany
		}
		return keys, nil
	}
	if e.requiresVersions(action) {
		return nil, refusedInput("selection", "This action runs on the records whose versions it sends: select them by their keys.")
	}
	// A store's records are selected one at a time, never by a query.
	if e.resource.isStored() {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if selected.search != nil {
		asked.Set("search", *selected.search)
	}
	var invalid validation.Errors
	for name, value := range selected.filters {
		if !holdsFilter(value) {
			invalid.Add("filters."+name, "The list can't read this, and the selection would hold more records without it.")
			continue
		}
		filterParams(asked, "filter["+name+"]", value)
	}
	if len(invalid) > 0 {
		return nil, under("selection", &web.InputError{Fields: invalid})
	}
	seen, err := list.resource.tableFor(r)
	if err != nil {
		return nil, err
	}
	query, _, err := list.clientQuery(r, seen.list, asked)
	if err != nil {
		return nil, under("selection", err)
	}
	keys, fits, err := list.resource.matchingKeys(r, query, selected.except, most)
	if err != nil {
		return nil, err
	}
	if !fits {
		return nil, tooMany
	}

	return keys, nil
}

// A query string holds neither a blank value nor an empty list or object, which would leave the filter out.
func holdsFilter(value jsontext.Value) bool {
	switch value.Kind() {
	case '"':
		return !isBlankText(value)
	case '[':
		var items []jsontext.Value
		return json.Unmarshal(value, &items) == nil && len(items) > 0 && !slices.ContainsFunc(items, func(item jsontext.Value) bool {
			return !slices.Contains([]jsontext.Kind{'"', '0', 't', 'f'}, item.Kind()) || !holdsFilter(item)
		})
	case '{':
		var fields map[string]jsontext.Value
		if json.Unmarshal(value, &fields) != nil {
			return false
		}
		// A blank field sets nothing.
		maps.DeleteFunc(fields, func(_ string, field jsontext.Value) bool { return field.Kind() == 'n' || isBlankText(field) })
		return len(fields) > 0 && !slices.ContainsFunc(slices.Collect(maps.Values(fields)), func(field jsontext.Value) bool { return !holdsFilter(field) })
	}

	return true
}

func isBlankText(value jsontext.Value) bool {
	var text string

	return value.Kind() == '"' && json.Unmarshal(value, &text) == nil && bind.AskedText(text) == ""
}

// A filter's JSON is its query string's: a list as key[], and an object as key[field].
func filterParams(values url.Values, key string, value jsontext.Value) {
	switch value.Kind() {
	case '"':
		var text string
		if json.Unmarshal(value, &text) == nil {
			values.Add(key, text)
		}
	case '0', 't', 'f':
		values.Add(key, string(value))
	case '[':
		var items []jsontext.Value
		if json.Unmarshal(value, &items) == nil {
			for _, item := range items {
				filterParams(values, key+"[]", item)
			}
		}
	case '{':
		var fields map[string]jsontext.Value
		if json.Unmarshal(value, &fields) == nil {
			for name, field := range fields {
				filterParams(values, key+"["+name+"]", field)
			}
		}
	}
}

// panelRun is an action of the panel, or of the page that shows it in its header, which an interface opens.
type panelRun struct {
	panel  *panel
	action *bind.Action
	page   *schemaPage
}

// The boot found one place alone for each name that an interface opens.
func (p *panel) panelRun(name string) (panelRun, bool) {
	if action, ok := p.ownAction(name); ok {
		return panelRun{panel: p, action: action}, true
	}
	for _, page := range p.pages {
		if action, ok := findAction(page.boundHeader, name); ok && action.Kind == bind.ActionPage {
			return panelRun{panel: p, action: action, page: page}, true
		}
	}

	return panelRun{}, false
}

// needsSubscription reports whether the action's page, or else the panel, needs the tenant's subscription.
func (o panelRun) needsSubscription() bool {
	var own *bool
	if o.page != nil {
		own = subscriptionOf(o.page)
	}

	return o.panel.requiresSubscription(own)
}

// subscribed refuses the action that needs a subscription which the tenant lacks.
func (o panelRun) subscribed(ctx context.Context) error {
	if !o.needsSubscription() {
		return nil
	}

	return o.panel.unsubscribed(ctx)
}

// shows asks whether the user may run the action, whatever password it asks for.
func (o panelRun) shows(r *web.Request) error {
	if err := o.subscribed(r); err != nil {
		return err
	}
	if o.page != nil {
		if err := o.page.allows(r); err != nil {
			return err
		}
	}

	return (&resourcePages{panel: o.panel}).shows(r, o.action, nil)
}

// ready checks the run as the page of the action checks its own, and answers what runs it. One that asks is checked
// alone, for the user to confirm it.
func (o panelRun) ready(r *web.Request, input jsontext.Value, asks bool) (readyRun, error) {
	if o.page != nil {
		if err := o.page.allows(r); err != nil {
			return readyRun{}, err
		}
	}
	if err := refuseProgramRun(r.Context(), o.action); err != nil {
		return readyRun{}, err
	}
	pages, name := &resourcePages{panel: o.panel}, o.action.Schema.Name
	if err := pages.offers(r, o.action, nil); err != nil {
		return readyRun{}, err
	}
	place := onPanel("panel|" + name)
	if o.page != nil {
		place = onPage(o.page.path(), o.action, name)
	}
	if !asks {
		if err := pages.throttle(r, o.action.RateLimit, place.scope); err != nil {
			return readyRun{}, err
		}
	}
	run, err := pages.prepareProgram(r, o.action, input)
	if err != nil {
		return readyRun{}, err
	}

	return pages.readyAlone(r, run, place), nil
}
