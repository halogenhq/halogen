package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/mcpwire"
)

type runArguments struct {
	Resource  *string                   `json:"resource,omitzero" jsonschema:"The resource slug from describe-resources."`
	Parent    *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Action    string                    `json:"action" jsonschema:"The action name from describe-resources."`
	Keys      []recordKey               `json:"keys,omitzero" jsonschema:"Record keys for a record or bulk action."`
	Selection *selectionArgument        `json:"selection,omitzero" jsonschema:"Choose keys or set all to select matching records, excluding the keys in except."`
	Input     map[string]jsontext.Value `json:"input,omitzero" jsonschema:"Action input following the schema in describe-resources."`
	Version   jsontext.Value            `json:"version,omitzero" jsonschema:"The version from get-record."`
	Versions  map[string]jsontext.Value `json:"versions,omitzero" jsonschema:"Record versions by key."`
}

type selectionArgument struct {
	Keys    []recordKey               `json:"keys,omitzero"`
	All     bool                      `json:"all,omitzero"`
	Read    *string                   `json:"read,omitzero" jsonschema:"A read named by describe-resources: one of the list's tabs or lenses."`
	Search  *string                   `json:"search,omitzero" jsonschema:"Words that each record matches."`
	Filters map[string]jsontext.Value `json:"filters,omitzero" jsonschema:"Values by filter name, following the schemas in describe-resources."`
	Except  []recordKey               `json:"except,omitzero"`
}

func (a selectionArgument) selection() (programSelection, error) {
	narrows := a.Read != nil || a.Search != nil || len(a.Filters) > 0 || len(a.Except) > 0
	if a.All == (len(a.Keys) > 0) || !a.All && narrows {
		return programSelection{}, invalidArguments("A selection is `{ keys }`, or `{ all: true }` with an optional `search`, `filters` and `except`.")
	}

	return programSelection{keys: keyTexts(a.Keys), except: keyTexts(a.Except), all: a.All, filters: a.Filters, search: a.Search, read: a.Read}, nil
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

// The user confirms a program's run of an action that destroys what it runs on, and of one that the panel asks about.
func confirmsRun(action *bind.Action) bool {
	return action.Destructive || action.Schema.RequiresConfirmation
}

// actionsOf are the actions that the resource's access opens and that the caller's scopes and its policy let through.
// Each one's own Authorize runs with it.
func (s *mcpServer) actionsOf(r *web.Request, res *resource) ([]reachedAction, error) {
	e := exposed{panel: s.panel, resource: res, at: bind.InterfaceMCP}
	opened := e.exposure()
	var reached []reachedAction
	find := func(kind bind.OperationKind, refs []bind.ActionRef, targets ...runTarget) error {
		for _, ref := range refs {
			open, err := s.can(r, res, kind, ref.Name)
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
func (s *mcpServer) panelActions(r *web.Request) ([]panelRun, error) {
	if !s.caller.grant.Allows(ai.ScopeActions, "") {
		return nil, nil
	}
	var opened []panelRun
	for _, ref := range s.panel.ai.mcp.Actions {
		run, ok := s.panel.panelRun(ref.Name)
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
func (s *mcpServer) runOf(slug string, asked runArguments) (programRun, error) {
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
	case len(keys) == 1 && s.runsOnOne(slug, asked.Action):
		version, sent := keyIn(asked.Version)
		return programRun{target: runsOnRecord, key: keys[0], versions: sentVersions{sent: sent, of: func(string) (string, bool) { return version, sent }}}, nil
	}

	return programRun{target: runsOnRecords, selection: programSelection{keys: keys}, versions: versions}, nil
}

func (s *mcpServer) runsOnOne(slug, name string) bool {
	named := func(refs []bind.ActionRef) bool {
		return slices.ContainsFunc(refs, func(ref bind.ActionRef) bool { return ref.Name == name })
	}

	return slices.ContainsFunc(s.panel.resources, func(res *resource) bool {
		opened := res.exposures[bind.InterfaceMCP]
		return res.labels.Slug == slug && (named(opened.Actions) || !named(opened.BulkActions))
	})
}

func unknownAction(slug, name string, target runTarget) error {
	where := map[runTarget]string{runsOnRecord: "on a record", runsOnResource: "on no record", runsOnRecords: "on a selection of records"}[target]

	return newToolError("not_found", "No action `%s` of `%s` that runs %s is open to you: describe-resources lists those that are.", name, slug, where)
}

// runRefused names what a refused run lacks by the arguments of the tool, which hold the action's input in a member of
// its own.
func runRefused(target runTarget, err error) error {
	if missing, ok := errors.AsType[*missingVersions](err); ok {
		if target == runsOnRecord {
			return invalidArguments("This action requires the record's `version`, as get-record gave it.")
		}
		return invalidArguments(fmt.Sprintf("This action requires the `versions` of its records, as get-record gave them, and has none for %s.", strings.Join(missing.keys, ", ")))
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

func (s *mcpServer) runAction(r *web.Request, asked runArguments, call mcpwire.Call) (mcpwire.Result, error) {
	if asked.Resource == nil {
		return s.runPanelAction(r, asked, call)
	}
	slug := *asked.Resource
	run, err := s.runOf(slug, asked)
	if err != nil {
		return mcpwire.Result{}, err
	}
	kind := bind.OperationAction
	if run.target == runsOnRecords {
		kind = bind.OperationBulkAction
	}
	e, err := s.target(r, slug, asked.Parent, kind, asked.Action)
	if err != nil {
		return mcpwire.Result{}, err
	}
	r = e.within(r)
	action, err := e.action(asked.Action, run.target)
	if err != nil {
		return mcpwire.Result{}, unknownAction(slug, asked.Action, run.target)
	}
	confirmed := !confirmsRun(action)
	if !confirmed {
		if confirmed, err = s.confirmed(r, call); err != nil {
			return mcpwire.Result{}, err
		}
	}
	var title string
	if run.target == runsOnRecord {
		if title, err = s.readTitle(r, e, run.key); err != nil {
			return mcpwire.Result{}, err
		}
	}
	input, err := json.Marshal(asked.Input)
	if err != nil {
		return mcpwire.Result{}, err
	}
	run.asks = !confirmed
	ready, err := e.ready(r, action, run, input)
	if err != nil {
		return mcpwire.Result{}, runRefused(run.target, err)
	}
	if !confirmed {
		message, err := s.runQuestion(r, e, action, run.target, ready.keys)
		if err != nil {
			return mcpwire.Result{}, err
		}
		page := ""
		if run.target == runsOnRecord && e.opensModal(action.Schema.Name) {
			if page, err = e.actionURL(r, action.Schema.Name, run.key); err != nil {
				return mcpwire.Result{}, err
			}
		}
		return s.ask(r, call, message, page)
	}
	ran, err := ready.run()
	if err != nil {
		return mcpwire.Result{}, runRefused(run.target, err)
	}
	if run.target == runsOnRecord {
		for i := range ran.outcomes {
			ran.outcomes[i].Title = &title
		}
	}

	return s.ranAnswer(r, call, &slug, asked.Action, ran)
}

func (s *mcpServer) runPanelAction(r *web.Request, asked runArguments, call mcpwire.Call) (mcpwire.Result, error) {
	_, sendsVersion := keyIn(asked.Version)
	if asked.Parent != nil || len(asked.Keys) > 0 || asked.Selection != nil || sendsVersion || len(asked.Versions) > 0 {
		return mcpwire.Result{}, invalidArguments("An action of the admin panel runs on no record: send it without `parent`, `keys`, `selection` or versions.")
	}
	opens := slices.ContainsFunc(s.panel.ai.mcp.Actions, func(ref bind.ActionRef) bool { return ref.Name == asked.Action })
	opened, ok := s.panel.panelRun(asked.Action)
	if !opens || !ok {
		return mcpwire.Result{}, newToolError("not_found", "No action `%s` of the admin panel is open to you: describe-resources lists those that are.", asked.Action)
	}
	if !s.caller.grant.Allows(ai.ScopeActions, "") {
		return mcpwire.Result{}, &missingScope{ai.ResourceScope{Scope: ai.ScopeActions}}
	}
	confirmed := !confirmsRun(opened.action)
	if !confirmed {
		var err error
		if confirmed, err = s.confirmed(r, call); err != nil {
			return mcpwire.Result{}, err
		}
	}
	input, err := json.Marshal(asked.Input)
	if err != nil {
		return mcpwire.Result{}, err
	}
	ready, err := opened.ready(r, input, !confirmed)
	if err != nil {
		return mcpwire.Result{}, runRefused(runsOnResource, err)
	}
	if !confirmed {
		return s.ask(r, call, s.panel.trans(r, "mcp.confirmation.run", map[string]string{"action": s.panel.actionLabel(r, opened.action)}), "")
	}
	ran, err := ready.run()
	if err != nil {
		return mcpwire.Result{}, runRefused(runsOnResource, err)
	}

	return s.ranAnswer(r, call, nil, asked.Action, ran)
}

// readTitle is the title of a record that the caller may read, which an action's run on it asks for.
func (s *mcpServer) readTitle(r *web.Request, e exposed, key string) (string, error) {
	record, err := e.resource.find(r, key)
	if err != nil {
		return "", err
	}
	if err := e.authorizeView(r, record); err != nil {
		return "", err
	}

	return e.title(record)
}

// The records that a question names, up to so many.
const namedRecords = 3

func (s *mcpServer) runQuestion(r *web.Request, e exposed, action *bind.Action, target runTarget, keys []string) (string, error) {
	p, label := s.panel, s.panel.actionLabel(r, action)
	if target == runsOnResource || len(keys) == 0 {
		return p.trans(r, "mcp.confirmation.run", map[string]string{"action": label}), nil
	}
	var named []string
	for _, key := range keys[:min(len(keys), namedRecords)] {
		title, err := s.readTitle(r, e, key)
		if err != nil {
			return "", err
		}
		named = append(named, "“"+title+"”")
	}
	records := strings.Join(named, ", ")
	if len(keys) == 1 {
		return p.trans(r, "mcp.confirmation.record", map[string]string{"action": label, "record": records}), nil
	}
	if more := len(keys) - len(named); more > 0 {
		records = p.trans(r, "bulk_actions.records_and_more", map[string]string{"records": records, "more": fmt.Sprint(more)})
	}

	return localize.Replace(p.transChoice(r, "mcp.confirmation.records", len(keys)), map[string]string{
		"action": label, "label": e.resource.Labels().In(r).PluralModelLabel, "records": records,
	}), nil
}

// opensModal is whether the action asks or shows something in a modal over the list, which a link opens.
func (e exposed) opensModal(name string) bool {
	action, ok := e.rowAction(func(action *bind.Action) bool { return action.Schema.Name == name })
	if !ok {
		return false
	}
	modal := action.Schema

	return modal.RequiresConfirmation || len(modal.Schema) > 0 || modal.ModalContent != nil || len(modal.ExtraFooterActions) > 0
}

func (s *mcpServer) ranAnswer(r *web.Request, call mcpwire.Call, slug *string, name string, ran ranAction) (mcpwire.Result, error) {
	if ran.batch != "" {
		if call.TakesTasks {
			task, err := s.startedTask(r, ran)
			return mcpwire.Result{Task: task}, err
		}
		return answered(fmt.Sprintf("the queued run of `%s`", name), queuedOutput{Resource: slug, Action: name, Queued: true, Run: ran.batch, Label: ran.label, Records: ran.records})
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
	if err != nil {
		return mcpwire.Result{}, err
	}

	return answered(fmt.Sprintf("what the action `%s` did", name), answer)
}
