package barcodes

import (
	"context"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/table"
)

// Barcode is the code of a record of an M, for a form, a list, its page and
// its labels.
type Barcode[M any] struct {
	code func(record *M) string
	// field is nil for a computed code.
	field  func(probe *M) *form.CustomField
	format Format
	label  i18n.Label
	hides  bool
}

// NewBarcode returns the code in the field that field points to:
//
//	barcodes.NewBarcode(func(p *models.Product) **string { return &p.Barcode }).Format(barcodes.EAN13)
func NewBarcode[M any, V Text](field func(record *M) *V) *Barcode[M] {
	return &Barcode[M]{
		code:   func(record *M) string { return textOf(*field(record)) },
		field:  func(probe *M) *form.CustomField { return form.NewCustomField(field(probe), inputComponent) },
		format: Code128,
		label:  i18n.LabelOf("Barcode"),
	}
}

// NewComputedBarcode returns a code that no field holds, such as the address
// that a QR code opens. A record for which code returns "" has none:
//
//	barcodes.NewComputedBarcode(func(p *models.Product) string { return "https://example.com/p/" + p.Slug }).
//		Format(barcodes.QRCode)
func NewComputedBarcode[M any](code func(record *M) string) *Barcode[M] {
	return &Barcode[M]{
		code:   code,
		format: Code128,
		label:  i18n.LabelOf("Barcode"),
	}
}

// Format sets how the code is drawn, [Code128] by default.
func (b *Barcode[M]) Format(format Format) *Barcode[M] {
	b.format = format

	return b
}

// Label names the code, "Barcode" by default.
func (b *Barcode[M]) Label[T i18n.Words](label T) *Barcode[M] {
	b.label = i18n.LabelOf(label)

	return b
}

// WithoutText leaves out the characters under the bars.
func (b *Barcode[M]) WithoutText() *Barcode[M] {
	b.hides = true

	return b
}

// Input returns a text input of the field of probe, which the form's function
// receives. It checks the code against its format, and the Enter of a hand
// scanner goes on to the next input. It panics on a computed code.
func (b *Barcode[M]) Input(probe *M) *form.CustomField {
	if b.field == nil {
		panic("barcodes: no field holds a computed barcode, so it has no input: declare it with NewBarcode")
	}

	return b.field(probe).Label(b.label).PropsFunc(func(ctx context.Context) (any, error) {
		return inputProps{Format: b.format, Camera: cameraLabelsIn(ctx)}, nil
	}).Rules(ValidBarcode(b.format))
}

// Column returns a column named name of the code as a picture.
func (b *Barcode[M]) Column(name string) *table.CustomColumn {
	return table.NewComputedCustomColumn(name, imageComponent, b.shown).Label(b.label).Props(b.drawn())
}

// Entry returns an entry named name of the code as a picture.
func (b *Barcode[M]) Entry(name string) *entries.CustomEntry {
	return entries.NewComputedCustomEntry(name, imageComponent, b.shown).Label(b.label).Props(b.drawn())
}

func (b *Barcode[M]) shown(_ context.Context, record *M) *string {
	code := b.code(record)
	if code == "" {
		return nil
	}

	return &code
}

func (b *Barcode[M]) drawn() imageProps {
	return imageProps{Format: b.format, HasText: !b.hides}
}

type inputProps struct {
	Format Format        `json:"format"`
	Camera *cameraLabels `json:"camera"`
}

type imageProps struct {
	Format  Format `json:"format"`
	HasText bool   `json:"hasText"`
}
