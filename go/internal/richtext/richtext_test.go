package richtext

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"reflect"
	"strings"
	"testing"
)

type card struct{}

func (card) BlockID() string { return "meetup-card" }

func (card) Config(config jsontext.Value) (jsontext.Value, bool) {
	var values struct {
		MeetupID int64 `json:"meetup_id"`
	}
	if json.Unmarshal(config, &values) != nil {
		return nil, false
	}
	written, err := json.Marshal(values)

	return written, err == nil
}

func (card) Render(context.Context, jsontext.Value) (string, error) { return "", nil }

func TestHTMLKeepsOnlyWhatTheEditorWrites(t *testing.T) {
	for given, want := range map[string]string{
		`<p>Hi<script>alert(1)</script></p><img src="x.png" onerror="alert(1)"><style>p{}</style>`:                    `<p>Hi</p><img src="x.png">`,
		`<h2 style="text-align: center; position: fixed" onclick="x()">Title</h2>`:                                    `<h2 style="text-align:center">Title</h2>`,
		`<p><a href="javascript:alert(1)" target="_top">a</a> <a href="https://halogen.rs" target="_blank">b</a></p>`: `<p><a rel="noopener noreferrer">a</a> <a href="https://halogen.rs" target="_blank" rel="noopener noreferrer">b</a></p>`,
		`<p><strong>a</strong><em>b</em><u>c</u><s>d</s><sub>e</sub><sup>f</sup><code>g</code></p>`:                   `<p><strong>a</strong><em>b</em><u>c</u><s>d</s><sub>e</sub><sup>f</sup><code>g</code></p>`,
		`<iframe src="https://evil.test"></iframe><p data-x="1" class="y">z</p>`:                                      `<p>z</p>`,
		`<table onmouseover="steal()" class="wide"><tbody><tr><th colspan="2" style="background: url(x)">Measure</th></tr><tr><td data-secret="1">p50</td><td><mark data-color="red" style="background: red">18 ms</mark></td></tr></tbody></table>`: `<table><tbody><tr><th colspan="2">Measure</th></tr><tr><td>p50</td><td><mark>18 ms</mark></td></tr></tbody></table>`,
		`<details open ontoggle="steal()"><summary onclick="steal()">Why?</summary><div data-type="detailsContent" data-x="1"><p>Speed.</p></div></details>`:                                                                                         `<details><summary>Why?</summary><div data-type="detailsContent"><p>Speed.</p></div></details>`,
		`<div data-type="grid" data-cols="99"><div data-type="gridColumn"><p>Pros</p></div></div>`:                                                                                                                                                   `<div data-type="grid"><div data-type="gridColumn"><p>Pros</p></div></div>`,
		`<div class="lead other" onmouseover="x()"><p>Lead</p></div>`:                                                                                                                                                                                `<div class="lead"><p>Lead</p></div>`,
		`<div data-type="grid" data-cols="2"><div data-type="evil"><p>2</p></div></div><div data-cols="13"><p>3</p></div>`:                                                                                                                           `<div data-type="grid" data-cols="2"><div><p>2</p></div></div><div><p>3</p></div>`,
		`<p>Tom &amp; Jerry&nbsp;&lt;3 "quoted" it's</p>`:                                                                                                                                                                                            `<p>Tom &amp; Jerry&nbsp;&lt;3 "quoted" it's</p>`,
		`<p>a<br/>b</p><hr>`: `<p>a<br>b</p><hr>`,
	} {
		if got := SanitizeHTML(given, &Rules{}); got != want {
			t.Errorf("%s\n got %s\nwant %s", given, got, want)
		}
	}
}

func TestHTMLNestsItsElementsAsABrowserDoes(t *testing.T) {
	for given, want := range map[string]string{
		`</div></div><p>out</p>`:          `<p>out</p>`,
		`<div><p>a</p></div></div>b`:      `<div><p>a</p></div>b`,
		`<p><strong>a`:                    `<p><strong>a</strong></p>`,
		`<p><strong><em>a</strong>b</em>`: `<p><strong><em>a</em></strong><em>b</em></p>`,
		`<table><tbody><tr><td>a`:         `<table><tbody><tr><td>a</td></tr></tbody></table>`,
		`<div data-config="{}"><div>gone</div></div></div><p>kept</p>`:                  `<p>kept</p>`,
		strings.Repeat("<div>", 600) + "deep &lt;b&gt;" + strings.Repeat("</div>", 600): `deep &lt;b&gt;`,
	} {
		got := SanitizeHTML(given, nil)
		if got != want {
			t.Errorf("%.80s\n got %.200s\nwant %s", given, got, want)
		}
		if again := SanitizeHTML(got, nil); again != got {
			t.Errorf("%.80s\n got %.200s\n then %.200s", given, got, again)
		}
	}
}

func TestHTMLThatTheEditorWroteComesOutAsItWas(t *testing.T) {
	for _, written := range []string{
		`<p></p>`,
		`<p>a<br></p><hr><p style="text-align:center">b</p>`,
		`<h1>a</h1><blockquote><p>b</p><blockquote><p>c</p></blockquote></blockquote>`,
		`<ul><li><p>a</p><ol start="3"><li><p>b</p></li></ol></li></ul>`,
		"<pre><code>a &lt; b\n\n  c</code></pre>",
		`<p><a href="/a?b=1&amp;c=2" rel="noopener noreferrer"><strong><em><u><s>a</s></u></em></strong></a><sub>b</sub><sup>c</sup></p>`,
		`<p>a<img src="/a.png" alt="A &amp; &quot;B&quot;" width="10" height="20">b</p>`,
		`<table style="min-width:50px"><colgroup><col style="min-width:25px"><col style="width:25px"></colgroup><tbody><tr><th colspan="1" rowspan="1"><p>a</p></th><td colspan="1" rowspan="1" colwidth="25"><p>b</p></td></tr></tbody></table>`,
		`<details><summary>a</summary><div data-type="detailsContent"><p>b</p><details><summary>c</summary><div data-type="detailsContent"><p>d</p></div></details></div></details>`,
		`<div data-type="grid" data-cols="2"><div data-type="gridColumn"><p>a</p></div><div data-type="gridColumn"><p>b</p></div></div><div class="lead"><p>c</p></div>`,
		"<table>\n<thead>\n<tr>\n<th>a</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>b</td>\n</tr>\n</tbody>\n</table>\n",
		`plain &amp; <strong>bold</strong>&nbsp;text`,
	} {
		if got := SanitizeHTML(written, nil); got != written {
			t.Errorf("wrote %s\n  got %s", written, got)
		}
	}
}

func TestHTMLKeepsTheNodesTheRulesDeclare(t *testing.T) {
	rules := &Rules{Colors: []string{"brand"}, Schemes: []string{"ftp"}, Blocks: []Block{card{}}, Mentions: true, MergeTags: []string{"first_name"}}
	for given, want := range map[string]string{
		`<p><span data-color="brand" style="color: light-dark(#0369a1, #7dd3fc); position: fixed">a</span><span data-color="red">b</span><a href="ftp://files.test/a">c</a></p>`: `<p><span data-color="brand" style="color:light-dark(#0369a1, #7dd3fc)">a</span><span>b</span><a href="ftp://files.test/a" rel="noopener noreferrer">c</a></p>`,
		`<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:7,&quot;x&quot;:1}"></div>`:                                                      `<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:7}"></div>`,
		`<div data-type="customBlock" data-id="poll" data-config="{}"><p>gone</p></div><p>kept</p>`:                                                                              `<p>kept</p>`,
		`<div data-config="{}"><p>gone</p></div>`: ``,
		`<p><span data-type="mention" data-id="1" data-label="Ann" data-mention-suggestion-char="@" onclick="x()">@Ann</span></p>`:                          `<p><span data-type="mention" data-id="1" data-label="Ann" data-mention-suggestion-char="@">@Ann</span></p>`,
		`<p><span data-type="mergeTag" data-id="first_name">{{ First name }}</span><span data-type="mergeTag" data-id="password">{{ password }}</span></p>`: `<p><span data-type="mergeTag" data-id="first_name">{{ First name }}</span><span>{{ password }}</span></p>`,
	} {
		if got := SanitizeHTML(given, rules); got != want {
			t.Errorf("%s\n got %s\nwant %s", given, got, want)
		}
	}
	plain := `<p><span data-type="mention" data-id="1" data-label="Ann">@Ann</span><span data-type="mergeTag" data-id="first_name">x</span></p><div data-type="customBlock" data-id="meetup-card" data-config="{}"></div>`
	if got, want := SanitizeHTML(plain, &Rules{}), `<p><span>@Ann</span><span>x</span></p>`; got != want {
		t.Errorf("undeclared nodes\n got %s\nwant %s", got, want)
	}
}

func TestAnImageKeepsItsCaptionAndNothingHostileInIt(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/rich-text-captions.json")
	if err != nil {
		t.Fatal(err)
	}
	var vector struct {
		Cases []struct {
			Name             string         `json:"name"`
			HTML             string         `json:"html"`
			KeptHTML         *string        `json:"keptHtml"`
			DetachedHTML     *string        `json:"detachedHtml"`
			Document         map[string]any `json:"document"`
			KeptDocument     map[string]any `json:"keptDocument"`
			DetachedDocument map[string]any `json:"detachedDocument"`
			Text             *string        `json:"text"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vector); err != nil {
		t.Fatal(err)
	}
	for _, test := range vector.Cases {
		t.Run(test.Name, func(t *testing.T) {
			kept := SanitizeHTML(test.HTML, nil)
			if want := cmp.Or(test.KeptHTML, &test.HTML); kept != *want {
				t.Errorf("HTML\n got %s\nwant %s", kept, *want)
			}
			if test.DetachedHTML != nil {
				if got := Detach(FormatHTML, kept, ""); got != *test.DetachedHTML {
					t.Errorf("HTML without its files\n got %s\nwant %s", got, *test.DetachedHTML)
				}
			}
			if test.Text != nil {
				if got := Text(test.HTML); got != *test.Text {
					t.Errorf("text\n got %q\nwant %q", got, *test.Text)
				}
			}
			if test.Document == nil {
				return
			}
			want := test.KeptDocument
			if want == nil {
				want = test.Document
			}
			document := SanitizeDocument(test.Document, defaultRules)
			if !reflect.DeepEqual(document, want) {
				t.Errorf("document\n got %v\nwant %v", document, want)
			}
			if test.DetachedDocument != nil {
				if got := Detach(FormatDocument, document, ""); !reflect.DeepEqual(got, any(test.DetachedDocument)) {
					t.Errorf("document without its files\n got %v\nwant %v", got, test.DetachedDocument)
				}
			}
		})
	}
}

func TestAnExtensionThatDeclaresAFigureKeepsItsAttributes(t *testing.T) {
	rules := &Rules{Extensions: []Extension{{
		Elements: map[string][]string{"figure": {"data-width"}},
		Nodes:    map[string][]string{"figure": {"width"}},
	}}}
	content := `<figure data-width="full"><img src="/a.png"></figure>`
	if got := SanitizeHTML(content, rules); got != content {
		t.Errorf("HTML: %s", got)
	}
	document := map[string]any{"type": "doc", "content": []any{
		map[string]any{"type": "figure", "attrs": map[string]any{"width": "full"}},
	}}
	if got := SanitizeDocument(document, rules); !reflect.DeepEqual(got, document) {
		t.Errorf("document: %v", got)
	}
}

func TestTheLengthOfContentIsThatOfItsText(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/rich-text-lengths.json")
	if err != nil {
		t.Fatal(err)
	}
	var vector struct {
		Cases []struct {
			Name     string         `json:"name"`
			HTML     string         `json:"html"`
			Document map[string]any `json:"document"`
			Length   int            `json:"length"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vector); err != nil {
		t.Fatal(err)
	}
	rules := &Rules{Mentions: true, MergeTags: []string{"first_name"}}
	for _, test := range vector.Cases {
		if got := HTMLLength(SanitizeHTML(test.HTML, rules)); got != test.Length {
			t.Errorf("%s has %d characters in HTML, not %d", test.Name, got, test.Length)
		}
		if test.Document == nil {
			continue
		}
		if got := DocumentLength(SanitizeDocument(test.Document, rules)); got != test.Length {
			t.Errorf("%s has %d characters in JSON, not %d", test.Name, got, test.Length)
		}
	}
}

func TestAnEmptyEditorIsBlank(t *testing.T) {
	rules := &Rules{Blocks: []Block{card{}}}
	for content, blank := range map[string]bool{
		"<p></p>":                           true,
		"<p> &nbsp; </p><script>x</script>": true,
		`<p><img data-id="a.png"></p>`:      false,
		"<hr>":                              false,
		"<p>x</p>":                          false,
		`<div data-type="customBlock" data-id="meetup-card" data-config="{}"></div>`: false,
		`<div data-type="customBlock" data-id="poll" data-config="{}"></div>`:        true,
	} {
		if got := IsBlankHTML(SanitizeHTML(content, rules)); got != blank {
			t.Errorf("%s is blank: %v", content, got)
		}
	}
}

func TestALinkProtocolThatRunsScriptIsRefused(t *testing.T) {
	for _, scheme := range []string{"javascript", "vbscript", "data", "blob", "file", "Ftp", "1x", ""} {
		if CheckLinkProtocol(scheme) == nil {
			t.Errorf("%q is taken", scheme)
		}
	}
	for _, scheme := range []string{"ftp", "webcal", "git+ssh"} {
		if err := CheckLinkProtocol(scheme); err != nil {
			t.Error(err)
		}
	}
}

func TestADocumentKeepsOnlyWhatTheEditorWrites(t *testing.T) {
	var document map[string]any
	if err := json.Unmarshal([]byte(`{"type":"doc","content":[
		{"type":"heading","attrs":{"level":2,"textAlign":"center","onclick":"x"},"content":[{"type":"text","text":"Hi","marks":[{"type":"bold"},{"type":"link","attrs":{"href":"javascript:x"}},{"type":"link","attrs":{"href":"webcal://x.test/a","target":"_blank","rel":"x"}}]}]},
		{"type":"script","content":[{"type":"text","text":"x"}]},
		{"type":"paragraph","content":[{"type":"mergeTag","attrs":{"id":"password"}},{"type":"text","text":""}]}
	]}`), &document); err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(SanitizeDocument(document, &Rules{Schemes: []string{"webcal"}}), json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	want := `{"content":[{"attrs":{"level":2,"textAlign":"center"},"content":[{"marks":[{"type":"bold"},{"attrs":{"href":"webcal://x.test/a","target":"_blank"},"type":"link"}],"text":"Hi","type":"text"}],"type":"heading"},{"type":"paragraph"}],"type":"doc"}`
	if string(got) != want {
		t.Errorf("got %s\nwant %s", got, want)
	}
	if !IsBlankDocument(map[string]any{"type": "doc", "content": []any{map[string]any{"type": "paragraph"}}}) {
		t.Error("an empty paragraph shows something")
	}
	if got := SanitizeDocument(map[string]any{"type": "paragraph"}, &Rules{}); len(got["content"].([]any)) != 0 {
		t.Errorf("a node that isn't a document is %v", got)
	}
}

func TestAnExtensionsElementsNodesAndMarksStayInTheContent(t *testing.T) {
	callouts := Extension{
		Name:     "callouts",
		Elements: map[string][]string{"aside": {"data-tone"}},
		Nodes:    map[string][]string{"callout": {"tone"}},
		Marks:    map[string][]string{"spoiler": {"reveal"}},
	}
	rules := &Rules{Extensions: []Extension{callouts}}

	html := SanitizeHTML(`<aside data-tone="warning" onclick="steal()">Mind the gap</aside><marquee>gone</marquee>`, rules)
	if want := `<aside data-tone="warning">Mind the gap</aside>gone`; html != want {
		t.Errorf("the HTML keeps %q, not %q", html, want)
	}
	if html := SanitizeHTML(`<aside data-tone="warning">Mind the gap</aside>`, nil); strings.Contains(html, "aside") {
		t.Errorf("an editor without the extension keeps %q", html)
	}

	document := SanitizeDocument(map[string]any{"type": "doc", "content": []any{
		map[string]any{"type": "callout", "attrs": map[string]any{"tone": "warning", "onclick": "steal()", "nested": map[string]any{}}, "content": []any{
			map[string]any{"type": "text", "text": "Mind the gap", "marks": []any{map[string]any{"type": "spoiler", "attrs": map[string]any{"reveal": true}}}},
		}},
		map[string]any{"type": "marquee"},
	}}, rules)
	encoded, err := json.Marshal(document, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"content":[{"attrs":{"tone":"warning"},"content":[{"marks":[{"attrs":{"reveal":true},"type":"spoiler"}],"text":"Mind the gap","type":"text"}],"type":"callout"}],"type":"doc"}`; string(encoded) != want {
		t.Errorf("the document keeps %s, not %s", encoded, want)
	}
}
