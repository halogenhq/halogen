package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

type runArguments struct {
	Resource  *string                   `json:"resource,omitzero" jsonschema:"The resource that has the action. Leave it out for an action of the admin panel alone."`
	Parent    *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Action    string                    `json:"action" jsonschema:"The action's name from describe-resources."`
	Keys      []recordKey               `json:"keys,omitzero" jsonschema:"The keys of the records."`
	Selection *selectionArgument        `json:"selection,omitzero" jsonschema:"Records by their keys, or all that match but those in except."`
	Input     map[string]jsontext.Value `json:"input,omitzero" jsonschema:"Values as the action's schema in describe-resources gives them."`
	Version   jsontext.Value            `json:"version,omitzero" jsonschema:"The record's version, as it was read."`
	Versions  map[string]jsontext.Value `json:"versions,omitzero" jsonschema:"Record versions by key."`
	// The arguments of a relationship's action.
	Relationship *string    `json:"relationship,omitzero" jsonschema:"A relationship from describe-resources, whose action is attach, associate, detach or dissociate."`
	Record       *recordKey `json:"record,omitzero" jsonschema:"With relationship, the key of the record whose relation changes."`
}

// namesNothing is whether the call names the records of a run and names none, where one that leaves them out asks for a
// run on no record.
func (a runArguments) namesNothing() bool {
	return a.Selection != nil && a.Selection.isEmpty() || a.Selection == nil && a.Keys != nil && len(a.Keys) == 0
}

type selectionArgument struct {
	Keys    []recordKey               `json:"keys,omitzero"`
	All     bool                      `json:"all,omitzero"`
	Tab     *string                   `json:"tab,omitzero"`
	Lens    *string                   `json:"lens,omitzero"`
	Search  *string                   `json:"search,omitzero"`
	Filters map[string]jsontext.Value `json:"filters,omitzero"`
	Except  []recordKey               `json:"except,omitzero"`
}

// isEmpty is whether the selection names no record, which a model sends of a list that it read as empty.
func (a selectionArgument) isEmpty() bool {
	return !a.All && a.Keys != nil && len(a.Keys) == 0 && a.Tab == nil && a.Lens == nil && a.Search == nil && len(a.Filters) == 0 && len(a.Except) == 0
}

func (a selectionArgument) selection() (programSelection, error) {
	if a.isEmpty() {
		return programSelection{}, nil
	}
	narrows := a.Tab != nil || a.Lens != nil || a.Search != nil || len(a.Filters) > 0 || len(a.Except) > 0
	if a.All == (len(a.Keys) > 0) || !a.All && narrows {
		return programSelection{}, invalidArguments("A selection is `{ keys }`, or `{ all: true }` with an optional `tab` or `lens`, `search`, `filters` and `except`.")
	}

	return programSelection{keys: keyTexts(a.Keys), except: keyTexts(a.Except), all: a.All, filters: a.Filters, search: a.Search, tab: a.Tab, lens: a.Lens}, nil
}

type queuedOutput struct {
	Resource *string `json:"resource"`
	Action   string  `json:"action"`
	Queued   bool    `json:"queued"`
	Run      string  `json:"run"`
	Label    string  `json:"label"`
	Records  int     `json:"records"`
}

type ranOutput struct {
	Resource *string                     `json:"resource"`
	Action   string                      `json:"action"`
	Outcomes []map[string]jsontext.Value `json:"outcomes"`
	Data     jsontext.Value              `json:"data"`
}

// reachedAction is an action of a resource that the caller may ask for, where it runs.
type reachedAction struct {
	action *bind.Action
	target runTarget
}

func (reached reachedAction) name() string { return reached.action.Schema.Name }

// The user confirms a program's run of an action that destroys what it runs on, and of one that the panel asks about.
func confirmsRun(action *bind.Action) bool {
	return action.Destructive || action.Schema.RequiresConfirmation
}

// actionsOf are the actions that the resource's access opens and that the caller's scopes and its policy let through.
// Each one's own Authorize runs with it.
func (b *toolbox) actionsOf(r *web.Request, res *resource) ([]reachedAction, error) {
	e := exposed{panel: b.panel, resource: res, at: bind.InterfaceAI}
	opened := e.exposure()
	var reached []reachedAction
	find := func(kind bind.OperationKind, refs []bind.ActionRef, targets ...runTarget) error {
		for _, ref := range refs {
			open, err := b.can(r, res, kind, ref.Name)
			if err != nil {
				return err
			}
			for _, target := range targets {
				if action, err := e.action(ref.Name, target); open && err == nil {
					reached = append(reached, reachedAction{action, target})
					break
				}
			}
		}
		return nil
	}
	if err := find(bind.OperationAction, opened.Actions, runsOnRecord, runsOnResource); err != nil {
		return nil, err
	}
	if err := find(bind.OperationBulkAction, opened.BulkActions, runsOnRecords); err != nil {
		return nil, err
	}

	return reached, nil
}

// panelActions are the panel's actions that the server opens and that the user may run, which the scope of every
// resource's actions covers.
func (b *toolbox) panelActions(r *web.Request) ([]panelRun, error) {
	if !b.caller.grant.Allows(ai.ScopeActions, "") {
		return nil, nil
	}
	var opened []panelRun
	for _, ref := range b.actions {
		run, ok := b.panel.panelRun(ref.Name)
		if !ok {
			continue
		}
		if err := run.shows(r); err == nil {
			opened = append(opened, run)
		} else if web.StatusOf(err) >= http.StatusInternalServerError {
			return nil, err
		}
	}

	return opened, nil
}

// runOf is what the arguments ask an action of a resource to run on. One key is a record action's record, and a bulk
// action's selection of one.
func (b *toolbox) runOf(slug string, asked runArguments) (programRun, error) {
	keys := keyTexts(asked.Keys)
	versions := sentVersions{sent: true, of: func(key string) (string, bool) { return keyIn(asked.Versions[key]) }}
	switch {
	case asked.Selection != nil && len(keys) > 0:
		return programRun{}, invalidArguments("Send the records in `keys` or in `selection`, not both.")
	case asked.Selection != nil:
		selection, err := asked.Selection.selection()
		return programRun{target: runsOnRecords, selection: selection, versions: versions}, err
	case len(keys) == 0:
		return programRun{target: runsOnResource}, nil
	case len(keys) == 1 && b.runsOnOne(slug, asked.Action):
		version, sent := keyIn(asked.Version)
		return programRun{target: runsOnRecord, key: keys[0], versions: sentVersions{sent: sent, of: func(string) (string, bool) { return version, sent }}}, nil
	}

	return programRun{target: runsOnRecords, selection: programSelection{keys: keys}, versions: versions}, nil
}

func (b *toolbox) runsOnOne(slug, name string) bool {
	named := func(refs []bind.ActionRef) bool {
		return slices.ContainsFunc(refs, func(ref bind.ActionRef) bool { return ref.Name == name })
	}

	return slices.ContainsFunc(b.panel.resources, func(res *resource) bool {
		opened := res.exposure(b.panel, bind.InterfaceAI)
		return res.labels.Slug == slug && (named(opened.Actions) || !named(opened.BulkActions))
	})
}

// nothingSelected refuses a run on no record, in words that the user reads.
func (b *toolbox) nothingSelected(r *web.Request) error {
	return newToolError("empty", "%s", b.panel.trans(r, "ai.errors.empty", nil))
}

// actionOf is the resource and the action of a call that runs on target.
func (b *toolbox) actionOf(r *web.Request, slug string, asked runArguments, target runTarget) (exposed, *bind.Action, error) {
	kind := bind.OperationAction
	if target == runsOnRecords {
		kind = bind.OperationBulkAction
	}
	e, err := b.target(r, slug, asked.Parent, kind, asked.Action)
	if err != nil {
		return exposed{}, nil, b.misdirected(r, slug, asked, target, err)
	}
	action, err := e.action(asked.Action, target)
	if err != nil {
		return exposed{}, nil, b.misdirected(r, slug, asked, target, unknownResource(slug))
	}

	return e, action, nil
}

// misdirected is what the call of an action that doesn't run on target gets in place of refusal: what the action runs
// on when describe-resources lists it for the caller, and the same answer for a closed one as for an unknown one.
func (b *toolbox) misdirected(r *web.Request, slug string, asked runArguments, target runTarget, refusal error) error {
	if own, ok := errors.AsType[*toolError](refusal); !ok || own.code != "not_found" {
		return refusal
	}
	resources := b.panel.reachable(r)
	index := slices.IndexFunc(resources, func(resource *resource) bool { return resource.labels.Slug == slug })
	if index < 0 {
		return refusal
	}
	reached, err := b.reach(r, resources[index])
	if err != nil {
		return err
	}
	if len(reached.actions) == 0 {
		return refusal
	}
	var runsOn *runTarget
	for _, reached := range reached.actions {
		if reached.action.Schema.Name == asked.Action && reached.target != target {
			runsOn = &reached.target
		}
	}
	switch {
	case runsOn == nil:
		return newToolError("not_found", "No action `%s` of `%s` is open to you.%s", asked.Action, slug, offered("actions", namesOf(reached.actions, reachedAction.name)))
	case *runsOn == runsOnResource:
		return invalidArguments(fmt.Sprintf("`%s` runs on no record: send it without `keys` or `selection`.", asked.Action))
	case asked.namesNothing():
		return b.nothingSelected(r)
	case *runsOn == runsOnRecord:
		return invalidArguments(fmt.Sprintf("`%s` runs on one record at a time: send its key in `keys`.", asked.Action))
	}

	return invalidArguments(fmt.Sprintf("`%s` runs on a selection of records: send their keys in `keys`, or a `selection`.", asked.Action))
}

// runRefused names what a refused run lacks by the arguments of the tool, which hold the action's input in a member of
// its own.
func runRefused(target runTarget, err error) error {
	if missing, ok := errors.AsType[*missingVersions](err); ok {
		if target == runsOnRecord {
			return invalidArguments("This action requires the record's `version`, as get-record gave it.")
		}
		return invalidArguments(fmt.Sprintf("This action requires the `versions` of its records, as list-records and get-record give them, and has none for %s.", strings.Join(missing.keys, ", ")))
	}
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	named := slices.Clone(invalid.Fields)
	for i := range named {
		named[i].Field = strings.TrimPrefix(named[i].Field, "input.")
	}

	return refusesWhole("input", &web.InputError{Fields: named})
}

func (b *toolbox) runAction(r *web.Request, asked runArguments, approved approval) (toolReply, error) {
	switch {
	case asked.Relationship != nil:
		return b.runRelationship(r, asked, approved)
	case asked.Record != nil:
		return toolReply{}, invalidArguments("`record` names the record whose `relationship` changes: send both, or neither.")
	case asked.Resource == nil:
		return b.runPanelAction(r, asked, approved)
	}
	slug := *asked.Resource
	run, err := b.runOf(slug, asked)
	if err != nil {
		return toolReply{}, err
	}
	e, action, err := b.actionOf(r, slug, asked, run.target)
	if err != nil {
		return toolReply{}, err
	}
	r = e.within(r)
	confirmed := !confirmsRun(action) && !b.asksEveryWrite
	if !confirmed {
		if confirmed, err = approved(r); err != nil {
			return toolReply{}, err
		}
	}
	var title string
	if run.target == runsOnRecord {
		if title, err = b.readTitle(r, e, run.key); err != nil {
			return toolReply{}, err
		}
	}
	input, sent, err := e.toolInput(run.target, action, asked.Input)
	if err != nil {
		return toolReply{}, err
	}
	run.asks, run.offersUndo = !confirmed, confirmed && b.asksEveryWrite
	ready, err := e.ready(r, action, run, input)
	if err != nil {
		return toolReply{}, runRefused(run.target, err)
	}
	if run.target == runsOnRecords && len(ready.keys) == 0 {
		return toolReply{}, b.nothingSelected(r)
	}
	if !confirmed {
		keys := ready.keys
		if b.asksEveryWrite && run.target != runsOnResource {
			if keys, err = e.runnable(r, action, keys); err != nil {
				return toolReply{}, err
			}
		}
		message, err := b.runQuestion(r, e, action, run.target, keys, "")
		if err != nil {
			return toolReply{}, err
		}
		page, err := e.runPage(r, action, run, keys)
		if err != nil {
			return toolReply{}, err
		}
		input, err := proposedInput(r, action, sent)
		if err != nil {
			return toolReply{}, err
		}
		// A delete that the trash keeps offers to restore what it deleted, to a user who may.
		trashes := false
		if action.Builtin == bind.BuiltinDelete {
			if trashes, err = e.restores(r, keys); err != nil {
				return toolReply{}, err
			}
		}
		return toolReply{proposal: &proposal{
			message: message, page: page, label: b.panel.actionLabel(r, action), keys: keys,
			destructive: action.Destructive, undoable: action.Undoable || trashes, input: input,
		}}, nil
	}
	ran, err := ready.run()
	if err != nil {
		return toolReply{}, runRefused(run.target, err)
	}
	if run.target == runsOnRecord {
		for i := range ran.outcomes {
			ran.outcomes[i].Title = &title
		}
	}

	return ranReply(r, &e, &slug, asked.Action, ran)
}

// toolInput is the modal's input of a run, as JSON and by field: what the call sent, or what the action's own tool turns
// the call's input into.
func (e exposed) toolInput(target runTarget, action *bind.Action, asked map[string]jsontext.Value) (jsontext.Value, map[string]jsontext.Value, error) {
	input, err := json.Marshal(asked)
	if err != nil {
		return nil, nil, err
	}
	tool, ok := e.exposure().ActionTool(action.Schema.Name)
	if target == runsOnRecords || !ok || tool.Input == nil {
		return input, asked, nil
	}
	modal, err := tool.Input.Decode(input)
	if err != nil {
		return nil, nil, invalidArguments(fmt.Sprintf("`input` doesn't follow the action's JSON Schema in describe-resources: %v", err))
	}
	var sent map[string]jsontext.Value
	if err := json.Unmarshal(modal, &sent); err != nil {
		return nil, nil, err
	}
	maps.DeleteFunc(sent, func(_ string, value jsontext.Value) bool { return value.Kind() == 'n' })

	return modal, sent, nil
}

// runnable are the keys of the records that the user may run the action on, which its proposal names. A run that the
// policies refuse on every record is refused with the first one's reason, since nobody is asked to approve it.
func (e exposed) runnable(r *web.Request, action *bind.Action, keys []string) ([]string, error) {
	pg := e.pages()
	selected, err := e.resource.selection(r, keys)
	if err != nil {
		return nil, err
	}
	var runnable []string
	var refusal error
	for _, key := range keys {
		record := selected[key]
		if record == nil || action.Visible != nil && !action.Visible(r, record) || action.Disabled != nil && action.Disabled(r, record) {
			continue
		}
		err := pg.authorizeAction(r, action, record)
		allowed, failed := isAllowed(err)
		switch {
		case failed != nil:
			return nil, failed
		case allowed:
			runnable = append(runnable, key)
		case refusal == nil:
			refusal = err
		}
	}
	switch {
	case len(runnable) > 0:
		return runnable, nil
	case refusal != nil:
		return nil, refusal
	}

	return nil, newToolError("not_found", "None of the records that the call names can run `%s`.", action.Schema.Name)
}

func (b *toolbox) runPanelAction(r *web.Request, asked runArguments, approved approval) (toolReply, error) {
	opens := slices.ContainsFunc(b.actions, func(ref bind.ActionRef) bool { return ref.Name == asked.Action })
	opened, ok := b.panel.panelRun(asked.Action)
	if !opens || !ok {
		return toolReply{}, b.unknownPanelAction(r, asked.Action)
	}
	_, sendsVersion := keyIn(asked.Version)
	if asked.Parent != nil || len(asked.Keys) > 0 || asked.Selection != nil || sendsVersion || len(asked.Versions) > 0 {
		return toolReply{}, invalidArguments(fmt.Sprintf("`%s` is an action of the admin panel, which runs on no record: send it without `parent`, `keys`, `selection` or versions.", asked.Action))
	}
	if !b.caller.grant.Allows(ai.ScopeActions, "") {
		return toolReply{}, &missingScope{ai.ResourceScope{Scope: ai.ScopeActions}}
	}
	if err := opened.subscribed(r); err != nil {
		return toolReply{}, err
	}
	confirmed := !confirmsRun(opened.action) && !b.asksEveryWrite
	if !confirmed {
		var err error
		if confirmed, err = approved(r); err != nil {
			return toolReply{}, err
		}
	}
	input, err := json.Marshal(asked.Input)
	if err != nil {
		return toolReply{}, err
	}
	ready, err := opened.ready(r, input, !confirmed)
	if err != nil {
		return toolReply{}, runRefused(runsOnResource, err)
	}
	if !confirmed {
		page, err := opened.actionPage(r)
		if err != nil {
			return toolReply{}, err
		}
		input, err := proposedInput(r, opened.action, asked.Input)
		if err != nil {
			return toolReply{}, err
		}
		label := b.panel.actionLabel(r, opened.action)
		message := b.panel.trans(r, "ai.proposals.run", map[string]string{"action": label})
		return toolReply{proposal: &proposal{message: message, page: page, label: label, destructive: opened.action.Destructive, input: input}}, nil
	}
	ran, err := ready.run()
	if err != nil {
		return toolReply{}, runRefused(runsOnResource, err)
	}

	return ranReply(r, nil, nil, asked.Action, ran)
}

// unknownPanelAction tells a call that leaves the resource out which one has the action.
func (b *toolbox) unknownPanelAction(r *web.Request, name string) error {
	var slugs []string
	for _, res := range b.panel.reachable(r) {
		actions, err := b.actionsOf(r, res)
		if err != nil {
			return err
		}
		if slices.Contains(namesOf(actions, reachedAction.name), name) && !slices.Contains(slugs, res.labels.Slug) {
			slugs = append(slugs, res.labels.Slug)
		}
	}
	if len(slugs) > 0 {
		return invalidArguments(fmt.Sprintf("`%s` is an action of `%s`: name the resource in `resource`.", name, strings.Join(slugs, "`, `")))
	}
	opened, err := b.panelActions(r)
	if err != nil {
		return err
	}

	return newToolError("not_found", "No action `%s` of the admin panel is open to you.%s", name, offered("actions", namesOf(opened, func(run panelRun) string { return run.action.Schema.Name })))
}

// proposedInput is what a run's card shows of its input: each field of the modal that the call fills, in the modal's
// order and words, with the model's value.
func proposedInput(r *web.Request, action *bind.Action, sent map[string]jsontext.Value) ([]schema.ProposalInput, error) {
	if len(sent) == 0 {
		return nil, nil
	}
	shown, err := shownAction(r, action)
	if err != nil {
		return nil, err
	}
	access, err := bind.ResolveAccess(r, action.Inputs)
	if err != nil {
		return nil, err
	}

	return sentInput(shown.Schema, access, sent), nil
}

// sentInput is each field of components that sent fills and that the user sees, in the components' order and words.
func sentInput(components []schema.Component, access bind.Access, sent map[string]jsontext.Value) []schema.ProposalInput {
	form := activityProjection{}
	form.collect(components)
	var input []schema.ProposalInput
	for _, field := range form.fields {
		name := bind.FieldOf(field)
		value, ok := sent[name]
		if !ok || access.IsHidden(name) {
			continue
		}
		label := name
		_ = json.Unmarshal(field.Props["label"], &label)
		input = append(input, schema.ProposalInput{Field: name, Label: label, Value: value, Component: &field})
	}

	return input
}

// readTitle is the title of a record that the caller may read, which an action's run on it asks for.
func (b *toolbox) readTitle(r *web.Request, e exposed, key string) (string, error) {
	record, err := e.resource.find(r, key)
	if err != nil {
		return "", err
	}
	if err := e.authorizeView(r, record); err != nil {
		return "", err
	}

	return e.title(r, record)
}

// The records that a question names, up to so many.
const namedRecords = 3

func (b *toolbox) runQuestion(r *web.Request, e exposed, action *bind.Action, target runTarget, keys []string, place string) (string, error) {
	p, label := b.panel, b.panel.actionLabel(r, action)
	if target == runsOnResource || len(keys) == 0 {
		return p.trans(r, "ai.proposals.run", map[string]string{"action": label}), nil
	}
	var named []string
	for _, key := range keys[:min(len(keys), namedRecords)] {
		title, err := b.readTitle(r, e, key)
		// The question names a record that the user may not view by its key.
		if allowed, failed := isAllowed(err); failed != nil {
			return "", failed
		} else if !allowed {
			title = key
		}
		named = append(named, "“"+title+"”")
	}
	records := strings.Join(named, ", ")
	if len(keys) == 1 {
		return p.trans(r, "ai.proposals.record", map[string]string{"action": label, "record": records + place}), nil
	}
	if more := len(keys) - len(named); more > 0 {
		records = p.trans(r, "bulk_actions.records_and_more", map[string]string{"records": records, "more": fmt.Sprint(more)})
	}

	return localize.Replace(p.transChoice(r, "ai.proposals.records", len(keys)), map[string]string{
		"action": label, "label": e.resource.Labels().In(r).PluralModelLabel, "records": records + place,
	}), nil
}

// ranReply answers a run with each record's outcome and page, of is the resource of the records that it ran on, nil for
// a run of the panel.
func ranReply(r *web.Request, of *exposed, slug *string, name string, ran ranAction) (toolReply, error) {
	if ran.batch != "" {
		reply, err := answered(fmt.Sprintf("the queued run of `%s`", name), queuedOutput{Resource: slug, Action: name, Queued: true, Run: ran.batch, Label: ran.label, Records: ran.records})
		reply.queued = &ran
		return reply, err
	}
	answer := ranOutput{Resource: slug, Action: name}
	outcomes, err := json.Marshal(ran.outcomes)
	if err == nil {
		outcomes, err = truncated(outcomes)
	}
	if err == nil {
		err = json.Unmarshal(outcomes, &answer.Outcomes)
	}
	if err == nil {
		answer.Data, err = truncated(ran.data)
	}
	if err == nil && of != nil {
		keys := ran.routeKeys
		if keys == nil {
			keys = namesOf(ran.outcomes, func(outcome schema.RecordOutcome) string { return outcome.Key })
		}
		err = of.withPages(r, keys, answer.Outcomes)
	}
	if err != nil {
		return toolReply{}, err
	}

	reply, err := answered(fmt.Sprintf("what the action `%s` did", name), answer)
	reply.notification = ran.toast

	return reply, err
}
