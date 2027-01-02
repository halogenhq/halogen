package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type describeArguments struct {
	Resource *string `json:"resource,omitzero"`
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
	Tabs           []namedLabel       `json:"tabs"`
	Lenses         []describedLens    `json:"lenses"`
	listDescription
	Create        any                       `json:"create"`
	Update        any                       `json:"update"`
	Actions       []actionDescription       `json:"actions"`
	Relationships []relationshipDescription `json:"relationships"`
	Tools         []string                  `json:"tools"`
}

// describedLens is a lens, whose list offers a query of its own.
type describedLens struct {
	namedLabel
	listDescription
}

// listDescription is what a list offers a client's query.
type listDescription struct {
	Columns []namedLabel      `json:"columns"`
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
	Name  string `json:"name"`
	Label string `json:"label"`
	// Description is what the action's own tool says that it does, null without one.
	Description     *string        `json:"description"`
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
func (b *toolbox) describeResources(r *web.Request, asked describeArguments) (toolReply, error) {
	answer := describeOutput{}
	for _, res := range b.panel.reachable(r) {
		slug := res.labels.Slug
		if asked.Resource != nil && *asked.Resource != slug {
			continue
		}
		decided, err := can(r, b.caller, res, through(bind.InterfaceAI, bind.OperationDescribe, ""), nil)
		if err == nil && asked.Resource != nil {
			err = decidedOn(decided, slug)
		}
		if err != nil {
			return toolReply{}, err
		}
		if decided.kind != allowed {
			continue
		}
		described, err := b.describe(r, exposed{panel: b.panel, resource: res, at: bind.InterfaceAI})
		if err != nil {
			return toolReply{}, err
		}
		answer.Resources = append(answer.Resources, described)
	}
	if asked.Resource != nil && len(answer.Resources) == 0 {
		return toolReply{}, unknownResource(*asked.Resource)
	}
	opened, err := b.panelActions(r)
	if err != nil {
		return toolReply{}, err
	}
	for _, run := range opened {
		label, input, err := describedRun(r, run.action)
		if err != nil {
			return toolReply{}, err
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

func (b *toolbox) describe(r *web.Request, e exposed) (resourceDescription, error) {
	reach, err := b.reach(r, e.resource)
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
	if err := b.tellRelated(r, e, list); err != nil {
		return resourceDescription{}, err
	}
	labels, kept := e.resource.labels.In(r), e.exposure().KeptOut
	described := resourceDescription{
		Resource: labels.Slug, Label: labels.NavigationLabel, RecordLabel: labels.ModelLabel, Key: e.resource.resolved.routeKey,
		listDescription: list, Tools: reach.tools,
	}
	if text := e.exposure().Description; text != "" {
		described.Description = &text
	}
	if column := e.resource.resolved.titleColumn; column != "" && !kept.Holds(column) {
		described.TitleAttribute = &column
	}
	if parent := e.resource.parent(); parent != nil {
		described.Parent = &parentDescription{Resource: parent.labels.Slug, Required: true}
	}
	for _, tab := range shown.Table.Tabs {
		described.Tabs = append(described.Tabs, namedLabel{tab.Name, tab.Label})
	}
	lenses, err := e.resource.lensesFor(r)
	if err != nil {
		return resourceDescription{}, err
	}
	for _, listed := range lenses {
		of := exposed{panel: e.panel, resource: listed, at: e.at}
		offered, err := of.describedList(r)
		if err == nil {
			err = b.tellRelated(r, of, offered)
		}
		if err != nil {
			return resourceDescription{}, err
		}
		label := message(r, listed.lens.label, listed.lens.labelKey)
		described.Lenses = append(described.Lenses, describedLens{namedLabel{listed.lens.name, label}, offered})
	}
	access, err := e.resource.fieldAccess(r)
	if err != nil {
		return resourceDescription{}, err
	}
	props := fieldProps(shown.Form.Components)
	if described.Fields, err = b.describedFields(r, e, access, props); err != nil {
		return resourceDescription{}, err
	}
	if slices.Contains(reach.tools, createRecord) {
		write, requires := writeSchemaOf(e.resource.resolved.inputs, props, access, kept, schema.OperationCreate)
		described.Create = write.document()
		if len(requires) > 0 {
			described.Create = map[string]any{"unavailable": uncreatable(requires)}
			described.Tools = slices.DeleteFunc(described.Tools, func(tool string) bool { return tool == createRecord })
		}
	}
	if slices.Contains(reach.tools, updateRecord) {
		write, _ := writeSchemaOf(e.resource.resolved.inputs, props, access, kept, schema.OperationEdit)
		described.Update = write.document()
	}
	for _, reached := range reach.actions {
		label, input, err := describedRun(r, reached.action)
		if err != nil {
			return resourceDescription{}, err
		}
		action := actionDescription{
			Name: reached.action.Schema.Name, Label: label, RunsOn: reached.target.String(),
			Destructive: reached.action.Destructive, Confirms: confirmsRun(reached.action),
			Queued: isQueued(reached.action), RequiresVersion: e.requiresVersions(reached.action), Input: input,
		}
		if tool, ok := e.exposure().ActionTool(action.Name); ok && reached.target != runsOnRecords {
			if tool.Description != "" {
				action.Description = &tool.Description
			}
			if tool.Input != nil {
				if action.Input, err = toolInputSchema(tool.Input); err != nil {
					return resourceDescription{}, err
				}
			}
		}
		described.Actions = append(described.Actions, action)
	}
	if described.Relationships, err = b.describedRelations(r, reach.relations); err != nil {
		return resourceDescription{}, err
	}

	return described, nil
}

// toolInputSchema is the JSON Schema of what an action's own tool takes in place of its modal.
func toolInputSchema(input *bind.ActionInput) (map[string]any, error) {
	inferred, err := inferredSchema(input.Type)
	if err != nil {
		return nil, err
	}
	var described map[string]any
	err = remarshal(inferred, &described)

	return described, err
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
	// A screen names a column by them: a program can't tell from the fields whether a list shows an author as `user_id` or
	// as `user__name`.
	for _, column := range shown.Table.Columns {
		var label string
		if err := json.Unmarshal(column.Props["label"], &label); err != nil {
			return listDescription{}, err
		}
		described.Columns = append(described.Columns, namedLabel{columnName(column), label})
	}
	for _, group := range shown.Table.Groups {
		described.Groups = append(described.Groups, namedLabel{group.Name, group.Label})
	}
	described.Filters, err = e.filterSchemas(seen.list, shown.Table.Filters, func(inputs []bind.Input) (bind.Access, error) {
		return bind.ResolveAccess(r, inputs)
	})

	return described, err
}

// tellRelated says of each filter of a relationship which resource's records its keys are, to a caller who may ask for
// it.
func (b *toolbox) tellRelated(r *web.Request, e exposed, list listDescription) error {
	seen, err := e.resource.tableFor(r)
	if err != nil {
		return err
	}
	filters, _ := list.Filters["properties"].(map[string]any)
	for _, filter := range seen.list.Filters {
		described, _ := filters[filter.Name].(map[string]any)
		if filter.Related == nil || described == nil {
			continue
		}
		related, ok := b.panel.linkedResourceOf(filter.Related)
		if !ok || related.resolved.routeKey != related.resolved.keyColumn {
			continue
		}
		open, err := b.describes(r, related)
		if err != nil {
			return err
		}
		if open {
			described["description"] = "The key of a `" + related.labels.Slug + "` record."
		}
	}

	return nil
}

func searchOf(list *bind.Table) searchDescription {
	columns := slices.Clone(list.Searchable)
	for _, related := range list.SearchRelated {
		columns = append(columns, related.Name())
	}

	return searchDescription{Searchable: len(columns) > 0 || list.SearchQuery != nil, Columns: columns}
}

// describedFields are the form's fields that the user sees, each once: the last declaration of one that the form has for
// each page. A field names the resource that it relates only to a caller who may ask for it.
func (b *toolbox) describedFields(r *web.Request, e exposed, access bind.Access, props map[string]map[string]jsontext.Value) ([]describedField, error) {
	relations, err := e.relations(r)
	if err != nil {
		return nil, err
	}
	var fields []describedField
	inputs := e.resource.resolved.inputs
	for i, input := range inputs {
		column := input.Field.Column
		repeated := slices.ContainsFunc(inputs[i+1:], func(later bind.Input) bool { return later.Field.Column == column })
		if repeated || access.IsHidden(column) || input.CurrentPassword || e.exposure().KeptOut.Holds(column) {
			continue
		}
		described := fieldSchema(input, props[column], access)
		label, _ := described["title"].(string)
		field := describedField{Name: column, Label: label, Schema: described}
		related := relations[column].resource
		if related == nil && input.Related != nil {
			related, _ = b.panel.linkedResourceOf(input.Related)
		}
		open, err := b.describes(r, related)
		if err != nil {
			return nil, err
		}
		if open {
			field.RelatedResource = &related.labels.Slug
		}
		if input.Morph != nil {
			field.RelatedResources = map[string]string{}
			for _, of := range input.Morph.Types {
				related, _ := b.panel.linkedResourceOf(of.Related)
				if open, err = b.describes(r, related); err != nil {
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

func (b *toolbox) describes(r *web.Request, related *resource) (bool, error) {
	if related == nil || !slices.Contains(b.panel.reachable(r), related) {
		return false, nil
	}

	return b.can(r, related, bind.OperationDescribe, "")
}
