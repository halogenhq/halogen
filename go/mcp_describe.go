package halogen

import (
	"encoding/json/jsontext"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/mcpwire"
	"halogenhq.dev/halogen/schema"
)

type describeArguments struct {
	Resource *string `json:"resource,omitzero" jsonschema:"The resource slug from describe-resources."`
}

type describeOutput struct {
	Resources    []resourceDescription    `json:"resources"`
	PanelActions []panelActionDescription `json:"panelActions"`
}

type resourceDescription struct {
	Resource       string             `json:"resource"`
	Label          string             `json:"label"`
	RecordLabel    string             `json:"recordLabel"`
	Description    *string            `json:"description"`
	Key            string             `json:"key"`
	TitleAttribute *string            `json:"titleAttribute"`
	Parent         *parentDescription `json:"parent"`
	Fields         []describedField   `json:"fields"`
	Reads          []describedRead    `json:"reads"`
	listDescription
	Create  any                 `json:"create"`
	Update  any                 `json:"update"`
	Actions []actionDescription `json:"actions"`
	Tools   []string            `json:"tools"`
}

// describedRead is one of the list's tabs, or a lens, whose list offers a query of its own.
type describedRead struct {
	namedLabel
	*listDescription
}

// listDescription is what a list offers a client's query.
type listDescription struct {
	Filters map[string]any    `json:"filters"`
	Sorts   []string          `json:"sorts"`
	Groups  []namedLabel      `json:"groups"`
	Search  searchDescription `json:"search"`
}

type parentDescription struct {
	Resource string `json:"resource"`
	Required bool   `json:"required"`
}

type describedField struct {
	Name            string         `json:"name"`
	Label           string         `json:"label"`
	Schema          map[string]any `json:"schema"`
	RelatedResource *string        `json:"relatedResource"`
	// RelatedResources are the resource of each type of a polymorphic relationship's records, by its morph name.
	RelatedResources map[string]string `json:"relatedResources,omitzero"`
}

type namedLabel struct {
	Name  string `json:"name"`
	Label string `json:"label"`
}

type searchDescription struct {
	Searchable bool     `json:"searchable"`
	Columns    []string `json:"columns"`
}

type actionDescription struct {
	Name            string         `json:"name"`
	Label           string         `json:"label"`
	RunsOn          string         `json:"runsOn"`
	Destructive     bool           `json:"destructive"`
	Confirms        bool           `json:"confirms"`
	Queued          bool           `json:"queued"`
	RequiresVersion bool           `json:"requiresVersion"`
	Input           map[string]any `json:"input"`
}

type panelActionDescription struct {
	Name        string         `json:"name"`
	Label       string         `json:"label"`
	Destructive bool           `json:"destructive"`
	Confirms    bool           `json:"confirms"`
	Input       map[string]any `json:"input"`
}

// describeResources describes a nested resource without its parent's record, whose key the calls for its records name.
func (s *mcpServer) describeResources(r *web.Request, asked describeArguments, _ mcpwire.Call) (mcpwire.Result, error) {
	answer := describeOutput{}
	for _, res := range s.reachable(r) {
		slug := res.labels.Slug
		if asked.Resource != nil && *asked.Resource != slug {
			continue
		}
		decided, err := can(r, s.caller, res, through(bind.InterfaceMCP, bind.OperationDescribe, ""), nil)
		if err == nil && asked.Resource != nil {
			err = decidedOn(decided, slug)
		}
		if err != nil {
			return mcpwire.Result{}, err
		}
		if decided.kind != allowed {
			continue
		}
		described, err := s.describe(r, exposed{panel: s.panel, resource: res, at: bind.InterfaceMCP})
		if err != nil {
			return mcpwire.Result{}, err
		}
		answer.Resources = append(answer.Resources, described)
	}
	if asked.Resource != nil && len(answer.Resources) == 0 {
		return mcpwire.Result{}, unknownResource(*asked.Resource)
	}
	opened, err := s.panelActions(r)
	if err != nil {
		return mcpwire.Result{}, err
	}
	for _, run := range opened {
		label, input, err := describedRun(r, run.action)
		if err != nil {
			return mcpwire.Result{}, err
		}
		answer.PanelActions = append(answer.PanelActions, panelActionDescription{
			Name: run.action.Schema.Name, Label: label, Destructive: run.action.Destructive, Confirms: confirmsRun(run.action), Input: input,
		})
	}

	return answered("the description of the resources that you reach", answer)
}

func describedRun(r *web.Request, action *bind.Action) (string, map[string]any, error) {
	shown, err := shownAction(r, action)
	if err != nil {
		return "", nil, err
	}
	input, err := inputSchema(r, action, shown)

	return shown.Label, input, err
}

func (s *mcpServer) describe(r *web.Request, e exposed) (resourceDescription, error) {
	reach, err := s.reach(r, e.resource)
	if err != nil {
		return resourceDescription{}, err
	}
	r = e.within(r)
	list, err := e.describedList(r)
	if err != nil {
		return resourceDescription{}, err
	}
	shown, err := e.resource.declaredFor(r)
	if err != nil {
		return resourceDescription{}, err
	}
	labels, kept := e.resource.labels.In(r), e.exposure().KeptOut
	described := resourceDescription{
		Resource: labels.Slug, Label: labels.NavigationLabel, RecordLabel: labels.ModelLabel, Key: e.resource.routeKey,
		listDescription: list, Tools: reach.tools,
	}
	if text := e.exposure().Description; text != "" {
		described.Description = &text
	}
	if column := e.resource.titleColumn; column != "" && !kept.Holds(column) {
		described.TitleAttribute = &column
	}
	if parent := e.resource.parent(); parent != nil {
		described.Parent = &parentDescription{Resource: parent.labels.Slug, Required: true}
	}
	for _, tab := range shown.Table.Tabs {
		described.Reads = append(described.Reads, describedRead{namedLabel: namedLabel{tab.Name, tab.Label}})
	}
	for _, listed := range e.resource.lensLists {
		offered, err := exposed{panel: e.panel, resource: listed, at: e.at}.describedList(r)
		if err != nil {
			return resourceDescription{}, err
		}
		label := message(r, listed.lens.label, listed.lens.labelKey)
		described.Reads = append(described.Reads, describedRead{namedLabel{listed.lens.name, label}, &offered})
	}
	access, err := e.resource.fieldAccess(r)
	if err != nil {
		return resourceDescription{}, err
	}
	props := fieldProps(shown.Form.Components)
	if described.Fields, err = s.describedFields(r, e, access, props); err != nil {
		return resourceDescription{}, err
	}
	if slices.Contains(reach.tools, createRecord) {
		write, requires := writeSchemaOf(e.resource.inputs, props, access, kept, schema.OperationCreate)
		described.Create = write.document()
		if len(requires) > 0 {
			described.Create = map[string]any{"unavailable": uncreatable(requires)}
			described.Tools = slices.DeleteFunc(described.Tools, func(tool string) bool { return tool == createRecord })
		}
	}
	if slices.Contains(reach.tools, updateRecord) {
		write, _ := writeSchemaOf(e.resource.inputs, props, access, kept, schema.OperationEdit)
		described.Update = write.document()
	}
	for _, reached := range reach.actions {
		label, input, err := describedRun(r, reached.action)
		if err != nil {
			return resourceDescription{}, err
		}
		described.Actions = append(described.Actions, actionDescription{
			Name: reached.action.Schema.Name, Label: label, RunsOn: reached.target.String(),
			Destructive: reached.action.Destructive, Confirms: confirmsRun(reached.action),
			Queued: isQueued(reached.action), RequiresVersion: e.requiresVersions(reached.action), Input: input,
		})
	}

	return described, nil
}

func (e exposed) describedList(r *web.Request) (listDescription, error) {
	seen, err := e.resource.tableFor(r)
	if err != nil {
		return listDescription{}, err
	}
	shown, err := e.resource.declaredFor(r)
	if err != nil {
		return listDescription{}, err
	}
	described := listDescription{Sorts: seen.list.Sortable, Search: searchOf(seen.list)}
	for _, group := range shown.Table.Groups {
		described.Groups = append(described.Groups, namedLabel{group.Name, group.Label})
	}
	described.Filters, err = e.filterSchemas(r, seen.list, shown.Table.Filters)

	return described, err
}

func searchOf(list *bind.Table) searchDescription {
	columns := slices.Clone(list.Searchable)
	for _, related := range list.SearchRelated {
		columns = append(columns, related.Name())
	}

	return searchDescription{Searchable: len(columns) > 0 || list.SearchQuery != nil, Columns: columns}
}

// describedFields are the form's fields that the user sees. A field names the resource that it relates only to a caller
// who may ask for it.
func (s *mcpServer) describedFields(r *web.Request, e exposed, access bind.Access, props map[string]map[string]jsontext.Value) ([]describedField, error) {
	relations, err := s.relations(r, e)
	if err != nil {
		return nil, err
	}
	var fields []describedField
	for _, input := range e.resource.inputs {
		column := input.Field.Column
		if access.IsHidden(column) || input.CurrentPassword || e.exposure().KeptOut.Holds(column) {
			continue
		}
		described := fieldSchema(input, props[column])
		label, _ := described["title"].(string)
		field := describedField{Name: column, Label: label, Schema: described}
		related := relations[column].resource
		if related == nil && input.Related != nil {
			related, _ = s.panel.linkedResourceOf(input.Related)
		}
		open, err := s.describes(r, related)
		if err != nil {
			return nil, err
		}
		if open {
			field.RelatedResource = &related.labels.Slug
		}
		if input.Morph != nil {
			field.RelatedResources = map[string]string{}
			for _, of := range input.Morph.Types {
				related, _ := s.panel.linkedResourceOf(of.Related)
				if open, err = s.describes(r, related); err != nil {
					return nil, err
				}
				if open {
					field.RelatedResources[of.Name] = related.labels.Slug
				}
			}
		}
		fields = append(fields, field)
	}

	return fields, nil
}

func (s *mcpServer) describes(r *web.Request, related *resource) (bool, error) {
	if related == nil || !slices.Contains(s.reachable(r), related) {
		return false, nil
	}

	return s.can(r, related, bind.OperationDescribe, "")
}
