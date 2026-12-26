package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// callTitle is a call as its step names it, by the catalog's words: none
// for a call of no resource that the panel knows.
func (p *panel) callTitle(ctx context.Context, tool string, arguments jsontext.Value) string {
	var asked struct {
		Resource string `json:"resource"`
		Action   string `json:"action"`
		Query    string `json:"query"`
	}
	_ = json.Unmarshal(arguments, &asked)
	key := "assistant.calls." + strings.ReplaceAll(tool, "-", "_")
	switch tool {
	case describeResources, getSharedContext, suggestEdits, showScreen:
		return p.trans(ctx, key, nil)
	case searchRecords:
		return p.trans(ctx, key, map[string]string{"query": asked.Query})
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

// recordsLabel is what count records of the resource slug are called: its
// model label for one, and its plural for any other count.
func (p *panel) recordsLabel(ctx context.Context, slug string, count int) string {
	res := p.resourceBySlug(slug)
	if res == nil {
		return ""
	}
	labels := res.declaration().labels.In(ctx)
	if count == 1 {
		return labels.ModelLabel
	}

	return labels.PluralModelLabel
}

// proposalSummary is what a proposal of the resource slug writes in one line: its label alone, with the one record by
// its title, or with how many records, and then place.
func (p *panel) proposalSummary(ctx context.Context, slug, label string, keys []string, records []schema.ProposalRecord, place string) string {
	switch {
	case len(keys) == 1 && len(records) > 0:
		return p.trans(ctx, "assistant.proposal.summary.record", map[string]string{"action": label, "record": "“" + records[0].Title + "”" + place})
	case len(keys) <= 1:
		return label
	}

	return replaced(p.transChoice(ctx, "assistant.proposal.summary.records", len(keys)), map[string]string{"action": label, "label": p.recordsLabel(ctx, slug, len(keys)) + place})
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
		Query    string `json:"query"`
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
		return replaced(p.transChoice(ctx, "assistant.did.listed", len(answered.Records)), map[string]string{"label": p.recordsLabel(ctx, asked.Resource, len(answered.Records))})
	case searchRecords:
		return replaced(p.transChoice(ctx, "assistant.did.found", len(answered.Results)), map[string]string{"query": asked.Query})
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

// calledRecords are up to ten of the records that a call's answer names, a list's, a search's hits, a run's or the
// one that it read or wrote, each by its title with the page that the user may open.
func (p *panel) calledRecords(r *web.Request, answer jsontext.Value) ([]schema.ProposalRecord, error) {
	type listed struct {
		Resource string `json:"resource"`
		Key      string `json:"key"`
	}
	var members map[string]jsontext.Value
	if json.Unmarshal(answer, &members) != nil {
		return nil, nil
	}
	var resource string
	_ = json.Unmarshal(members["resource"], &resource)
	var records []listed
	for _, list := range []string{"records", "results", "outcomes"} {
		if members[list].Kind() == '[' {
			if err := json.Unmarshal(members[list], &records); err != nil {
				return nil, err
			}
			break
		}
	}
	if records == nil && members["key"] != nil {
		records = []listed{{}}
		if err := json.Unmarshal(answer, &records[0]); err != nil {
			return nil, err
		}
	}
	records = records[:min(len(records), proposedRecords)]
	keys := map[string][]string{}
	for i := range records {
		if records[i].Resource == "" {
			records[i].Resource = resource
		}
		keys[records[i].Resource] = append(keys[records[i].Resource], records[i].Key)
	}
	// A search's hits come from several resources, each read at once.
	byKey := map[listed]schema.ProposalRecord{}
	for slug, of := range keys {
		shownOf, err := p.shownRecords(r, slug, of)
		if err != nil {
			return nil, err
		}
		for i, record := range shownOf {
			byKey[listed{slug, of[i]}] = record
		}
	}
	var shown []schema.ProposalRecord
	for _, record := range records {
		if one, ok := byKey[record]; ok {
			shown = append(shown, one)
		}
	}

	return shown, nil
}

// shownRecords are up to ten of the records of keys of the resource slug, each by its title, or its key when it has
// none, is gone or isn't the user's to view, with its page when the user may open it.
func (p *panel) shownRecords(r *web.Request, slug string, keys []string) ([]schema.ProposalRecord, error) {
	shown, _, err := p.namedRecords(r, slug, keys)

	return shown, err
}

// proposedRecords are the shownRecords of a proposal, each with the first line of what the list's card shows under its
// title.
func (p *panel) proposedRecords(r *web.Request, slug string, keys []string) ([]schema.ProposalRecord, error) {
	shown, found, err := p.namedRecords(r, slug, keys)
	if err != nil || len(found) == 0 {
		return shown, err
	}
	res := p.resourceBySlug(slug)
	column, err := res.cardDescription(exposed{panel: p, resource: res, at: bind.InterfaceAI}.within(r))
	if err != nil || column == "" {
		return shown, err
	}
	for i, record := range found {
		if record == nil {
			continue
		}
		value, err := wire.NewWriter().Attribute(record, column)
		var text string
		if err == nil && json.Unmarshal(value, &text) == nil {
			shown[i].Description = firstLine(text)
		}
	}

	return shown, nil
}

// namedRecords are the shownRecords, with the record that each names, nil for one that is gone or that the user may not
// view.
func (p *panel) namedRecords(r *web.Request, slug string, keys []string) ([]schema.ProposalRecord, []any, error) {
	keys = keys[:min(len(keys), proposedRecords)]
	res := p.resourceBySlug(slug)
	if res == nil || len(keys) == 0 {
		return []schema.ProposalRecord{}, nil, nil
	}
	found := map[string]any{}
	var err error
	if res.isStored() {
		for _, key := range keys {
			record, err := res.find(r, key)
			if err != nil && web.StatusOf(err) != http.StatusNotFound {
				return nil, nil, err
			}
			if err == nil {
				found[key] = record
			}
		}
	} else if found, err = res.selection(r, keys); err != nil {
		return nil, nil, err
	}
	shown := make([]schema.ProposalRecord, 0, len(keys))
	records := make([]any, 0, len(keys))
	reached := map[string]reachedRecord{}
	for _, key := range keys {
		record := found[key]
		if record != nil {
			if err := res.reach(r, reached, key, record); err != nil {
				return nil, nil, err
			}
		}
		viewed, ok := reached[key]
		records = append(records, viewed.record)
		if !ok {
			shown = append(shown, schema.ProposalRecord{Title: key})
			continue
		}
		title, err := res.recordTitle(r.Context(), record)
		if err != nil {
			return nil, nil, err
		}
		named := schema.ProposalRecord{Title: cmp.Or(title, key)}
		if res.nested == nil {
			page, err := res.openURL(r.Context(), record)
			if err != nil {
				return nil, nil, err
			}
			if page != "" {
				named.URL = &page
			}
		}
		shown = append(shown, named)
	}

	return shown, records, nil
}

// cardDescription is the column of the record's own that the list's card shows under its title, as the viewer sees the
// list, or "" when there is none or a part of the panel hides it from them.
func (r *resource) cardDescription(ctx context.Context) (string, error) {
	seen, err := r.tableFor(ctx)
	if err != nil {
		return "", err
	}
	for _, column := range seen.settings.Columns {
		var card schema.CardRole
		var name string
		if json.Unmarshal(column.Props["card"], &card) != nil || card != schema.CardRoleDescription || json.Unmarshal(column.Props["name"], &name) != nil {
			continue
		}
		_, related := seen.list.Related[name]
		computed := slices.ContainsFunc(seen.list.Computed, func(computed bind.Computed) bool { return computed.Name == name })
		if related || computed || strings.Contains(name, ".") {
			return "", nil
		}
		access, err := r.readerAccess(ctx, programReader)
		if err != nil || access.IsHidden(name) {
			return "", err
		}

		return name, nil
	}

	return "", nil
}

// firstLine is the first line of text that holds more than spaces, cut to descriptionCharacters, or nil for none.
func firstLine(text string) *string {
	for line := range strings.Lines(text) {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		if characters := []rune(line); len(characters) > descriptionCharacters {
			line = string(characters[:descriptionCharacters]) + "…"
		}

		return &line
	}

	return nil
}

// The records that a proposal or a call's line names.
const proposedRecords = 10

// The characters of a record's description line, before an ellipsis.
const descriptionCharacters = 160

func replaced(text string, values map[string]string) string {
	for name, value := range values {
		text = strings.ReplaceAll(text, ":"+name, value)
	}

	return text
}
