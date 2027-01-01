package barcodes

import (
	"cmp"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/lang"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

const (
	// mostRecords is how many records one run of the action takes.
	mostRecords = 1000
	// mostLabels is how many labels the browser draws at most.
	mostLabels = 2000
)

// LabelSize is a sheet of labels, in millimetres. [Roll] makes one of a roll.
type LabelSize struct {
	// Name is what the user chooses it by.
	Name string `json:"name"`
	// PaperWidth and PaperHeight are the sheet's, A4 unless set.
	PaperWidth  float64 `json:"paperWidth"`
	PaperHeight float64 `json:"paperHeight"`
	Columns     int     `json:"columns"`
	Rows        int     `json:"rows"`
	// Width and Height are a label's.
	Width  float64 `json:"width"`
	Height float64 `json:"height"`
	// Top and Left are from the edges of the sheet to the first label.
	Top  float64 `json:"top"`
	Left float64 `json:"left"`
	// ColumnGap is between two labels side by side, and RowGap between two
	// one under the other.
	ColumnGap float64 `json:"columnGap"`
	RowGap    float64 `json:"rowGap"`
}

var (
	// AveryL7160 is 21 labels of 63.5 by 38.1 mm on A4.
	AveryL7160 = LabelSize{Name: "Avery L7160", Columns: 3, Rows: 7, Width: 63.5, Height: 38.1, Top: 15.15, Left: 7.21, ColumnGap: 2.54}
	// Avery5160 is 30 labels of 2⅝ by 1 inch on US Letter.
	Avery5160 = LabelSize{Name: "Avery 5160", PaperWidth: 215.9, PaperHeight: 279.4, Columns: 3, Rows: 10, Width: 66.8, Height: 25.4, Top: 12.7, Left: 4.76, ColumnGap: 3.05}
)

// Roll returns a roll of labels of a width and a height in millimetres, each
// a page of its own.
func Roll(width, height float64) LabelSize {
	return LabelSize{Name: fmt.Sprintf("%v × %v mm", width, height), PaperWidth: width, PaperHeight: height, Columns: 1, Rows: 1, Width: width, Height: height}
}

func (s LabelSize) onPaper() LabelSize {
	s.PaperWidth, s.PaperHeight = cmp.Or(s.PaperWidth, 210), cmp.Or(s.PaperHeight, 297)

	return s
}

func (s LabelSize) problem() error {
	if min(s.PaperWidth, s.PaperHeight, s.Width, s.Height) <= 0 || min(s.Columns, s.Rows) < 1 || min(s.Top, s.Left, s.ColumnGap, s.RowGap) < 0 {
		return fmt.Errorf("barcodes: the label size %q needs a label and a paper of some size, a column and a row, and no negative distance", s.Name)
	}
	// A tenth of a millimetre for the rounding of a template's inches.
	across := s.Left + float64(s.Columns)*s.Width + float64(s.Columns-1)*s.ColumnGap
	down := s.Top + float64(s.Rows)*s.Height + float64(s.Rows-1)*s.RowGap
	if across > s.PaperWidth+0.1 || down > s.PaperHeight+0.1 {
		return fmt.Errorf("barcodes: the labels of the size %q don't fit on its paper of %v by %v mm", s.Name, s.PaperWidth, s.PaperHeight)
	}

	return nil
}

// Labels is what [NewPrintLabels] puts on the label of a record of an M, and
// the papers that it offers.
type Labels[M any] struct {
	name    string
	label   string
	barcode *Barcode[M]
	text    func(record *M) string
	copies  func(record *M) int
	sizes   []LabelSize
}

// NewLabels returns labels that hold barcode, on [AveryL7160] or [Avery5160].
func NewLabels[M any](barcode *Barcode[M]) *Labels[M] {
	return (&Labels[M]{name: "print-labels", label: "Print labels", barcode: barcode}).Sizes(AveryL7160, Avery5160)
}

// Name sets the ID of the action that prints the labels, "print-labels"
// unless set. A table that prints two kinds of labels needs a name for each.
func (l *Labels[M]) Name(name string) *Labels[M] {
	l.name = name

	return l
}

// Label sets the text of the action's button, "Print labels" unless set.
func (l *Labels[M]) Label(label string) *Labels[M] {
	l.label = label

	return l
}

// TextFunc sets the line above the code, such as the product's name.
func (l *Labels[M]) TextFunc(text func(record *M) string) *Labels[M] {
	l.text = text

	return l
}

// CopiesFunc sets how many labels a record needs, such as one for each unit
// in stock. The page then offers one of each too.
func (l *Labels[M]) CopiesFunc(copies func(record *M) int) *Labels[M] {
	l.copies = copies

	return l
}

// Sizes sets the papers to choose from, the first one at the start. It panics
// without one, or when a size's labels don't fit on its paper.
func (l *Labels[M]) Sizes(sizes ...LabelSize) *Labels[M] {
	if len(sizes) == 0 {
		panic("barcodes: Labels.Sizes needs a size")
	}
	l.sizes = make([]LabelSize, len(sizes))
	for at, size := range sizes {
		l.sizes[at] = size.onPaper()
		if err := l.sizes[at].problem(); err != nil {
			panic(err.Error())
		}
	}

	return l
}

// A record without a code that fits its format has no label.
func (l *Labels[M]) of(ctx context.Context, records []*M) labelsProps {
	props := labelsProps{
		Format: l.barcode.format, HasText: !l.barcode.hides, Labels: []labelContent{},
		HasQuantities: l.copies != nil, Sizes: l.sizes, MostLabels: mostLabels,
	}
	for _, record := range records {
		code := l.barcode.code(record)
		if code == "" || l.barcode.format.problem(ctx, code) != "" {
			props.Skipped++
			continue
		}
		label := labelContent{Code: code, Quantity: 1}
		if l.text != nil {
			if text := strings.TrimSpace(l.text(record)); text != "" {
				label.Text = &text
			}
		}
		if l.copies != nil {
			label.Quantity = max(l.copies(record), 0)
		}
		props.Labels = append(props.Labels, label)
	}

	return props
}

// NewPrintLabels returns a toolbar action that opens the labels of the
// selected records on a page that prints them, for the records that ability
// allows:
//
//	resource.ToolbarActions(barcodes.NewPrintLabels(policies.ViewProduct, barcodes.NewLabels(barcode).
//		TextFunc(func(p *models.Product) string { return p.Name })))
func NewPrintLabels[M any, U auth.Authenticatable](ability func(record *M) auth.Ability[U], labels *Labels[M]) *action.BulkAction[M, U, struct{}] {
	return action.NewBulkCollectionAction(printLabels[M, U]{ability: ability, labels: labels})
}

type printLabels[M any, U auth.Authenticatable] struct {
	ability func(record *M) auth.Ability[U]
	labels  *Labels[M]
}

func (p printLabels[M, U]) Definition(d *action.Definition[M, struct{}]) *action.Definition[M, struct{}] {
	return d.Name(p.labels.name).Label(p.labels.label).PastLabel("Printed labels").Icon(schema.IconPrinter)
}

func (p printLabels[M, U]) Authorize(ctx context.Context, user *U, record *M) error {
	return p.ability(record)(ctx, user)
}

func (p printLabels[M, U]) Handle(ctx context.Context, records []*M, user *U, _ struct{}) (*action.Result, error) {
	if len(records) > mostRecords {
		return action.Danger(lang.Get(ctx, "Choose at most :count records.", "count", mostRecords)), nil
	}
	props := p.labels.of(ctx, records)
	if len(props.Labels) == 0 {
		return action.Danger(lang.Get(ctx, "None of these records has a code that fits.")), nil
	}
	url, err := halogen.PageURL(ctx, labelsPage[U]{})
	if err != nil {
		return nil, err
	}
	token := str.Random(40)
	key, err := keptKey(ctx, user, token)
	if err != nil {
		return nil, err
	}
	if err := cache.Put(ctx, key, props, time.Hour); err != nil {
		return nil, err
	}

	return action.None().Redirect(url + "?labels=" + token), nil
}

// keptKey holds the page's URL, which is the panel's and the tenant's own, and
// the user, so a token of someone else or of another tenant names nothing.
func keptKey[U auth.Authenticatable](ctx context.Context, user *U, token string) (string, error) {
	url, err := halogen.PageURL(ctx, labelsPage[U]{})
	if err != nil {
		return "", err
	}
	parts, err := json.Marshal([]string{url, (*user).AuthIdentifier(), token})
	if err != nil {
		return "", err
	}
	sum := sha256.Sum256(parts)

	return "halogen.barcodes." + hex.EncodeToString(sum[:]), nil
}

// labelsPage shows the sheets of labels that the action leads to, and has the
// search of a scanned code as its handler.
type labelsPage[U auth.Authenticatable] struct{ ability func() auth.Ability[U] }

type labelsQuery struct {
	Labels string `json:"labels"`
}

func (labelsPage[U]) Component() string { return labelsComponent }

func (labelsPage[U]) Slug() string { return "barcodes" }

func (labelsPage[U]) Title(ctx context.Context) string { return lang.Get(ctx, "Print labels") }

func (p labelsPage[U]) Authorize(ctx context.Context, user *U) error {
	if p.ability == nil {
		return nil
	}

	return p.ability()(ctx, user)
}

func (labelsPage[U]) Props(ctx context.Context, user *U, query labelsQuery) (labelsProps, error) {
	key, err := keptKey(ctx, user, query.Labels)
	if err != nil {
		return labelsProps{}, err
	}
	props, ok, err := cache.Get[labelsProps](ctx, key)
	if err != nil {
		return labelsProps{}, err
	}
	if !ok {
		return labelsProps{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	props.Words = labelWordsIn(ctx)

	return props, nil
}

type labelsProps struct {
	Format        Format         `json:"format"`
	HasText       bool           `json:"hasText"`
	Labels        []labelContent `json:"labels"`
	HasQuantities bool           `json:"hasQuantities"`
	Skipped       int            `json:"skipped"`
	Sizes         []LabelSize    `json:"sizes"`
	MostLabels    int            `json:"mostLabels"`
	Words         labelWords     `json:"words"`
}

type labelContent struct {
	Code     string  `json:"code"`
	Text     *string `json:"text"`
	Quantity int     `json:"quantity"`
}

type labelWords struct {
	Paper      string `json:"paper"`
	Copies     string `json:"copies"`
	ByQuantity string `json:"byQuantity"`
	OneOfEach  string `json:"oneOfEach"`
	Start      string `json:"start"`
	Print      string `json:"print"`
	Labels     string `json:"labels"`
	Sheets     string `json:"sheets"`
	TooMany    string `json:"tooMany"`
	Skipped    string `json:"skipped"`
	Scale      string `json:"scale"`
	Preview    string `json:"preview"`
}

func labelWordsIn(ctx context.Context) labelWords {
	return labelWords{
		Paper:      lang.Get(ctx, "Paper"),
		Copies:     lang.Get(ctx, "Copies"),
		ByQuantity: lang.Get(ctx, "By quantity"),
		OneOfEach:  lang.Get(ctx, "One of each"),
		Start:      lang.Get(ctx, "Start at label"),
		Print:      lang.Get(ctx, "Print"),
		Labels:     lang.Get(ctx, ":count label|:count labels"),
		Sheets:     lang.Get(ctx, ":count sheet|:count sheets"),
		TooMany:    lang.Get(ctx, "The browser prints at most :count labels at once. Choose fewer copies or records."),
		Skipped:    lang.Get(ctx, ":count record has no code that fits, so it has no label.|:count records have no code that fits, so they have no labels."),
		Scale:      lang.Get(ctx, "In the print window, choose the same paper and keep the scale at 100%."),
		Preview:    lang.Get(ctx, "Preview of the sheets"),
	}
}
