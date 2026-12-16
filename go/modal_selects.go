package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"
	"sync"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func chosenIn(ctx context.Context, field bind.Input) (validation.Rule, error) {
	if field.Related == nil || field.Exists == nil {
		return field.Exists, nil
	}
	var related *resource
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		related, _ = panel.resourceOf(field.Related)
	}
	switch {
	case related == nil && field.Holds == nil:
		return field.Exists, nil
	case field.Link != nil:
		return chosenKeysRule{related: related, holds: field.Holds, link: field.Link}, nil
	default:
		return chosenRule{related: related, holds: field.Holds, held: heldByItems(ctx, field)}, nil
	}
}

type heldItemsKey struct{}

// An item keeps the choice that an item of the record being edited holds, as the record's own fields keep theirs.
func (r *resource) withHeldItems(req *web.Request, record any) *web.Request {
	if record == nil {
		return req
	}
	attributes := sync.OnceValues(func() (schema.ResourceRecord, error) { return r.editAttributes(record) })

	return req.WithContext(context.WithValue(req.Context(), heldItemsKey{}, func(path string) ([]string, error) {
		held, err := attributes()
		if err != nil {
			return nil, err
		}

		return itemOptionValues(r.inputs, held, path), nil
	}))
}

func heldByItems(ctx context.Context, field bind.Input) func() ([]string, error) {
	items, ok := ctx.Value(heldItemsKey{}).(func(path string) ([]string, error))
	path := validate.ItemsPath(ctx)
	if !ok || path == "" {
		return nil
	}

	return func() ([]string, error) { return items(path + "." + field.Field.Column) }
}

type modalSelect struct {
	action, path string
	related      reflect.Type
	inForm       bool
	// Outside the lists, where the form's select bounds its records too.
	isRelationship bool
}

// The browser asks the form's select of the same path for the options of a modal's.
func (r *resource) modalSelects() []modalSelect {
	titles := relationshipTitles(r.declared.Form.Components)
	var selects []modalSelect
	var collect func(action *bind.Action)
	collect = func(action *bind.Action) {
		modal := relationshipTitles(action.Schema.Schema)
		for path, input := range bind.FieldsOf(action.Inputs, "") {
			found := modalSelect{action: action.Schema.Name, path: path, related: input.Related}
			switch {
			case input.Related != nil && input.Exists != nil && !strings.Contains(path, "."):
				_, offered := formSelect(r.inputs, input)
				title, ok := titles[path]
				found.isRelationship, found.inForm = true, offered && ok && title == modal[path]
			case input.Options != nil:
				found.inForm = r.answersOptionsOf(path, input)
			default:
				continue
			}
			selects = append(selects, found)
		}
		for _, footer := range action.Footers {
			collect(footer)
		}
	}
	for place := range places {
		for _, action := range bind.Actions(r.actions.bound[place]) {
			collect(action)
		}
	}

	return selects
}

func (r *resource) answersOptionsOf(path string, input bind.Input) bool {
	for at, own := range optionFields(r.inputs) {
		if at == path {
			return own.Related == input.Related && own.SearchResults == input.SearchResults && slices.Equal(own.Parents, input.Parents)
		}
	}

	return false
}

func relationshipTitles(components []schema.Component) map[string]string {
	titles := map[string]string{}
	for _, component := range components {
		var props struct {
			Name         string               `json:"name"`
			Relationship *schema.Relationship `json:"relationship"`
			Children     []schema.Component   `json:"children"`
		}
		encoded, err := json.Marshal(component.Props)
		if err != nil || json.Unmarshal(encoded, &props) != nil {
			continue
		}
		if component.Component == "Select" && props.Relationship != nil {
			titles[props.Name] = props.Relationship.TitleAttribute
		}
		maps.Copy(titles, relationshipTitles(props.Children))
	}

	return titles
}

// A modal's select takes its policy and its scope from the form's select that stands for it, so one without is refused.
func (p *panel) modalSelectProblems(booted map[*resource]bool) []error {
	var problems []error
	for _, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		owner := fmt.Sprintf("halogen: the %s panel's %s resource", p.id, resource.Labels().Slug)
		problems = append(problems, p.modalSelectProblemsOf(owner, resource)...)
		for _, entry := range resource.relationManagers() {
			related, ok := p.resourceOf(entry.manager.relatedModel())
			if !ok || !booted[related] {
				continue
			}
			if bound := entry.manager.unbound(related); bound != nil {
				problems = append(problems, p.modalSelectProblemsOf(owner+"'s "+entry.manager.name()+" relation manager", bound)...)
			}
		}
	}

	return problems
}

func (p *panel) modalSelectProblemsOf(owner string, resource *resource) []error {
	var problems []error
	var unrelated, unanswered []string
	for _, s := range resource.modalSelects() {
		named := fmt.Sprintf("the %s action's %s", s.action, s.path)
		switch {
		case !s.inForm && s.isRelationship:
			unrelated = append(unrelated, named)
		case !s.inForm:
			unanswered = append(unanswered, named)
		case s.related != nil:
			if _, ok := p.resourceOf(s.related); !ok {
				problems = append(problems, fmt.Errorf("%s's %s action's %s select: the panel has no resource of %s, whose policy and scope bound the records it chooses: register one", owner, s.action, s.path, s.related.Name()))
			}
		}
	}
	if len(unrelated) > 0 {
		problems = append(problems, fmt.Errorf("%s: its form has no relationship select of the same column and title as %s: an action's relationship select chooses among the records that the form's does", owner, strings.Join(unrelated, ", ")))
	}
	if len(unanswered) > 0 {
		problems = append(problems, fmt.Errorf("%s: its form has no select of the same path and parents as %s, and a modal asks the form's for the options that the server finds: add it to the form, or list the choices with Options", owner, strings.Join(unanswered, ", ")))
	}

	return problems
}
