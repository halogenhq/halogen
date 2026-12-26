package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// reachedRelation is a relation of a resource whose manager the caller reaches, with the actions that link records
// and unlink them.
type reachedRelation struct {
	manager *relationManager
	actions []string
}

// unlinks reports whether one of the relation's actions unlinks records, which the user confirms first.
func (reached reachedRelation) unlinks() bool {
	return slices.ContainsFunc(reached.actions, func(name string) bool { return isUnlink(bind.Builtin(name)) })
}

func isUnlink(builtin bind.Builtin) bool {
	return builtin == bind.BuiltinDetach || builtin == bind.BuiltinDissociate
}

// relationsOf are the relations of res whose managers its access opens and the caller's scopes and policy let through.
func (b *toolbox) relationsOf(r *web.Request, res *resource) ([]reachedRelation, error) {
	var reached []reachedRelation
	for _, entry := range res.relationManagers() {
		open, err := b.can(r, res, bind.OperationRelationship, entry.manager.name())
		if err != nil {
			return nil, err
		}
		if open {
			reached = append(reached, reachedRelation{entry.manager, entry.manager.links})
		}
	}

	return reached, nil
}

type relationshipDescription struct {
	Name  string `json:"name"`
	Label string `json:"label"`
	// RelatedResource names the resource of the related records to a caller who may ask for it.
	RelatedResource *string  `json:"relatedResource"`
	Actions         []string `json:"actions"`
	// Input is the JSON Schema of the join row's values that an attach takes, null without a join row.
	Input any `json:"input"`
}

func (b *toolbox) describedRelations(r *web.Request, relations []reachedRelation) ([]relationshipDescription, error) {
	described := []relationshipDescription{}
	for _, reached := range relations {
		manager := reached.manager
		input, err := manager.joinRowSchema(r)
		if err != nil {
			return nil, err
		}
		relation := relationshipDescription{Name: manager.name(), Label: manager.tab(r).Label, Actions: reached.actions}
		if input != nil {
			relation.Input = input
		}
		related, _ := b.panel.resourceOf(manager.relatedModel())
		open, err := b.describes(r, related)
		if err != nil {
			return nil, err
		}
		if open {
			relation.RelatedResource = &related.labels.Slug
		}
		described = append(described, relation)
	}

	return described, nil
}

// joinRowSchema is the JSON Schema of the join row's values that an attach takes, as the user sees its fields, or nil
// for a manager without a JoinRowForm.
func (m *relationManager) joinRowSchema(ctx context.Context) (map[string]any, error) {
	if m.joinForm == nil {
		return nil, nil
	}
	components, err := m.joinSchema(ctx)
	if err != nil {
		return nil, err
	}
	access, err := bind.ResolveAccess(ctx, m.joinFields.Inputs)
	if err != nil {
		return nil, err
	}
	write, _ := writeSchemaOf(m.joinFields.Inputs, fieldProps(components), access, nil, schema.OperationCreate)

	return write.document(), nil
}

// joinInput is what a card shows of input among the join row's fields.
func (m *relationManager) joinInput(ctx context.Context, input map[string]jsontext.Value) ([]schema.ProposalInput, error) {
	if m.joinForm == nil || len(input) == 0 {
		return nil, nil
	}
	components, err := m.joinSchema(ctx)
	if err != nil {
		return nil, err
	}
	access, err := bind.ResolveAccess(ctx, m.joinFields.Inputs)
	if err != nil {
		return nil, err
	}

	return sentInput(components, access, input), nil
}

// unknownRelationship names the relationships of the resource in place of refusal, where the caller reaches some.
func (b *toolbox) unknownRelationship(r *web.Request, slug, relation string, refusal error) error {
	if own, ok := errors.AsType[*toolError](refusal); !ok || own.code != "not_found" {
		return refusal
	}
	for _, res := range b.panel.reachable(r) {
		if res.labels.Slug != slug {
			continue
		}
		reached, err := b.relationsOf(r, res)
		if err != nil {
			return err
		}
		if len(reached) > 0 {
			names := namesOf(reached, func(reached reachedRelation) string { return reached.manager.name() })
			return newToolError("not_found", "No relationship `%s` of `%s` is open to you.%s", relation, slug, offered("relationships", names))
		}
	}

	return refusal
}

// runRelationship links the related records in keys to the record through the relation's manager, or unlinks them, as
// the record's edit page binds the manager and as the HTTP API's relationships do: the record's policy decides on the
// record and the related resource's on each related record. An unlink waits for the user's yes, as the panel's modal
// asks for it.
func (b *toolbox) runRelationship(r *web.Request, asked runArguments, approved approval) (toolReply, error) {
	_, sendsVersion := keyIn(asked.Version)
	switch {
	case asked.Resource == nil || asked.Record == nil:
		return toolReply{}, invalidArguments("A relationship's action names its `resource`, the `relationship` and the `record` whose relation changes.")
	case asked.Selection != nil || sendsVersion || len(asked.Versions) > 0:
		return toolReply{}, invalidArguments("A relationship's action takes the related records in `keys`, without `selection` or versions.")
	case len(asked.Keys) == 0:
		return toolReply{}, invalidArguments("Name the related records in `keys`.")
	}
	slug, relation := *asked.Resource, *asked.Relationship
	e, err := b.target(r, slug, asked.Parent, bind.OperationRelationship, relation)
	if err != nil {
		return toolReply{}, b.unknownRelationship(r, slug, relation, err)
	}
	managers := e.resource.relationManagers()
	at := slices.IndexFunc(managers, func(entry registeredManager) bool { return entry.manager.name() == relation })
	if at < 0 {
		return toolReply{}, b.unknownRelationship(r, slug, relation, unknownResource(slug))
	}
	if links := managers[at].manager.links; !slices.Contains(links, asked.Action) {
		return toolReply{}, newToolError("not_found", "The relationship `%s` of `%s` doesn't run `%s`.%s", relation, slug, asked.Action, offered("actions", links))
	}
	// The manager reads the record's key from the route, as on its pages.
	owned := r.WithHTTP(r.Clone(r.Context()))
	owned.SetPathValue("record", string(*asked.Record))
	mp, err := (&resourcePages{panel: b.panel, resource: e.resource}).bindManagerNamed(owned, relation, recordEdit)
	if err != nil {
		return toolReply{}, err
	}
	keys := keyTexts(asked.Keys)
	var action *bind.Action
	var joined db.Values
	var shown []schema.ProposalInput
	if isUnlink(bind.Builtin(asked.Action)) {
		action, err = mp.unlinker(owned)
	} else if action, err = mp.linker(owned, asked.Action); err == nil {
		input, encoded := json.Marshal(asked.Input)
		if encoded != nil {
			return toolReply{}, encoded
		}
		joined, err = mp.joinedFrom(owned, action, input)
		if err = runRefused(runsOnRecords, err); err == nil {
			shown, err = mp.manager.joinInput(owned, asked.Input)
		}
	}
	if err != nil {
		return toolReply{}, err
	}
	confirmed := !isUnlink(action.Builtin) && !b.asksEveryWrite
	if !confirmed {
		if confirmed, err = approved(r); err != nil {
			return toolReply{}, err
		}
	}
	related, _ := b.panel.resourceOf(mp.manager.relatedModel())
	if !confirmed {
		if isUnlink(action.Builtin) {
			linked, err := mp.resource.selection(owned, keys)
			if err != nil {
				return toolReply{}, err
			}
			for _, key := range keys {
				if linked[key] == nil {
					return toolReply{}, newToolError("not_found", "The `%s` of the record hold no record `%s`: send the keys of linked records alone.", relation, key)
				}
			}
		}
		owner, err := e.title(owned, mp.owner)
		if err != nil {
			return toolReply{}, err
		}
		place := " (" + str.UpperFirst(e.resource.Labels().In(owned).ModelLabel) + " “" + owner + "”, " + mp.manager.tab(owned).Label + ")"
		// Who reads the record reads the titles of what it relates to, but none of a resource that is closed to AI.
		of := exposed{panel: b.panel, resource: related, at: bind.InterfaceAI}
		of.unnamed = !e.reads() || !of.exposure().Allows(bind.Operation{Kind: bind.OperationRead})
		// The resource finds the records that it names by their route keys. A link takes the model's keys, as its form's
		// select holds them.
		shownKeys := keys
		if !isUnlink(action.Builtin) {
			named := min(len(keys), proposedRecords)
			routeKeys, err := mp.resource.linkableRouteKeys(owned, action, keys[:named])
			if err != nil {
				return toolReply{}, err
			}
			shownKeys = append(routeKeys, keys[named:]...)
		}
		message, err := b.runQuestion(owned, of, action, runsOnRecords, shownKeys, place)
		if err != nil {
			return toolReply{}, err
		}
		return toolReply{proposal: &proposal{
			message: message, label: b.panel.actionLabel(owned, action), keys: keys, shown: shownKeys, resource: related.labels.Slug, input: shown, place: place,
		}}, nil
	}
	ran := ranAction{data: jsontext.Value("null")}
	if isUnlink(action.Builtin) {
		ctx, tell := gather(owned.Context())
		defer tell()
		ran.outcomes = mp.unlinkEach(owned.WithContext(ctx), action, keys)
		// The related records' titles are their own resource's, which may keep them from AI.
		untitle(ran.outcomes)
	} else {
		// A link takes the model's keys, and a page is found by the route's.
		if related.resolved.keyColumn != related.resolved.routeKey {
			if ran.routeKeys, err = mp.resource.linkableRouteKeys(owned, action, keys); err != nil {
				return toolReply{}, err
			}
		}
		if err := mp.linkAll(owned, action, keys, joined); err != nil {
			return toolReply{}, err
		}
		for _, key := range keys {
			ran.outcomes = append(ran.outcomes, schema.RecordOutcome{Key: key, Outcome: schema.OutcomeSucceeded})
		}
	}

	return ranReply(r, &exposed{panel: b.panel, resource: related, at: bind.InterfaceAI}, &slug, asked.Action, ran)
}
