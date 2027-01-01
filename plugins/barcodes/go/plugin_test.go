package barcodes_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	halogenschema "halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	barcodes "github.com/halogenhq/halogen-barcodes/go"
)

type user struct {
	ID int64 `json:"id"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

var ada, bao = user{ID: 1}, user{ID: 2}

type product struct {
	ID      int64   `json:"id"`
	Name    string  `json:"name"`
	Barcode *string `json:"barcode"`
	SKU     string  `json:"sku"`
	Stock   int     `json:"stock"`
}

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func adaAlone() auth.Ability[user] {
	return func(_ context.Context, u *user) error { return auth.Allow(u.ID == ada.ID) }
}

func viewProduct(p *product) auth.Ability[user] {
	return func(_ context.Context, u *user) error { return auth.Allow(p.Name != "Secret" || u.ID == ada.ID) }
}

func barcodeOf(p *product) **string { return &p.Barcode }

func barcode() *barcodes.Barcode[product] {
	return barcodes.NewBarcode(barcodeOf).Format(barcodes.EAN13)
}

func products() *halogen.Resource[product, user] {
	labels := barcodes.NewLabels(barcode()).
		TextFunc(func(p *product) string { return p.Name }).
		CopiesFunc(func(p *product) int { return p.Stock }).
		Sizes(barcodes.AveryL7160, barcodes.Roll(62, 29))
	shelfLabels := barcodes.NewLabels(barcodes.NewBarcode(func(p *product) *string { return &p.SKU })).
		Name("print-shelf-labels").Label("Print shelf labels")

	return halogen.For[user]().NewResource[product]().
		Policy(halogen.Policy[product, user]{
			ViewAny: everyone,
			View:    viewProduct,
			Create:  everyone,
			Update:  func(*product) auth.Ability[user] { return everyone() },
			Delete:  func(*product) auth.Ability[user] { return everyone() },
		}).
		RecordTitleAttribute(func(p *product) *string { return &p.Name }).
		Form(func(p *product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required(), barcode().Input(p).Unique())
		}).
		Table(func(p *product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name), barcode().Column("code"))
		}).
		ToolbarActions(barcodes.NewPrintLabels(viewProduct, labels), barcodes.NewPrintLabels(viewProduct, shelfLabels)).
		Infolist(func(*product) *entries.Infolist {
			return entries.New(
				barcode().Entry("code"),
				barcodes.NewComputedBarcode(func(p *product) string { return "https://shop.example.com/products/" + key(p.ID) }).
					Format(barcodes.QRCode).Label("Link").WithoutText().Entry("link"),
			)
		})
}

func panel() *halogen.Panel[user] {
	resource := products()

	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Resources(resource).
		Plugins(barcodes.New[user]().Opens(resource, barcodeOf).Opens(resource, func(p *product) *string { return &p.SKU }))
}

func newApp(t *testing.T, packages ...laravel.Package) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: packages,
		Migrations: []db.Migration{{Name: "2027_01_01_000001_create_products_table", Run: func(ctx context.Context) error {
			return schema.Create(ctx, "products", func(table *schema.Blueprint) {
				table.ID()
				table.String("name")
				table.String("barcode").Nullable()
				table.String("sku").Default("")
				table.Integer("stock").Default(1)
			})
		}}},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func newProduct(t *testing.T, ctx context.Context, held product) product {
	t.Helper()
	if err := model.Create(ctx, &held); err != nil {
		t.Fatal(err)
	}

	return held
}

func key(id int64) string { return strconv.FormatInt(id, 10) }

func componentSchema(t *testing.T, name string) []byte {
	t.Helper()
	described, err := os.ReadFile("resources/js/halogen/" + name + ".schema.json")
	if err != nil {
		t.Fatal(err)
	}

	return described
}

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, panel(), "barcodes", os.DirFS("resources/js/halogen"))
}

func TestTheElementsGetThePropsThatTheyRead(t *testing.T) {
	client := newApp(t, panel())
	pen := newProduct(t, client.Context(), product{Name: "Pen", Barcode: new("4006381333931")})
	ink := newProduct(t, client.Context(), product{Name: "Ink"})

	page := client.ActingAs(&ada).Get("/admin/products/create").AssertOK()
	halogentest.AssertCustomProps(t, "BarcodesInput", componentSchema(t, "barcodes-input"), page.Prop[any]("resource"))
	page = client.ActingAs(&ada).Get("/admin/products").AssertOK()
	halogentest.AssertCustomProps(t, "BarcodesImage", componentSchema(t, "barcodes-image"), page.Prop[any]("resource"))
	halogentest.AssertRenderHookProps(t, page, "BarcodesScan", componentSchema(t, "barcodes-scan"))
	client.ActingAs(&ada).Get("/admin/products/"+key(pen.ID)).AssertOK().
		AssertProp("record.code", "4006381333931").
		AssertProp("record.link", "https://shop.example.com/products/"+key(pen.ID))
	client.ActingAs(&ada).Get("/admin/products/"+key(ink.ID)).AssertOK().AssertProp("record.code", nil)
}

func TestASaveChecksTheCode(t *testing.T) {
	client := newApp(t, panel())
	newProduct(t, client.Context(), product{Name: "Pen", Barcode: new("4006381333931")})
	save := func(barcode any) {
		client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/products", map[string]any{"name": "Ink", "barcode": barcode})
	}

	for _, refused := range []string{"4006381333932", "4006381333931", "40063"} {
		client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/products", map[string]any{"name": "Ink", "barcode": refused}).AssertInvalid("barcode")
	}
	save("5901234123457")
	save(nil)
	if count, err := model.Query[product]().Where("name", "=", "Ink").Count(client.Context()); err != nil || count != 2 {
		t.Errorf("%d products are saved: %v", count, err)
	}
}

func TestAFormatTakesItsOwnCodes(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	const (
		check = "The check digit of the code field is wrong. Compare each digit with the code."
		long  = "The code field is too long for its code."
	)
	for _, test := range []struct {
		format     barcodes.Format
		code, want string
	}{
		{barcodes.EAN13, "4006381333931", ""},
		{barcodes.EAN13, "4006381333932", check},
		{barcodes.EAN13, "400638133393", "The code field must be 13 digits."},
		{barcodes.EAN13, "400638133393x", "The code field must be 13 digits."},
		{barcodes.EAN8, "96385074", ""},
		{barcodes.EAN8, "96385075", check},
		{barcodes.UPCA, "036000291452", ""},
		{barcodes.UPCA, "036000291453", check},
		{barcodes.UPCE, "01234565", ""},
		{barcodes.UPCE, "04252614", ""},
		{barcodes.UPCE, "01234566", check},
		{barcodes.UPCE, "21234565", "The code field must start with 0 or 1."},
		{barcodes.ITF14, "15400141288763", ""},
		{barcodes.ITF14, "15400141288764", check},
		{barcodes.Code128, "PN-204 / a", ""},
		{barcodes.Code128, "Café", "The code field may hold only letters without accents, digits and signs."},
		{barcodes.Code39, "PN-204 $", ""},
		{barcodes.Code39, "pn-204", "The code field may hold only capital letters, digits, spaces and the signs - . $ / + %."},
		{barcodes.QRCode, strings.Repeat("a", 2331), ""},
		{barcodes.QRCode, strings.Repeat("a", 2332), long},
		{barcodes.DataMatrix, "Tiếng Việt", ""},
		{barcodes.DataMatrix, strings.Repeat("a", 1555), long},
	} {
		input := struct {
			Code string `json:"code"`
		}{test.code}
		problems, err := validation.Validate(ctx, &input, rule.Field(&input.Code, barcodes.ValidBarcode(test.format)))
		if err != nil {
			t.Fatal(err)
		}
		got := ""
		if len(problems) > 0 {
			got = problems[0].Messages[0]
		}
		if got != test.want {
			t.Errorf("%s says %q of %.20q, not %q", test.format, got, test.code, test.want)
		}
	}
}

type found struct {
	Title string `json:"title"`
	Label string `json:"label"`
	URL   string `json:"url"`
}

func TestAScanAnswersTheRecordsThatTheUserMayView(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	pen := newProduct(t, ctx, product{Name: "Pen", Barcode: new("4006381333931"), SKU: "pn-1"})
	newProduct(t, ctx, product{Name: "Secret", Barcode: new("5901234123457")})
	newProduct(t, ctx, product{Name: "Tin", Barcode: new("0036000291452")})

	for _, test := range []struct {
		user *user
		code string
		want string
	}{
		{&bao, " 4006381333931 ", "Pen"},
		{&bao, "pn-1", "Pen"},
		{&bao, "PN-1", ""},
		{&bao, "036000291452", "Tin"},
		{&bao, "5901234123457", ""},
		{&ada, "5901234123457", "Secret"},
		{&bao, "", ""},
		{&bao, strings.Repeat("9", 3000), ""},
	} {
		var answer struct {
			Records []found `json:"records"`
		}
		response := client.ActingAs(test.user).PostJSON("/admin/barcodes/scan", map[string]any{"code": test.code}).AssertOK()
		if err := json.Unmarshal([]byte(response.Body), &answer); err != nil {
			t.Fatal(err)
		}
		var titles []string
		for _, record := range answer.Records {
			titles = append(titles, record.Title)
		}
		if got := strings.Join(titles, ","); got != test.want {
			t.Errorf("%.20q opens %q for user %d, not %q", test.code, got, test.user.ID, test.want)
		}
		if test.code == "pn-1" && (answer.Records[0].Label != "product" || !strings.HasSuffix(answer.Records[0].URL, "/admin/products/"+key(pen.ID)+"/edit")) {
			t.Errorf("the pen is %+v", answer.Records[0])
		}
	}
}

func TestTheCameraReachesTheInputAndTheScanButton(t *testing.T) {
	for _, hasCamera := range []bool{false, true} {
		t.Run(strconv.FormatBool(hasCamera), func(t *testing.T) {
			resource := products()
			plugin := barcodes.New[user]().Opens(resource, barcodeOf)
			if hasCamera {
				plugin.Camera()
			}
			client := newApp(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Resources(resource).Plugins(plugin))

			page := client.ActingAs(&ada).Get("/admin/products/create").AssertOK()
			halogentest.AssertCustomProps(t, "BarcodesInput", componentSchema(t, "barcodes-input"), page.Prop[any]("resource"))
			input, err := json.Marshal(page.Prop[any]("resource"))
			if err != nil {
				t.Fatal(err)
			}
			scan, _ := halogentest.AssertRenderHookProps(t, page, "BarcodesScan", componentSchema(t, "barcodes-scan")).(map[string]any)
			if strings.Contains(string(input), "Use the camera") != hasCamera || (scan["camera"] != nil) != hasCamera {
				t.Errorf("with Camera %t, the input gets %s and the button %v", hasCamera, input, scan["camera"])
			}
			scripts := regexp.MustCompile(`script-src [^;]*`).FindString(page.Header.Get("Content-Security-Policy"))
			if strings.Contains(scripts, "'wasm-unsafe-eval'") != hasCamera {
				t.Errorf("with Camera %t, the policy allows %s", hasCamera, scripts)
			}
		})
	}
}

func TestAnAbilityHidesTheScanButtonAndThePage(t *testing.T) {
	resource := products()
	client := newApp(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Resources(resource).
		Plugins(barcodes.New[user]().Opens(resource, barcodeOf).VisibleFor(adaAlone)))

	client.ActingAs(&ada).PostJSON("/admin/barcodes/scan", map[string]any{"code": "1"}).AssertOK()
	client.ActingAs(&bao).PostJSON("/admin/barcodes/scan", map[string]any{"code": "1"}).AssertForbidden()
	client.ActingAs(&bao).Get("/admin/products").AssertOK().AssertPropMissing("panel.renderHooks")
}

func TestTheActionOpensTheLabelsOfTheUserWhoChoseTheRecords(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	pen := newProduct(t, ctx, product{Name: "Pen", Barcode: new("4006381333931"), Stock: 3})
	ink := newProduct(t, ctx, product{Name: "Ink"})
	nib := newProduct(t, ctx, product{Name: "Nib", Barcode: new("4006381333932")})

	location := halogentest.CallBulkAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/products", "print-labels", []any{pen.ID, ink.ID, nib.ID}, nil).Header.Get("Location")
	if !strings.Contains(location, "/admin/barcodes?labels=") {
		t.Fatalf("the action leads to %q", location)
	}
	page := client.ActingAs(&ada).Get(location).AssertOK().AssertInertia("BarcodesLabels").
		AssertProp("props.labels", []any{map[string]any{"code": "4006381333931", "text": "Pen", "quantity": 3}}).
		AssertProp("props.skipped", 2)
	halogentest.AssertCustomProps(t, "BarcodesLabels", componentSchema(t, "barcodes-labels"), map[string]any{"component": "BarcodesLabels", "props": page.Prop[any]("props")})

	client.ActingAs(&bao).Get(location).AssertNotFound()
	client.ActingAs(&ada).Get("/admin/barcodes?labels=other").AssertNotFound()
	client.ActingAs(&ada).Get("/admin/barcodes").AssertNotFound()
}

func TestATablePrintsTwoKindsOfLabels(t *testing.T) {
	client := newApp(t, panel())
	pen := newProduct(t, client.Context(), product{Name: "Pen", Barcode: new("4006381333931"), SKU: "PN-1", Stock: 3})

	for name, label := range map[string]map[string]any{
		"print-labels":       {"code": "4006381333931", "text": "Pen", "quantity": 3},
		"print-shelf-labels": {"code": "PN-1", "text": nil, "quantity": 1},
	} {
		location := halogentest.CallBulkAction(client.ActingAs(&ada).WithoutRedirects().Client, "/admin/products", name, []any{pen.ID}, nil).Header.Get("Location")
		client.ActingAs(&ada).Get(location).AssertOK().AssertProp("props.labels", []any{label})
	}
}

func TestRecordsWithoutACodeThatFitsOpenNothing(t *testing.T) {
	client := newApp(t, panel())
	ink := newProduct(t, client.Context(), product{Name: "Ink"})

	response := halogentest.CallBulkAction(client.ActingAs(&ada).From("/admin/products").Client, "/admin/products", "print-labels", []any{ink.ID}, nil)
	halogentest.AssertNotified(t, response, halogenschema.StatusDanger, "None of these records has a code that fits.")
}

func TestThePanelRefusesAResourceThatItLacks(t *testing.T) {
	_, err := laravel.New(laravel.Options{Drivers: []db.Driver{sqlite.Driver}, Packages: []laravel.Package{
		halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(barcodes.New[user]().Opens(products(), barcodeOf)),
	}})
	if err == nil || !strings.Contains(err.Error(), "the panel has no resource products") {
		t.Errorf("the application boots with %v", err)
	}
}

func TestADeclarationRefuses(t *testing.T) {
	computed := barcodes.NewComputedBarcode(func(p *product) string { return p.Name })
	for name, test := range map[string]struct {
		declare func()
		want    string
	}{
		"an input of a computed code": {func() { computed.Input(new(product)) }, "no field holds a computed barcode"},
		"labels without a size":       {func() { barcodes.NewLabels(computed).Sizes() }, "needs a size"},
		"a label of no height":        {func() { barcodes.NewLabels(computed).Sizes(barcodes.Roll(62, 0)) }, "of some size"},
		"a sheet wider than its paper": {func() {
			barcodes.NewLabels(computed).Sizes(barcodes.LabelSize{Name: "Wide", Columns: 4, Rows: 7, Width: 63.5, Height: 38.1, Top: 15, Left: 7})
		}, "don't fit on its paper"},
	} {
		t.Run(name, func(t *testing.T) {
			defer func() {
				if said, _ := recover().(string); !strings.Contains(said, test.want) {
					t.Errorf("it says %q, not %q", said, test.want)
				}
			}()
			test.declare()
		})
	}
}

func TestTheWordsAreInVietnamese(t *testing.T) {
	ctx := lang.WithLocale(newApp(t, panel()).Context(), "vi")
	words := regexp.MustCompile(`(?:lang\.Get\(ctx, |Label\(|LabelOf\()"([^"]+)"`)
	for _, name := range []string{"plugin.go", "format.go", "barcode.go", "labels.go", "camera.go"} {
		source, err := os.ReadFile(name)
		if err != nil {
			t.Fatal(err)
		}
		for _, text := range words.FindAllStringSubmatch(string(source), -1) {
			if lang.Get(ctx, text[1]) == text[1] {
				t.Errorf("%q has no Vietnamese", text[1])
			}
		}
	}
}
