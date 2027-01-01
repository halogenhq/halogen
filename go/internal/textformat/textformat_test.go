package textformat

import (
	"encoding/json/v2"
	"reflect"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

type cell struct{ formatter Formatter[*cell] }

func newCell() *cell {
	c := &cell{}
	Init(&c.formatter, c)

	return c
}

func bound(t *testing.T, c *cell, shown reflect.Type) schema.TextFormat {
	t.Helper()
	format, _, err := Bind(&c.formatter, shown, false, "the cell")
	if err != nil {
		t.Fatal(err)
	}

	return format
}

func TestEachSetterWritesItsMemberOfTheFormat(t *testing.T) {
	text := reflect.TypeFor[string]()
	moment := reflect.TypeFor[*time.Time]()
	list := reflect.TypeFor[db.JSON[[]string]]()
	tests := map[string]struct {
		set   func(f *Formatter[*cell])
		shown reflect.Type
		want  string
	}{
		"Badge":                 {func(f *Formatter[*cell]) { f.Badge() }, text, `{"badge":true}`},
		"Color":                 {func(f *Formatter[*cell]) { f.Color(schema.ColorPrimary) }, text, `{"color":"primary"}`},
		"Colors":                {func(f *Formatter[*cell]) { f.Colors(schema.ValueColor{Value: []byte(`"a"`), Color: schema.ColorGray}) }, text, `{"colors":[{"color":"gray","value":"a"}]}`},
		"Labels":                {func(f *Formatter[*cell]) { f.Labels(i18n.ValueLabel{Value: []byte(`"a"`), Label: i18n.LabelOf("A")}) }, text, `{"labels":[{"label":"A","value":"a"}]}`},
		"Icon":                  {func(f *Formatter[*cell]) { f.Icon("link") }, text, `{"icon":"link"}`},
		"Copyable":              {func(f *Formatter[*cell]) { f.Copyable() }, text, `{"copyable":true}`},
		"Date":                  {func(f *Formatter[*cell]) { f.Date() }, moment, `{"format":"date"}`},
		"DateTime":              {func(f *Formatter[*cell]) { f.DateTime() }, moment, `{"format":"dateTime"}`},
		"Time":                  {func(f *Formatter[*cell]) { f.Time() }, moment, `{"format":"time"}`},
		"Since":                 {func(f *Formatter[*cell]) { f.Since() }, moment, `{"format":"since"}`},
		"DateStyle":             {func(f *Formatter[*cell]) { f.DateStyle(schema.DateStyleLong) }, moment, `{"dateStyle":"long"}`},
		"TimeStyle":             {func(f *Formatter[*cell]) { f.TimeStyle(schema.DateStyleShort) }, moment, `{"timeStyle":"short"}`},
		"DateTooltip":           {func(f *Formatter[*cell]) { f.DateTooltip() }, moment, `{"dateTooltip":"date"}`},
		"DateTimeTooltip":       {func(f *Formatter[*cell]) { f.DateTimeTooltip() }, moment, `{"dateTooltip":"dateTime"}`},
		"TimeTooltip":           {func(f *Formatter[*cell]) { f.TimeTooltip() }, moment, `{"dateTooltip":"time"}`},
		"SinceTooltip":          {func(f *Formatter[*cell]) { f.SinceTooltip() }, moment, `{"dateTooltip":"since"}`},
		"Timezone":              {func(f *Formatter[*cell]) { f.Timezone("Asia/Ho_Chi_Minh") }, moment, `{"timezone":"Asia/Ho_Chi_Minh"}`},
		"Numeric":               {func(f *Formatter[*cell]) { f.Numeric(2) }, text, `{"numeric":{"decimalPlaces":2}}`},
		"Money":                 {func(f *Formatter[*cell]) { f.Money("usd") }, text, `{"numeric":{"currency":"USD"}}`},
		"Locale":                {func(f *Formatter[*cell]) { f.Locale("vi-VN") }, text, `{"numeric":{"locale":"vi-VN"}}`},
		"Prefix":                {func(f *Formatter[*cell]) { f.Prefix("#") }, text, `{"prefix":"#"}`},
		"Suffix":                {func(f *Formatter[*cell]) { f.Suffix(" min") }, text, `{"suffix":" min"}`},
		"List":                  {func(f *Formatter[*cell]) { f.List() }, list, `{"list":true}`},
		"Avatar":                {func(f *Formatter[*cell]) { f.Avatar() }, text, `{"avatar":true}`},
		"Bulleted":              {func(f *Formatter[*cell]) { f.Bulleted() }, list, `{"bulleted":true}`},
		"LimitList":             {func(f *Formatter[*cell]) { f.LimitList(3) }, list, `{"limitList":3}`},
		"ExpandableLimitedList": {func(f *Formatter[*cell]) { f.ExpandableLimitedList() }, list, `{"expandableLimitedList":true}`},
		"Separator":             {func(f *Formatter[*cell]) { f.Separator(",") }, text, `{"separator":","}`},
		"Limit":                 {func(f *Formatter[*cell]) { f.Limit(80) }, text, `{"limit":80}`},
		"Words":                 {func(f *Formatter[*cell]) { f.Words(12) }, text, `{"words":12}`},
		"LineClamp":             {func(f *Formatter[*cell]) { f.LineClamp(2) }, text, `{"lineClamp":2}`},
		"Markdown":              {func(f *Formatter[*cell]) { f.Markdown() }, text, `{"html":true}`},
		"HTML":                  {func(f *Formatter[*cell]) { f.HTML() }, text, `{"html":true}`},
		"Size":                  {func(f *Formatter[*cell]) { f.Size(schema.TextSizeLG) }, text, `{"size":"lg"}`},
		"Weight":                {func(f *Formatter[*cell]) { f.Weight(schema.FontWeightBold) }, text, `{"weight":"bold"}`},
		"FontFamily":            {func(f *Formatter[*cell]) { f.FontFamily(schema.FontFamilyMono) }, text, `{"fontFamily":"mono"}`},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			c := newCell()
			test.set(&c.formatter)
			encoded, err := json.Marshal(bound(t, c, test.shown), json.Deterministic(true))
			if err != nil {
				t.Fatal(err)
			}
			if string(encoded) != test.want {
				t.Errorf("the format is %s, want %s", encoded, test.want)
			}
		})
	}
}

func TestEachSetterReturnsWhatEmbedsTheFormatter(t *testing.T) {
	c := newCell()
	if c.formatter.Badge().formatter.Copyable() != c {
		t.Error("a setter returns another value than the one that embeds the formatter")
	}
}

func TestTheMarkdownAndHTMLRenderTheTextOnTheServer(t *testing.T) {
	c := newCell()
	c.formatter.Markdown()
	_, render, err := Bind(&c.formatter, reflect.TypeFor[string](), false, "the cell")
	if err != nil || render == nil {
		t.Fatalf("Markdown binds no renderer: %v", err)
	}
	if got := render("**bold** <script>alert(1)</script>"); !strings.Contains(got, "<strong>bold</strong>") || strings.Contains(got, "<script>") {
		t.Errorf("Markdown renders %q", got)
	}
	plain := newCell()
	if _, render, _ := Bind(&plain.formatter, reflect.TypeFor[string](), false, "the cell"); render != nil {
		t.Error("a text that is neither Markdown nor HTML has a renderer")
	}
}

func TestAFormatRefusesAValueThatItCantShow(t *testing.T) {
	text := reflect.TypeFor[string]()
	tests := map[string]struct {
		set   func(f *Formatter[*cell])
		shown reflect.Type
		want  string
	}{
		"no visible lines": {func(f *Formatter[*cell]) { f.LineClamp(0) }, text, "the cell's LineClamp needs 1 to 255 lines, got 0"},
		"too many lines":   {func(f *Formatter[*cell]) { f.LineClamp(256) }, text, "the cell's LineClamp needs 1 to 255 lines, got 256"},
		"no characters":    {func(f *Formatter[*cell]) { f.Limit(0) }, text, "the cell's Limit needs at least 1 character, got 0"},
		"no words":         {func(f *Formatter[*cell]) { f.Words(-1) }, text, "the cell's Words needs at least 1 word, got -1"},
		"no items":         {func(f *Formatter[*cell]) { f.LimitList(0) }, reflect.TypeFor[[]string](), "the cell's LimitList needs at least 1 item, got 0"},
		"a currency":       {func(f *Formatter[*cell]) { f.Money("dollars") }, text, `the cell's currency: "dollars" isn't an ISO 4217 currency code`},
		"a locale":         {func(f *Formatter[*cell]) { f.Locale("en_US_US") }, text, `the cell's locale: "en_US_US" isn't a BCP 47 language tag`},
		"a date of text":   {func(f *Formatter[*cell]) { f.Date() }, text, "the cell, whose type is string, shows a date, which only a time.Time or a date.Date column holds"},
		"a date style of text": {
			func(f *Formatter[*cell]) { f.DateTimeTooltip() }, text, "the cell's date styles and tooltips are a date's",
		},
		"bullets of text": {
			func(f *Formatter[*cell]) { f.Bulleted() }, text, "the cell, whose type is string, holds no list, which Bulleted and ExpandableLimitedList show",
		},
		"Markdown of a number": {
			func(f *Formatter[*cell]) { f.Markdown() }, reflect.TypeFor[int](), "the cell, whose type is int, holds no text, which Markdown, HTML, Words and Separator show",
		},
		"words of a number": {
			func(f *Formatter[*cell]) { f.Words(3) }, reflect.TypeFor[int](), "holds no text",
		},
		"a country's name of a number": {
			func(f *Formatter[*cell]) { f.CountryName() }, reflect.TypeFor[int](), "the cell, whose type is int, holds no code, which TimeZoneName, CountryName, CurrencyName and LanguageName show the name of",
		},
		"a phone number of a number": {
			func(f *Formatter[*cell]) { f.Phone(schema.PhoneFormatNational) }, reflect.TypeFor[int](), "the cell, whose type is int, holds no phone number, which Phone shows",
		},
		"a date's time of day": {
			func(f *Formatter[*cell]) { f.Time() }, reflect.TypeFor[date.Date](), "the cell holds a date, which has no time of day that Time and TimeStyle show: show it with Date",
		},
		"a date's time style": {
			func(f *Formatter[*cell]) { f.DateTime().formatter.TimeStyle(schema.DateStyleMedium) }, reflect.TypeFor[*date.Date](), "which has no time of day",
		},
		"a date style of a time of day": {
			func(f *Formatter[*cell]) { f.Time().formatter.DateStyle(schema.DateStyleLong) }, text, "the cell's date styles and tooltips are a date's",
		},
		"a time zone of a date": {
			func(f *Formatter[*cell]) { f.Timezone("Asia/Ho_Chi_Minh") }, reflect.TypeFor[*date.Date](), "the cell holds a date, which no time zone shifts: drop Timezone",
		},
		"a time zone of text": {
			func(f *Formatter[*cell]) { f.Timezone("Asia/Ho_Chi_Minh") }, text, "the cell, whose type is string, shows a time in a time zone, which only a time.Time column holds",
		},
		"a time zone that isn't one": {
			func(f *Formatter[*cell]) { f.Timezone("Mars/Olympus") }, reflect.TypeFor[time.Time](), `the cell's time zone: "Mars/Olympus" isn't a time zone of the IANA database`,
		},
		"no time zone": {
			func(f *Formatter[*cell]) { f.Timezone("") }, reflect.TypeFor[time.Time](), `the cell's time zone: "" isn't a time zone of the IANA database`,
		},
		"a color of a value that isn't JSON": {
			func(f *Formatter[*cell]) { f.Colors(schema.ValueColor{Color: schema.ColorGray}) }, text, "the cell maps a value that isn't text, a number or a boolean",
		},
		"a label of a value that isn't JSON": {
			func(f *Formatter[*cell]) { f.Labels(i18n.ValueLabel{Label: i18n.LabelOf("None")}) }, text, "the cell maps a value that isn't text, a number or a boolean",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			c := newCell()
			test.set(&c.formatter)
			_, _, err := Bind(&c.formatter, test.shown, false, "the cell")
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the problem is %v, which doesn't say %q", err, test.want)
			}
		})
	}
}

func TestAComputedValueSkipsTheChecksOfItsType(t *testing.T) {
	c := newCell()
	c.formatter.Date().formatter.Bulleted().formatter.Markdown().formatter.Timezone("Asia/Ho_Chi_Minh")
	if _, _, err := Bind(&c.formatter, nil, true, "the cell"); err != nil {
		t.Errorf("a computed value's format fails to bind: %v", err)
	}
	wrong := newCell()
	wrong.formatter.Timezone("Mars/Olympus").formatter.LineClamp(0)
	_, _, err := Bind(&wrong.formatter, nil, true, "the cell")
	for _, want := range []string{"Mars/Olympus", "LineClamp"} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("a computed value's problem %v doesn't say %q", err, want)
		}
	}
}

func TestATimeOfDayIsTextThatTimeShows(t *testing.T) {
	for _, shown := range []reflect.Type{reflect.TypeFor[string](), reflect.TypeFor[*string]()} {
		c := newCell()
		c.formatter.Time().formatter.TimeStyle(schema.DateStyleMedium)
		if format := bound(t, c, shown); format.Format != schema.DateFormatTime || format.TimeStyle != schema.DateStyleMedium {
			t.Errorf("a %s's time of day is %+v", shown, format)
		}
	}
}

func TestAMomentOfAnyFormIsADate(t *testing.T) {
	for _, shown := range []reflect.Type{reflect.TypeFor[time.Time](), reflect.TypeFor[*time.Time](), reflect.TypeFor[date.Date](), reflect.TypeFor[*date.Date]()} {
		c := newCell()
		c.formatter.Date()
		if _, _, err := Bind(&c.formatter, shown, false, "the cell"); err != nil {
			t.Errorf("a %s refuses a date: %v", shown, err)
		}
	}
}
