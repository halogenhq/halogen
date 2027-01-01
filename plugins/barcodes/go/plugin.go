// Package barcodes shows, scans and prints barcodes and QR codes in
// Halogen's panels.
//
// Name a code once and use it wherever the resource shows it:
//
//	var barcode = barcodes.NewBarcode(func(p *models.Product) **string { return &p.Barcode }).Format(barcodes.EAN13)
//
//	form.New(form.NewTextInput(&p.Name), barcode.Input(p).Unique())
//	table.New(table.NewTextColumn(&p.Name), barcode.Column("code"))
//	entries.New(barcode.Entry("code"))
//
// The panel lists the plugin, which opens a record by its scanned code too:
//
//	products := Products()
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Resources(products).
//		Plugins(barcodes.New[models.User]().Opens(products, func(p *models.Product) **string { return &p.Barcode }))
package barcodes

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"reflect"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

//go:embed dist
var dist embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

const (
	inputComponent  = "BarcodesInput"
	imageComponent  = "BarcodesImage"
	scanComponent   = "BarcodesScan"
	labelsComponent = "BarcodesLabels"
)

// Plugin draws the codes of [Barcode] and the page of their labels in the
// panels whose users are U.
type Plugin[U auth.Authenticatable] struct {
	lookups   []lookup
	ability   func() auth.Ability[U]
	hasCamera bool
	problems  []error
}

// New returns the plugin.
func New[U auth.Authenticatable]() *Plugin[U] { return &Plugin[U]{} }

// Opens puts Scan in the top bar, which opens the record of resource whose
// field holds the scanned code. Call it once for each field. The search takes
// the records that the user may view and reads the whole text, so give its
// column an index:
//
//	barcodes.New[models.User]().Opens(orders, func(o *models.Order) *string { return &o.Number })
//
// Pass the value that the panel's Resources takes, and not a resource that is
// nested under another.
func (p *Plugin[U]) Opens[M any, V Text](resource *halogen.Resource[M, U], field func(record *M) *V) *Plugin[U] {
	probe := new(M)
	column := columnOf(probe, field(probe))
	if column == "" {
		p.problems = append(p.problems, fmt.Errorf("Opens: the field of %s is no column of it", reflect.TypeFor[M]()))
	}
	p.lookups = append(p.lookups, lookup{slug: resource.Labels().Slug, find: finder(resource, column, field)})

	return p
}

// Camera reads a code with the camera of a phone or a computer too, in
// [Barcode.Input] and behind Scan. The reader is WebAssembly, so this adds
// 'wasm-unsafe-eval' to the script-src of the panel's Content Security Policy.
//
// The browser gives the camera to a page over HTTPS alone, and to none that
// answers Permissions-Policy: camera=().
func (p *Plugin[U]) Camera() *Plugin[U] {
	p.hasCamera = true

	return p
}

// VisibleFor keeps the Scan button and the page of the labels to the users
// whom ability allows. Everyone in the panel has them unless set, since a
// record and a label ask the resource's own policy.
func (p *Plugin[U]) VisibleFor[A ~func() auth.Ability[U]](ability A) *Plugin[U] {
	p.ability = ability

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "barcodes" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install brings the application the plugin's translations, once, whichever
// of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)

	return nil
}

// Register adds the elements, the page of the labels and the Scan button to
// panel.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	module := halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "barcodes-panel", bundle, "barcodes.js").
		Components(inputComponent, imageComponent, scanComponent).
		Pages(labelsComponent).
		Stylesheets("barcodes.css").
		Schema(1)
	page := labelsPage[U]{ability: p.ability}
	panel.AssetModules(module).CustomPages(
		halogen.NewCustomPage(page).WithoutNavigation().MaxContentWidth(schema.WidthFull).Handler(findByCode[U]{lookups: p.lookups}),
	)
	if p.hasCamera {
		panel.ContentSecurityPolicy(halogen.DirectiveScriptSrc, "'wasm-unsafe-eval'")
	}
	if len(p.lookups) == 0 {
		return
	}
	hook := halogen.For[U]().NewRenderHook(schema.RenderHookTopbarEnd, scanComponent).
		PropsFunc(func(ctx context.Context, _ *U, _ halogen.HookPage) (any, error) {
			url, err := halogen.HandlerURL(ctx, labelsPage[U]{}, findByCode[U]{})
			if err != nil {
				return nil, err
			}

			return scanProps{URL: url, Labels: scanLabelsIn(ctx), Camera: cameraLabelsIn(ctx)}, nil
		})
	if p.ability != nil {
		hook.VisibleFor(p.ability)
	}
	panel.RenderHooks(hook)
}

// Boot reports what Opens was given wrong.
func (p *Plugin[U]) Boot(_ *laravel.Registrar, panel halogen.PanelInfo) error {
	problems := p.problems
	for _, lookup := range p.lookups {
		if !panel.HasResource(lookup.slug) {
			problems = append(problems, fmt.Errorf("Opens: the panel has no resource %s, so nothing opens its records", lookup.slug))
		}
	}

	return errors.Join(problems...)
}

// Text is the type of a field that holds a code.
type Text interface{ string | *string }

func textOf[V Text](value V) string {
	switch text := any(value).(type) {
	case string:
		return text
	case *string:
		if text != nil {
			return *text
		}
	}

	return ""
}

// columnOf returns the column that field, a pointer to a field of probe,
// names, or "".
func columnOf[M any, V Text](probe *M, field *V) string {
	record := reflect.ValueOf(probe).Elem()
	for _, column := range db.Fields(record.Type()) {
		if value, err := record.FieldByIndexErr(column.Index); err == nil && value.Addr().Interface() == any(field) {
			return column.Column
		}
	}

	return ""
}

type scanProps struct {
	URL    string        `json:"url"`
	Labels scanLabels    `json:"labels"`
	Camera *cameraLabels `json:"camera"`
}

type scanLabels struct {
	Scan      string `json:"scan"`
	Title     string `json:"title"`
	Code      string `json:"code"`
	Searching string `json:"searching"`
	None      string `json:"none"`
	Several   string `json:"several"`
	Failed    string `json:"failed"`
	Close     string `json:"close"`
}

func scanLabelsIn(ctx context.Context) scanLabels {
	return scanLabels{
		Scan:      lang.Get(ctx, "Scan"),
		Title:     lang.Get(ctx, "Scan a code"),
		Code:      lang.Get(ctx, "Scan or type a code"),
		Searching: lang.Get(ctx, "Looking for :code"),
		None:      lang.Get(ctx, "Nothing here has the code :code."),
		Several:   lang.Get(ctx, "Several records have the code :code."),
		Failed:    lang.Get(ctx, "The search failed. Scan the code again."),
		Close:     lang.Get(ctx, "Close"),
	}
}
