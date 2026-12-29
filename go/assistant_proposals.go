package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// proposeCreate checks a create-record call as the create would, and returns what the user is asked to approve:
// the changes, narrowed for the reader as the activity log narrows them, and no record yet.
func (b *toolbox) proposeCreate(r *web.Request, arguments jsontext.Value) (schema.Proposal, error) {
	tool, _ := assistantTool(createRecord)
	var asked createArguments
	if err := tool.read(arguments, &asked); err != nil {
		return schema.Proposal{}, err
	}
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationCreate, "")
	if err != nil {
		return schema.Proposal{}, err
	}
	values, err := e.previewValues(r, schema.OperationCreate, asked.Values)
	if err != nil {
		return schema.Proposal{}, err
	}
	changes, err := e.resource.previewCreate(e.within(r), write{kind: writeProgram, values: values})
	if err != nil {
		return schema.Proposal{}, refusesWhole("values", err)
	}

	return b.proposal(r, e, "actions.create", nil, changes, values)
}

// proposeUpdate checks an update-record call as the save would, the version included, and returns what the user is
// asked to approve: the record, and the changes narrowed for the reader.
func (b *toolbox) proposeUpdate(r *web.Request, arguments jsontext.Value) (schema.Proposal, error) {
	tool, _ := assistantTool(updateRecord)
	var asked updateArguments
	if err := tool.read(arguments, &asked); err != nil {
		return schema.Proposal{}, err
	}
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationUpdate, "")
	if err != nil {
		return schema.Proposal{}, err
	}
	record, err := e.resource.find(e.within(r), string(asked.Key))
	if err != nil {
		return schema.Proposal{}, err
	}
	decided, err := can(r, b.caller, e.resource, through(bind.InterfaceAI, bind.OperationUpdate, ""), record)
	if err == nil {
		err = decidedOn(decided, asked.Resource)
	}
	if err != nil {
		return schema.Proposal{}, err
	}
	if !e.resource.withoutVersionCheck {
		sent, ok := keyIn(asked.Version)
		if !ok || sent == "" {
			return schema.Proposal{}, refusedInput("version", "This write requires the record's `version`, as get-record gave it.")
		}
		current, err := e.resource.formVersion(r, record)
		if err != nil {
			return schema.Proposal{}, err
		}
		if current.String() != sent {
			return schema.Proposal{}, e.staleRecord(r, string(asked.Key))
		}
	}
	values, err := e.previewValues(r, schema.OperationEdit, asked.Values)
	if err != nil {
		return schema.Proposal{}, err
	}
	changes, err := e.resource.previewUpdate(e.within(r), record, write{kind: writeProgram, values: values})
	if err != nil {
		return schema.Proposal{}, refusesWhole("values", err)
	}

	return b.proposal(r, e, "actions.save", record, changes, values)
}

// previewValues are the values of a call among the fields that the write takes from the user.
func (e exposed) previewValues(r *web.Request, operation schema.Operation, values map[string]jsontext.Value) (map[string]jsontext.Value, error) {
	takes, _, err := e.writeSchema(e.within(r), operation)
	if err != nil {
		return nil, err
	}
	body, err := json.Marshal(values)
	if err != nil {
		return nil, err
	}

	return e.writeBody(body, takes.properties)
}

// proposal is a write's proposal in the panel's own words: the label, the record by its title, with its page when the
// user may open it, and the changes as the activity log shows them to the reader, with the value that the model writes
// into a secret field and never the one that it replaces.
func (b *toolbox) proposal(r *web.Request, e exposed, label string, record any, changes []FieldChange, values map[string]jsontext.Value) (schema.Proposal, error) {
	proposed := schema.Proposal{Label: b.panel.trans(r, label, nil), Records: []schema.ProposalRecord{}}
	// A proposal without its record is a create's.
	proposed.Summary = b.panel.trans(r, "assistant.proposal.summary.create", map[string]string{"action": proposed.Label, "label": e.resource.Labels().In(r).ModelLabel})
	if record != nil {
		title, err := e.resource.recordTitle(r.Context(), record)
		if err != nil {
			return schema.Proposal{}, err
		}
		shown := schema.ProposalRecord{Title: title}
		within := e.within(r)
		if e.authorizeView(within, record) == nil {
			page, err := e.resource.openURL(within, record)
			if err != nil {
				return schema.Proposal{}, err
			}
			if page != "" {
				shown.URL = &page
			}
		}
		proposed.Records = append(proposed.Records, shown)
		proposed.Summary = b.panel.trans(r, "assistant.proposal.summary.record", map[string]string{"action": proposed.Label, "record": "“" + title + "”"})
	}
	projection, err := e.resource.activityProjection(e.within(r))
	if err != nil {
		return schema.Proposal{}, err
	}
	proposed.Changes = projection.changes(changes, openPages{})
	if err := projection.name(e.within(r), shownChanges(Activity{Changes: changes}, proposed.Changes)); err != nil {
		return schema.Proposal{}, err
	}
	for i, change := range proposed.Changes {
		if change.Masked == nil {
			continue
		}
		if written, ok := writtenValue(values, change.Field); ok {
			proposed.Changes[i].New = written
		}
	}
	if proposed.Input, err = e.extraInput(e.within(r), values); err != nil {
		return schema.Proposal{}, err
	}

	return proposed, nil
}

// extraInput is what a card shows of values among the form's extra inputs, which no column of the record takes.
func (e exposed) extraInput(ctx context.Context, values map[string]jsontext.Value) ([]schema.ProposalInput, error) {
	sent := map[string]jsontext.Value{}
	for _, input := range e.resource.resolved.inputs {
		if value, ok := values[input.Field.Column]; ok && input.Field.Extra {
			sent[input.Field.Column] = value
		}
	}
	if len(sent) == 0 {
		return nil, nil
	}
	shown, err := e.resource.declaredFor(ctx)
	if err != nil {
		return nil, err
	}
	access, err := e.resource.fieldAccess(ctx)
	if err != nil {
		return nil, err
	}

	return sentInput(shown.Form.Components, access, sent), nil
}

// writtenValue is the value that a call writes into field, which a related record's field names after its
// relationship, as author.email.
func writtenValue(values map[string]jsontext.Value, field string) (jsontext.Value, bool) {
	if value, ok := values[field]; ok {
		return value, true
	}
	relationship, rest, ok := strings.Cut(field, ".")
	var related map[string]jsontext.Value
	if !ok || json.Unmarshal(values[relationship], &related) != nil {
		return nil, false
	}

	return writtenValue(related, rest)
}
