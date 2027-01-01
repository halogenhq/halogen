package halogen

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"path"
	"slices"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"go.laravel.com/lang"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/mcpwire"
	"halogenhq.dev/halogen/schema"
)

const (
	// Where a renderer's screen document takes the panel's words.
	documentWords = `<script type="application/json"></script>`
	documentRoot  = "ui://halogen/screen/"
	screenMeta    = "halogenhq.dev/screen"
	// Claude gives a card no result past about 150,000 characters.
	longestCard = 140_000
)

const showCardDescription = "Shows the user a card in the chat with up to three parts: a table of records, figures or a record. " +
	"Read what you need with the other tools first, then call this once, for the answer that is worth looking at. " +
	"A part carries a query, never data: a `resource` with what its list takes, as describe-resources gives it. " +
	"A table takes `per_page` up to 10 and the `columns` to show. " +
	"A figure is an `aggregate` over a `column`, which `count` needs none of, and one with a `date` column covers its last `days`. " +
	"A record takes its `key`. " +
	"The card shows the values, so say what they mean rather than list them again. " +
	"A fault names its path, such as `parts[1].date`: correct that part and call this again."

// screenDocument is the HTML that an AI client draws the panel's screens with: the renderer's, with the words of a locale,
// the colors that the panel registers and nobody's data, since a client may keep it for all its users.
type screenDocument struct {
	html, build, locale string
}

// uri has the build in it, since clients keep a document by its address.
func (d screenDocument) uri() string { return documentRoot + d.build + "/" + d.locale }

// screenDocuments are those built, by locale.
type screenDocuments struct{ built sync.Map }

func (p *panel) screenDocument(ctx context.Context, locale string) (screenDocument, error) {
	if built, ok := p.screenDocuments.built.Load(locale); ok {
		return built.(screenDocument), nil
	}
	words := struct {
		Build    string            `json:"v"`
		Locale   string            `json:"locale"`
		Messages map[string]string `json:"messages"`
	}{Locale: locale, Messages: p.languages.translator.Catalog(lang.WithLocale(ctx, locale))}
	var colors string
	if p.look.colors != nil {
		if css := styleSheet(nil, p.look.colors.registered()); css != "" {
			colors = "<style>" + css + "</style>"
		}
	}
	catalog, err := json.Marshal(words.Messages, json.Deterministic(true))
	if err != nil {
		return screenDocument{}, err
	}
	sum := sha256.Sum256(slices.Concat([]byte(p.rendererBundle.ScreenDocument), []byte(colors), catalog))
	words.Build = hex.EncodeToString(sum[:8])
	encoded, err := json.Marshal(words, json.Deterministic(true), jsontext.EscapeForHTML(true))
	if err != nil {
		return screenDocument{}, err
	}
	html := strings.Replace(p.rendererBundle.ScreenDocument, documentWords, `<script type="application/json">`+string(encoded)+"</script>"+colors, 1)
	built, _ := p.screenDocuments.built.LoadOrStore(locale, screenDocument{html, words.Build, locale})

	return built.(screenDocument), nil
}

// ShowsScreens reports whether a client that draws gets the panel's screens.
func (s *mcpServer) ShowsScreens() bool {
	return !s.panel.ai.mcp.WithoutScreens && s.panel.rendererBundle.ScreenDocument != ""
}

// Document is the one at uri, in its locale, or in the caller's. One of an earlier build is gone, so its address gives
// today's.
func (s *mcpServer) Document(uri string) (*mcpwire.Document, error) {
	return guarded(s, func() (*mcpwire.Document, error) {
		if uri != "" && !strings.HasPrefix(uri, documentRoot) || !s.ShowsScreens() {
			return nil, nil
		}
		locale := i18n.Locale(s.request)
		if offered, ok := s.panel.languages.offeredLocale(path.Base(uri)); ok {
			locale = offered
		}
		document, err := s.panel.screenDocument(s.request, locale)

		return &mcpwire.Document{
			URI: document.uri(), Name: "screen", Title: "Screen", Description: "Draws the card that show-screen answers.", HTML: document.html,
		}, err
	})
}

// withScreens adds show-screen to definitions for a caller that reads the records of a resource.
func (s *mcpServer) withScreens(definitions []toolDefinition) ([]toolDefinition, error) {
	slugs, err := s.toolbox().readable(s.request)
	if err != nil || len(slugs) == 0 {
		return definitions, err
	}
	document, err := s.panel.screenDocument(s.request, i18n.Locale(s.request))

	return append(definitions, toolDefinition{
		Name: showScreen, Title: "Show a screen", Description: showCardDescription, Input: cardInput(slugs),
		ReadOnly: true, Idempotent: true, Document: document.uri(),
	}), err
}

// readable are the slugs of the resources whose records the caller lists or reads.
func (b *toolbox) readable(r *web.Request) ([]string, error) {
	var slugs []string
	for _, res := range b.panel.reachable(r) {
		for _, kind := range []bind.OperationKind{bind.OperationList, bind.OperationRead} {
			reads, err := b.can(r, res, kind, "")
			if err != nil {
				return nil, err
			}
			if reads && !slices.Contains(slugs, res.labels.Slug) {
				slugs = append(slugs, res.labels.Slug)
			}
		}
	}

	return slugs, nil
}

// cardInput is what show-screen takes from a client that draws a card, a part of what the assistant's takes.
func cardInput(slugs []string) toolSchema {
	input := screenInput(nil)
	parts := input["properties"].(toolSchema)["parts"].(toolSchema)
	parts["maxItems"] = cardParts
	part := parts["items"].(toolSchema)["properties"].(toolSchema)
	for _, name := range []string{"width", "chart", "aggregate", "column", "date", "interval", "last", "by", "text"} {
		delete(part, name)
	}
	resource := toolSchema{"type": "string", "enum": slugs}
	part["type"] = toolSchema{"enum": []schema.ScreenPartKind{schema.ScreenPartKindTable, schema.ScreenPartKindStats, schema.ScreenPartKindRecord}}
	part["resource"] = resource
	part["per_page"] = toolSchema{"type": "integer", "minimum": 1, "maximum": cardRows}
	part["stats"].(toolSchema)["items"].(toolSchema)["properties"].(toolSchema)["resource"] = resource

	return input
}

// cardAnswer is what the model reads of a card.
type cardAnswer struct {
	Title string     `json:"title"`
	Parts []cardPart `json:"parts"`
}

type cardPart struct {
	Path    string                `json:"path"`
	Type    schema.ScreenPartKind `json:"type,omitzero"`
	Error   string                `json:"error,omitzero"`
	Figures []screenFigure        `json:"figures,omitzero"`
	// NotDrawn are the columns that the table was asked for and a card has no code to draw.
	NotDrawn []string  `json:"notDrawn,omitempty"`
	Records  []cardRow `json:"records,omitzero"`
	Record   *cardRow  `json:"record,omitzero"`
}

type cardRow struct {
	Resource   string                `json:"resource,omitzero"`
	Key        string                `json:"key"`
	Title      *string               `json:"title,omitzero"`
	Attributes schema.ResourceRecord `json:"attributes"`
}

func (s *mcpServer) showScreen(r *web.Request, arguments jsontext.Value) (mcpwire.Result, error) {
	settings := s.panel.ai.mcp
	if err := s.panel.countCall(r, s.caller, false, settings.RateLimit, settings.WriteRateLimit, "halogen.mcp"); err != nil {
		return mcpwire.Result{}, err
	}
	result, err := s.card(r, arguments)
	s.toolbox().tell(r, showScreen, nil, outcomeOf(r, err), recordsIn(result.Structured))

	return result, err
}

func (s *mcpServer) card(r *web.Request, arguments jsontext.Value) (mcpwire.Result, error) {
	var screen schema.Screen
	if err := json.Unmarshal(arguments, &screen); err != nil {
		return mcpwire.Result{}, invalidArguments(err.Error())
	}
	resolved, faults := s.toolbox().resolveCard(r, screen)
	if len(faults) > 0 {
		return mcpwire.Result{}, screenRefusal(faults)
	}
	panelURL := originOfURL(s.panel.rootURL(r)) + s.panel.base(r)
	document, err := s.panel.screenDocument(r, i18n.Locale(r))
	if err != nil {
		return mcpwire.Result{}, err
	}
	card := schema.McpScreen{
		V: document.build, ReadAt: time.Now().UTC().Format(time.RFC3339), Data: map[string]schema.ScreenPartData{},
		Panel: schema.McpScreenPanel{
			BrandName: s.panel.brandName, URL: panelURL, Locale: i18n.Locale(r), FormattingLocale: i18n.FormattingLocale(r), Timezone: i18n.Timezone(r).String(),
		},
		Screen: schema.ScreenView{Title: screen.Title, Description: screen.Description},
	}
	answer := cardAnswer{Title: screen.Title}
	for i, part := range resolved {
		card.Screen.Parts = append(card.Screen.Parts, part.view)
		if card.Screen.URL == nil && part.page != "" {
			card.Screen.URL = &part.page
		} else if card.Screen.URL == nil {
			card.Screen.URL = part.view.ListURL
		}
		data, err := part.data(r)
		if err != nil {
			return mcpwire.Result{}, err
		}
		var asked []string
		if table := screen.Parts[i].Table; table != nil {
			asked = table.Columns
		}
		told, err := toldOf(fmt.Sprintf("parts[%d]", i), part.view.Type, asked, data)
		if err != nil {
			return mcpwire.Result{}, err
		}
		card.Data[*part.view.DataURL] = data
		answer.Parts = append(answer.Parts, told)
	}
	if card.Screen.URL == nil {
		card.Screen.URL = &panelURL
	}

	return s.fitted(r, card, answer)
}

// fitted is the answer without the parts that would make it too long, the last ones first.
func (s *mcpServer) fitted(r *web.Request, card schema.McpScreen, answer cardAnswer) (mcpwire.Result, error) {
	for last := len(answer.Parts) - 1; ; last-- {
		reply, err := answered("what the card shows", answer)
		if err != nil {
			return mcpwire.Result{}, err
		}
		result := resultOf(reply)
		drawn, err := json.Marshal(card, json.Deterministic(true))
		if err != nil {
			return mcpwire.Result{}, err
		}
		result.Meta = map[string]any{screenMeta: card}
		// The client gets the text as JSON, whose quotes are escaped.
		text, err := json.Marshal(result.Text)
		if err != nil {
			return mcpwire.Result{}, err
		}
		if last < 0 || utf8.RuneCount(text)+utf8.RuneCount(result.Structured)+utf8.RuneCount(drawn) <= longestCard {
			return result, nil
		}
		part := &card.Screen.Parts[last]
		delete(card.Data, *part.DataURL)
		*part = schema.ScreenPartView{Type: schema.ScreenPartKindNotice, Text: new(s.panel.trans(r, "screens.part.too_large", nil))}
		answer.Parts[last] = cardPart{Path: answer.Parts[last].Path, Error: "Too large for a card: ask for fewer columns or records."}
	}
}

// toldOf is what the model reads of a part's data: a stat's value, a table's count and records, with the columns of
// asked that it leaves out, or a record.
func toldOf(at string, kind schema.ScreenPartKind, asked []string, data schema.ScreenPartData) (cardPart, error) {
	told := cardPart{Path: at, Type: kind}
	switch {
	case data.Stats != nil:
		stats, err := shown(at, kind, data)
		told.Figures = stats.Figures
		return told, err
	case data.Table != nil:
		table := data.Table.Table
		if page := table.Records.Paginator; page != nil {
			count, err := json.Marshal(page.Total)
			if err != nil {
				return told, err
			}
			told.Figures = []screenFigure{{Label: table.Resource.PluralModelLabel, Value: count}}
		}
		labels, err := labelsIn(table.Resource.Table.Columns, "labels")
		if err != nil {
			return told, err
		}
		names := map[string]bool{}
		for _, column := range table.Resource.Table.Columns {
			name, _, err := namedProps(column.Props)
			if err != nil {
				return told, err
			}
			names[name] = true
		}
		told.NotDrawn = slices.DeleteFunc(slices.Clone(asked), func(name string) bool { return names[name] })
		told.Records = []cardRow{}
		for _, row := range recordRows(table.Records) {
			told.Records = append(told.Records, cardRow{Key: queryText(row[table.Resource.RecordRouteKeyName])})
			values := maps.Clone(row)
			maps.DeleteFunc(values, func(name string, _ jsontext.Value) bool { return !names[name] })
			if told.Records[len(told.Records)-1].Attributes, err = labels.attributes(values); err != nil {
				return told, err
			}
		}
	case data.Record != nil:
		view := data.Record.Record
		labels, err := labelsIn(view.Resource.Infolist, "labels")
		if err != nil {
			return told, err
		}
		values := maps.Clone(view.Record)
		maps.DeleteFunc(values, func(name string, _ jsontext.Value) bool { return strings.HasPrefix(name, "$") })
		row := cardRow{Resource: view.Resource.Slug, Key: queryText(view.Record[view.Resource.RecordRouteKeyName])}
		if title, ok := textIn(view.Record[schema.RecordTitle]); ok {
			row.Title = &title
		}
		if row.Attributes, err = labels.attributes(values); err != nil {
			return told, err
		}
		told.Record = &row
	default:
		return told, errors.New("a card draws no such part")
	}

	return told, nil
}
