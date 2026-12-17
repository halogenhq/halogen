package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
)

// callTitle is a call as its step names it, by the catalog's words: none
// for a call of no resource that the panel knows.
func (p *panel) callTitle(ctx context.Context, tool string, arguments jsontext.Value) string {
	var asked struct {
		Resource string `json:"resource"`
		Action   string `json:"action"`
		Search   string `json:"search"`
	}
	_ = json.Unmarshal(arguments, &asked)
	key := "assistant.calls." + strings.ReplaceAll(tool, "-", "_")
	switch tool {
	case describeResources:
		return p.trans(ctx, key, nil)
	case searchRecords:
		return p.trans(ctx, key, map[string]string{"query": asked.Search})
	case runAction:
		return p.trans(ctx, key, map[string]string{"action": p.calledAction(ctx, asked.Resource, asked.Action)})
	case listRecords, getRecord, createRecord, updateRecord, deleteRecord:
		if plural := p.pluralLabel(ctx, asked.Resource); plural != "" {
			return p.trans(ctx, key, map[string]string{"resource": plural})
		}
	}

	return ""
}

func (p *panel) pluralLabel(ctx context.Context, slug string) string {
	if res := p.resourceBySlug(slug); res != nil {
		return res.declaration().labels.In(ctx).PluralModelLabel
	}

	return ""
}

// calledAction is the label of the resource's action that a call names, or
// its name for an action that no resource labels, as a panel's.
func (p *panel) calledAction(ctx context.Context, slug, name string) string {
	if res := p.resourceBySlug(slug); res != nil {
		e := exposed{panel: p, resource: res, at: bind.InterfaceAI}
		for _, target := range []runTarget{runsOnRecord, runsOnRecords, runsOnResource} {
			if action, err := e.action(name, target); err == nil {
				return p.actionLabel(ctx, action)
			}
		}
	}

	return name
}

// callSummary is the line that the user reads of a call's answer, by the
// catalog's words.
func (p *panel) callSummary(ctx context.Context, tool string, arguments, answer jsontext.Value) string {
	var asked struct {
		Resource string `json:"resource"`
		Action   string `json:"action"`
		Search   string `json:"search"`
	}
	_ = json.Unmarshal(arguments, &asked)
	var answered struct {
		Records []any  `json:"records"`
		Results []any  `json:"results"`
		Key     string `json:"key"`
		Title   string `json:"title"`
		Queued  bool   `json:"queued"`
		Label   string `json:"label"`
	}
	_ = json.Unmarshal(answer, &answered)
	title := map[string]string{"title": answered.Title}
	if answered.Title == "" {
		title["title"] = answered.Key
	}
	switch tool {
	case describeResources:
		return p.trans(ctx, "assistant.did.described", nil)
	case listRecords:
		return replaced(p.transChoice(ctx, "assistant.did.listed", len(answered.Records)), map[string]string{"resource": p.pluralLabel(ctx, asked.Resource)})
	case searchRecords:
		return replaced(p.transChoice(ctx, "assistant.did.found", len(answered.Results)), map[string]string{"query": asked.Search})
	case getRecord:
		return p.trans(ctx, "assistant.did.got", title)
	case createRecord:
		return p.trans(ctx, "assistant.did.created", title)
	case updateRecord:
		return p.trans(ctx, "assistant.did.updated", title)
	case deleteRecord:
		return p.trans(ctx, "assistant.did.deleted", title)
	case runAction:
		if answered.Queued {
			return p.trans(ctx, "assistant.did.queued", map[string]string{"action": p.calledAction(ctx, asked.Resource, asked.Action)})
		}
		return p.trans(ctx, "assistant.did.ran", map[string]string{"action": p.calledAction(ctx, asked.Resource, asked.Action)})
	}

	return ""
}

func replaced(text string, values map[string]string) string {
	for name, value := range values {
		text = strings.ReplaceAll(text, ":"+name, value)
	}

	return text
}
