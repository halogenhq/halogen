package ai

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
)

// Access is what a resource opens to AI, such as the clients of the panel's
// MCP server, which its AI function returns. A resource without one opens its
// reads alone.
type Access struct {
	aiAccessBinding

	exposure bind.Exposure
	excluded []any
	managers []any
	// What DiscussionFields names, once a call of it set asked.
	discussed []any
	asked     bool
	problems  []error
}

// NewAccess returns an access that opens nothing, which keeps a resource out
// of every answer unless a setter opens something.
func NewAccess() *Access {
	return newAccess(bind.Exposure{})
}

func newAccess(exposure bind.Exposure) *Access {
	a := &Access{exposure: exposure}
	a.aiAccessBinding = a.bindAIAccess

	return a
}

// Its own name keeps the binding's type out of the documentation.
type aiAccessBinding = bind.AIAccessBinding

// NewReadAccess returns an access that opens the resource's reads: describing
// it, and listing, reading and searching its records.
//
//	resource.AI(func(p *models.Product) *ai.Access {
//		return ai.NewReadAccess().Update().WithoutFields(&p.Cost)
//	})
func NewReadAccess() *Access {
	return newAccess(bind.Exposure{Reads: true})
}

// Description says what the records are and when to use them, in the words
// that the model reads.
func (a *Access) Description(description string) *Access {
	a.exposure.Description = description

	return a
}

// Create opens the create page's write.
func (a *Access) Create() *Access {
	a.exposure.Creates = true

	return a
}

// Update opens the edit page's write.
func (a *Access) Update() *Access {
	a.exposure.Updates = true

	return a
}

// Delete opens the Delete action, which the user confirms. The resource must
// show it on a record.
func (a *Access) Delete() *Access {
	a.exposure.Deletes = true

	return a
}

// Action opens the action A, which the resource runs on a record or on none:
//
//	ai.NewReadAccess().Action[actions.Publish]()
func (a *Access) Action[A any]() *Access {
	a.exposure.Actions = bind.AddActionRef(a.exposure.Actions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

// ActionWith opens the action A, as Action does, with a tool of its own that
// tool describes: what the action does and when the model runs it, and an
// input that the model fills in place of the action's modal. The action's
// Authorize and Handle stay its own.
//
//	ai.NewReadAccess().ActionWith[actions.Publish](ai.NewActionTool().Description("Publishes the post now."))
func (a *Access) ActionWith[A any](tool *ActionTool) *Access {
	ref := bind.ActionRefOf(reflect.TypeFor[A]())
	if tool == nil {
		a.problems = append(a.problems, fmt.Errorf("its ActionWith of %s takes no tool: pass ai.NewActionTool()", ref.Name))
		return a
	}
	a.exposure.Actions = bind.AddActionRef(a.exposure.Actions, ref)
	opened := bind.ActionTool{Action: ref, Description: tool.description, Input: tool.input}
	a.exposure.ActionTools = append(a.exposure.ActionTools, opened)

	return a
}

// BulkAction opens the toolbar's bulk action A, on the records that a call
// names or that a filter matches.
func (a *Access) BulkAction[A any]() *Access {
	a.exposure.BulkActions = bind.AddActionRef(a.exposure.BulkActions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

// RelationManager opens the attach, detach, associate and dissociate of the
// relation manager over the relationship that relation points to in the
// probe, as the resource lists it among its relation managers:
//
//	ai.NewReadAccess().RelationManager(&p.Tags)
func (a *Access) RelationManager(relation any) *Access {
	a.managers = append(a.managers, relation)

	return a
}

// WithoutFields keeps the columns that fields point to in the probe out of
// everything that AI reads, filters, sorts and writes, though the user
// sees them in the panel. What shows a relationship leaves with its foreign
// key, as the customer's name does with &p.CustomerID.
func (a *Access) WithoutFields(fields ...any) *Access {
	a.excluded = append(a.excluded, fields...)

	return a
}

// DiscussionFields lets the readers of a record's discussion ask the panel's
// assistant in it, by mentioning it in a message. It reads the messages and
// the columns that fields point to in the probe, and nothing else:
//
//	ai.NewReadAccess().DiscussionFields(&p.Title, &p.Stage, &p.Excerpt)
//
// Everyone who opens the discussion reads its answers, so the panel boots
// with a field alone that each page with the discussion shows to every one
// of its readers. A call without fields lets it read the messages alone.
func (a *Access) DiscussionFields(fields ...any) *Access {
	a.asked, a.discussed = true, append(a.discussed, fields...)

	return a
}

func (a *Access) bindAIAccess(probe *bind.Probe) (bind.Exposure, error) {
	if len(a.problems) > 0 {
		return bind.Exposure{}, errors.Join(a.problems...)
	}
	kept, err := probe.KeptOut(a.excluded)
	if err != nil {
		return bind.Exposure{}, fmt.Errorf("its WithoutFields: %w", err)
	}
	exposure := a.exposure
	exposure.KeptOut = kept
	if a.asked {
		exposure.DiscussionFields = make([]bind.Field, 0, len(a.discussed))
	}
	for _, column := range a.discussed {
		field, err := probe.Resolve(column)
		if err != nil {
			return bind.Exposure{}, fmt.Errorf("its DiscussionFields, which takes the columns of the record itself: %w", err)
		}
		exposure.DiscussionFields = append(exposure.DiscussionFields, field)
	}
	for _, manager := range a.managers {
		relation, err := probe.Relation(manager)
		if err != nil {
			return bind.Exposure{}, fmt.Errorf("its RelationManager: %w", err)
		}
		exposure.RelationManagers = append(exposure.RelationManagers, relation.Name)
	}

	return exposure, nil
}

// ActionTool is the tool that an action runs with for AI, which ActionWith
// opens: its description, and the input that the model fills.
type ActionTool struct {
	description string
	input       *bind.ActionInput
}

// NewActionTool returns a tool that runs its action with the modal's input,
// described by the action's label alone.
func NewActionTool() *ActionTool {
	return &ActionTool{}
}

// Description says what the action does and when the model runs it.
func (t *ActionTool) Description(description string) *ActionTool {
	t.description = description

	return t
}

// Input takes T from the model in place of the modal's input I, a simpler or
// stabler shape, which convert turns into the modal's input, whose rules
// then check it. Its JSON Schema describes the action's input to the model,
// and a member that T doesn't declare is refused. The panel fails to boot
// when I isn't the action's input.
//
//	ai.NewActionTool().Input(func(in PublishOn) actions.PublishInput { ... })
func (t *ActionTool) Input[T, I any](convert func(input T) I) *ActionTool {
	t.input = &bind.ActionInput{
		Type: reflect.TypeFor[T](), Modal: reflect.TypeFor[I](),
		Decode: func(sent []byte) ([]byte, error) {
			var input T
			if err := json.Unmarshal(sent, &input, json.RejectUnknownMembers(true)); err != nil {
				return nil, err
			}
			return json.Marshal(convert(input))
		},
	}

	return t
}
