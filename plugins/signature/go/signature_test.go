package signature_test

import (
	"context"
	"encoding/json/v2"
	"maps"
	"net/http"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	signature "github.com/halogenhq/halogen-signature/go"
)

// A record's signature: a save and an action sign it once, nobody changes
// it, those who may clear it, and its picture goes with it. A program reads
// it alone.

const (
	unaccepted = "Accept the signature first, or clear the name and the box."
	misnamed   = "Type the signer's name, in at most 255 characters."
	taken      = "The record is already signed."
	unclear    = "You may not clear this signature."
)

func described(t *testing.T, component string) []byte {
	t.Helper()
	description, err := os.ReadFile("resources/js/halogen/" + component + ".schema.json")
	if err != nil {
		t.Fatal(err)
	}

	return description
}

func TestTheFieldSignsARecord(t *testing.T) {
	client := deliveriesApp(t).FreezeSecond()
	editor := browser(client, &ada)
	page := editor.Get("/admin/deliveries/create").AssertOK()
	halogentest.AssertCustomProps(t, "SignaturePad", described(t, "signature-pad"), page.Prop[any]("resource"))
	create(editor, "Hanoi round", signedBy(editor, onDeliveries, "  Nguyễn Thị Ánh ")).AssertFound()

	d := latestDelivery(t, client)
	signed, err := receipt().Find(client.Context(), &d)
	if err != nil || signed == nil {
		t.Fatalf("the delivery holds %v, %v", signed, err)
	}
	if signed.Signer != "Nguyễn Thị Ánh" || signed.Method != signature.Drawn || *signed.Statement != statement || *signed.CollectedBy != "1" {
		t.Errorf("the signature is %+v", signed)
	}
	if now := date.Now(client.Context()); !signed.SignedAt.Equal(now) {
		t.Errorf("it is signed at %s, want %s", signed.SignedAt, now)
	}
	if picture, err := signed.Picture(client.Context()); err != nil || !strings.HasPrefix(string(picture), "\x89PNG") {
		t.Errorf("the picture is no PNG: %v", err)
	}
	if kept := pictures(t, client); !slices.Equal(kept, []string{signed.Path}) {
		t.Errorf("the disk keeps %v", kept)
	}

	edit := editor.Get(pathOf(d) + "/edit").AssertOK()
	halogentest.AssertCustomProps(t, "SignaturePad", described(t, "signature-pad"), edit.Prop[any]("resource"))
	value := edit.Prop[map[string]any]("record.receipt")
	if keys := slices.Sorted(maps.Keys(value)); !slices.Equal(keys, []string{"clearable", "id", "method", "signedAt", "signer", "statement", "url"}) {
		t.Errorf("the page reads %v", keys)
	}
	if value["clearable"] != true {
		t.Error("Ada may not clear the signature")
	}
	changes, err := db.Table("activity_log").OrderByDesc("id").Value[string](client.Context(), "changes")
	if err != nil || !strings.Contains(changes, "Ánh") || strings.Contains(changes, signed.Path) {
		t.Errorf("the log tells %s, %v", changes, err)
	}
}

func TestAnUnsignedRecordSavesAndSignsLater(t *testing.T) {
	client := deliveriesApp(t)
	editor := browser(client, &ada)
	create(editor, "Hanoi round", nil).AssertFound()
	d := latestDelivery(t, client)
	if signed, err := receipt().IsSigned(client.Context(), &d); err != nil || signed {
		t.Fatalf("the delivery is signed: %v, %v", signed, err)
	}

	typed := signedBy(editor, onDeliveries, "Mai")
	typed["method"] = "typed"
	update(editor, d, d.Title, typed).AssertFound()
	if signed, err := receipt().Find(client.Context(), &d); err != nil || signed == nil || signed.Method != signature.Typed {
		t.Errorf("the delivery holds %+v, %v", signed, err)
	}
}

func TestASignatureThatNobodyAcceptedIsRefused(t *testing.T) {
	client := deliveriesApp(t)
	editor := browser(client, &ada)
	stamped := signedBy(editor, onDeliveries, "Mai")
	stamped["method"] = "stamped"
	for _, test := range []struct {
		receipt map[string]any
		why     string
	}{
		{map[string]any{"signer": "Mai"}, unaccepted},
		{map[string]any{"signer": ""}, unaccepted},
		{stamped, unaccepted},
		{signedBy(editor, onDeliveries, " "), misnamed},
		{signedBy(editor, onDeliveries, strings.Repeat("a", 256)), misnamed},
		{map[string]any{"signer": "Mai", "method": "drawn", "upload": "a-token"}, "The signature's upload is gone. Sign again."},
		{map[string]any{"id": 1, "signer": "Mai"}, "The signature isn't the one that the record holds."},
	} {
		create(editor, "Hanoi round", test.receipt).AssertUnprocessable().AssertInvalidMessage("receipt", test.why)
	}
	client.AssertDatabaseCount("deliveries", 0)
	if kept := pictures(t, client); len(kept) != 0 {
		t.Errorf("the disk keeps %v", kept)
	}
}

func TestTheFieldTakesASmallPNGAlone(t *testing.T) {
	client := deliveriesApp(t)
	editor := browser(client, &ada)
	image := webtest.FakeImage("file", "signature.png", 40, 20)
	upload(editor, onDeliveries, webtest.FakeFile("file", "signature.png", 1)).AssertUnprocessable()
	large := image
	large.Content = append(slices.Clone(image.Content), make([]byte, 513*1024)...)
	upload(editor, onDeliveries, large).AssertUnprocessable()
	upload(browser(client, &bao), onDeliveries, image).AssertForbidden()
}

func TestNobodyChangesASignature(t *testing.T) {
	client := deliveriesApp(t)
	d := signedDelivery(t, client, "Hanoi round")
	driver := browser(client, &dan)
	held := driver.Get(pathOf(d) + "/edit").AssertOK().Prop[map[string]any]("record.receipt")
	if held["clearable"] != false {
		t.Error("Dan may clear the signature")
	}

	update(driver, d, "Hanoi evening", signedBy(driver, onDeliveries, "Somebody else")).AssertUnprocessable().AssertInvalidMessage("receipt", taken)
	forged := maps.Clone(held)
	forged["signer"] = "Somebody else"
	update(driver, d, "Hanoi evening", forged).AssertUnprocessable().AssertInvalidMessage("receipt", taken)
	update(driver, d, "Hanoi evening", nil).AssertUnprocessable().AssertInvalidMessage("receipt", unclear)
	if kept := client.Find[delivery](d.ID); kept.Title != "Hanoi round" {
		t.Errorf("a refused save renamed the delivery to %q", kept.Title)
	}

	update(driver, d, "Hanoi evening", held).AssertFound()
	if kept := client.Find[delivery](d.ID); kept.Title != "Hanoi evening" || signerOf(t, client, d) != "Nguyễn Thị Ánh" || len(pictures(t, client)) != 1 {
		t.Errorf("the delivery is %q, signed by %q", kept.Title, signerOf(t, client, d))
	}
}

func TestWhoHasTheAbilityClearsASignatureAndSignsAgain(t *testing.T) {
	client := deliveriesApp(t)
	d := signedDelivery(t, client, "Hanoi round")
	editor := browser(client, &ada)
	update(editor, d, d.Title, nil).AssertFound()
	if signer := signerOf(t, client, d); signer != "" || len(pictures(t, client)) != 0 {
		t.Fatalf("the cleared delivery is signed by %q, with %v", signer, pictures(t, client))
	}

	update(editor, d, d.Title, signedBy(editor, onDeliveries, "Mai")).AssertFound()
	// In one save too, where the field is required.
	update(editor, d, d.Title, signedBy(editor, onDeliveries, "Hoa")).AssertFound()
	if signer := signerOf(t, client, d); signer != "Hoa" || len(pictures(t, client)) != 1 {
		t.Errorf("the delivery is signed by %q, with %v", signer, pictures(t, client))
	}

	closed := signedDelivery(t, client, "Closed")
	update(editor, closed, "Closed", nil).AssertUnprocessable().AssertInvalidMessage("receipt", unclear)
}

// A roles plugin answers before the policy does: Dan's role holds the ability
// to clear, which the policy refuses, and nobody else's does.
func TestARoleDecidesWhoClearsASignatureBeforeThePolicy(t *testing.T) {
	const clears = "DeliveryPolicy::clear_signature"
	panel := panel().AuthorizeFunc(func(_ context.Context, u *user, ability halogen.PolicyAbility) (*bool, error) {
		if ability.Name != clears || !ability.TakesRecord {
			return nil, nil
		}
		return new(u.ID == dan.ID), nil
	})
	client := newApp(t, panel)
	if !slices.ContainsFunc(panel.Abilities(client.Context()), func(listed halogen.PanelAbility) bool {
		return listed.Subject == halogen.AbilitySubjectResource && listed.Slug == "deliveries" && listed.Name == clears && listed.TakesRecord
	}) {
		t.Errorf("the panel lists %+v", panel.Abilities(client.Context()))
	}

	d := signedDelivery(t, client, "Hanoi round")
	office, driver := browser(client, &ada), browser(client, &dan)
	clearable := func(b *webtest.Client) any {
		return b.Get(pathOf(d) + "/edit").AssertOK().Prop[map[string]any]("record.receipt")["clearable"]
	}
	if clearable(office) != false || clearable(driver) != true {
		t.Errorf("Ada may clear: %v, and Dan: %v", clearable(office), clearable(driver))
	}
	update(office, d, d.Title, nil).AssertUnprocessable().AssertInvalidMessage("receipt", unclear)
	if signerOf(t, client, d) == "" {
		t.Fatal("whose role lacks the ability cleared the signature")
	}
	update(driver, d, d.Title, nil).AssertFound()
	if signer := signerOf(t, client, d); signer != "" {
		t.Errorf("the cleared delivery is signed by %q", signer)
	}
}

func TestASaveThatFailsLeavesNoPictureAndLosesNone(t *testing.T) {
	client := deliveriesApp(t)
	editor := browser(client, &ada)
	create(editor, doomed, signedBy(editor, onDeliveries, "Mai"))
	client.AssertDatabaseCount("deliveries", 0)
	if kept := pictures(t, client); len(kept) != 0 {
		t.Errorf("the failed save leaves %v", kept)
	}

	d := signedDelivery(t, client, "Hanoi round")
	held := pictures(t, client)
	update(editor, d, doomed, nil)
	if signer := signerOf(t, client, d); signer == "" || !slices.Equal(pictures(t, client), held) {
		t.Errorf("the failed clear leaves %q with %v, want %v", signer, pictures(t, client), held)
	}
}

func TestAnActionSignsTheRecord(t *testing.T) {
	client := deliveriesApp(t)
	d := unsignedDelivery(t, client, "Hanoi round")
	driver := browser(client, &dan)
	run := func(input map[string]any) *webtest.Response {
		return halogentest.CallAction(writer(driver), pathOf(d), "hand-over", input)
	}
	run(map[string]any{"receipt": map[string]any{"signer": "Mai"}, "late": false}).AssertUnprocessable().AssertInvalidMessage("receipt", unaccepted)
	if kept := client.Find[delivery](d.ID); kept.Title != "Hanoi round" {
		t.Errorf("the action ran without a signature and wrote %q", kept.Title)
	}

	accepted := signedBy(driver, targetOf(d, "hand-over"), "Mai")
	run(map[string]any{"receipt": accepted, "late": true})
	if signer := signerOf(t, client, d); signer != "" || len(pictures(t, client)) != 0 {
		t.Fatalf("the late round is signed by %q, with %v", signer, pictures(t, client))
	}

	// The upload waits for the user to run the action again.
	run(map[string]any{"receipt": accepted, "late": false}).AssertFound()
	signed, err := receipt().Find(client.Context(), &d)
	if err != nil || signed == nil || signed.Signer != "Mai" || *signed.CollectedBy != "3" {
		t.Fatalf("the delivery holds %+v, %v", signed, err)
	}

	run(map[string]any{"receipt": signedBy(driver, targetOf(d, "hand-over"), "Hoa"), "late": false}).
		AssertUnprocessable().AssertInvalidMessage("receipt", taken)
	if kept := pictures(t, client); len(kept) != 1 {
		t.Errorf("the disk keeps %v", kept)
	}
}

func TestWhoActsAsAnotherCollectsASignature(t *testing.T) {
	client := deliveriesApp(t)
	d := unsignedDelivery(t, client, "Hanoi round")
	acting := halogentest.ImpersonatedBy(client.ActingAs(&dan), "/admin", &ada, &dan).Client
	update(acting, d, d.Title, signedBy(acting, onDeliveries, "Mai")).AssertFound()

	signed, err := receipt().Find(client.Context(), &d)
	if err != nil || signed == nil || signed.Signer != "Mai" || *signed.CollectedBy != "1" {
		t.Fatalf("the delivery holds %+v, %v", signed, err)
	}
	if held := acting.Get(pathOf(d) + "/edit").AssertOK().Prop[map[string]any]("record.receipt"); held["url"] == nil || held["clearable"] != false {
		t.Errorf("the page reads %v", held)
	}
}

func TestADeletedRecordsSignatureGoesWithItsPicture(t *testing.T) {
	client := deliveriesApp(t)
	kept, d := signedDelivery(t, client, "Hue round"), signedDelivery(t, client, "Hanoi round")
	halogentest.CallAction(writer(browser(client, &ada)), pathOf(d), "delete", nil)
	client.AssertDatabaseCount("deliveries", 1).AssertDatabaseCount("halogen_signatures", 1)
	signed, err := receipt().Find(client.Context(), &kept)
	if err != nil || signed == nil || !slices.Equal(pictures(t, client), []string{signed.Path}) {
		t.Fatalf("the other delivery holds %+v, %v", signed, err)
	}

	if err := receipt().Clear(client.Context(), &kept); err != nil {
		t.Fatal(err)
	}
	if left := pictures(t, client); len(left) != 0 {
		t.Errorf("the disk keeps %v", left)
	}
}

func TestACopyIsUnsigned(t *testing.T) {
	client := deliveriesApp(t)
	d := signedDelivery(t, client, "Hanoi round")
	halogentest.CallAction(writer(browser(client, &ada)), pathOf(d), "replicate", nil)
	replica := latestDelivery(t, client)
	if replica.ID == d.ID || signerOf(t, client, replica) != "" || signerOf(t, client, d) == "" {
		t.Errorf("the copy %d of %d is signed by %q", replica.ID, d.ID, signerOf(t, client, replica))
	}
}

func TestALinkToThePictureIsSignedAndExpires(t *testing.T) {
	client := deliveriesApp(t)
	d := signedDelivery(t, client, "Hanoi round")
	editor := browser(client, &ada)
	page := editor.Get(pathOf(d) + "/edit").AssertOK()
	held, version := page.Prop[map[string]any]("record.receipt"), page.Prop[string]("record.$version")
	link, _ := held["url"].(string)
	stranger := client.Client.NewBrowser()
	stranger.Get(link).AssertOK()
	bare, _, _ := strings.Cut(link, "?")
	stranger.Get(bare).AssertNotFound()
	client.Travel(31 * time.Minute)
	stranger.Get(link).AssertNotFound()

	// The link differs from the one that the form was opened with, and nothing else does.
	writer(editor).WithHeader("If-Match", version).PatchJSON(pathOf(d), map[string]any{"title": "Hanoi evening", "receipt": held}).AssertFound()
	if kept := client.Find[delivery](d.ID); kept.Title != "Hanoi evening" {
		t.Errorf("the delivery is still %q", kept.Title)
	}
}

func TestTheViewPageTheListAndTheFilterShowWhoSigned(t *testing.T) {
	client := deliveriesApp(t)
	signed, unsigned := signedDelivery(t, client, "Hanoi round"), unsignedDelivery(t, client, "Hue round")
	editor := browser(client, &ada)
	for _, d := range []delivery{signed, unsigned} {
		page := editor.Get(pathOf(d)).AssertOK()
		halogentest.AssertCustomProps(t, "SignatureEntry", described(t, "signature-entry"), page.Prop[any]("resource"))
	}
	editor.Get(pathOf(signed)).AssertProp("record.receipt.signer", "Nguyễn Thị Ánh")

	list := func(choice string) *halogentest.ListPage {
		return halogentest.ReadList(t, editor.Get("/admin/deliveries?filter[receipt]="+choice).AssertOK())
	}
	list("true").AssertCountTableRecords(1).AssertCanSeeTableRecords(signed.ID)
	list("false").AssertCountTableRecords(1).AssertCanSeeTableRecords(unsigned.ID)

	cell := "lazyStates." + strconv.FormatInt(signed.ID, 10) + ".receipt.0"
	lazy := editor.Get("/admin/deliveries").AssertOK().ReloadOnly("lazyStates").AssertProp(cell+".name", "Nguyễn Thị Ánh")
	if link := lazy.Prop[string](cell + ".url"); !strings.Contains(link, "signature=") {
		t.Errorf("the picture is at %s", link)
	}
}

func TestAProgramReadsASignatureAndNeverSignsOrClearsOne(t *testing.T) {
	client := deliveriesApp(t)
	signed, unsigned := signedDelivery(t, client, "Hanoi round"), unsignedDelivery(t, client, "Hue round")
	program := halogentest.NewAPI(t, client, "admin", "/admin/api", ada).Scopes(ai.ScopeRead, ai.ScopeWrite)
	save := func(d delivery, values map[string]any) *webtest.Response {
		read := program.Get("deliveries", d.ID).AssertOK()
		return program.WithHeader("If-Match", read.Header.Get("ETag")).Patch("deliveries", d.ID, values)
	}

	held := program.Get("deliveries", signed.ID).AssertOK().JSON[struct {
		Receipt map[string]any `json:"receipt"`
	}]().Receipt
	if keys := slices.Sorted(maps.Keys(held)); !slices.Equal(keys, []string{"id", "method", "signedAt", "signer", "statement"}) {
		t.Errorf("the program reads %v", keys)
	}
	const unprocessable = http.StatusUnprocessableEntity
	halogentest.AssertProblem(t, save(signed, map[string]any{"receipt": nil}), unprocessable, "/receipt")
	halogentest.AssertProblem(t, save(unsigned, map[string]any{"receipt": map[string]any{"signer": "Mai", "method": "typed", "upload": "a-token"}}), unprocessable, "/receipt")
	save(signed, map[string]any{"title": "Hanoi evening", "receipt": held}).AssertOK()
	if signerOf(t, client, signed) != "Nguyễn Thị Ánh" || signerOf(t, client, unsigned) != "" {
		t.Errorf("the program signed %q and %q", signerOf(t, client, signed), signerOf(t, client, unsigned))
	}
}

func TestARecordSignsWhateverItsKeyIs(t *testing.T) {
	t.Run("a UUID, in the trash and out of it", func(t *testing.T) {
		client := keyedApp(t, (*schema.Blueprint).UUIDMorphs)
		p := signs[parcel](t, client, "parcels")
		key := p.ID.String()
		halogentest.CallAction(writer(browser(client, &ada)), "/admin/parcels/"+key, "delete", nil)
		client.AssertDatabaseCount("halogen_signatures", 1)
		if kept := pictures(t, client); len(kept) != 1 {
			t.Errorf("a parcel in the trash keeps %v", kept)
		}
		forget(t, client, &p)
	})
	t.Run("a ULID", func(t *testing.T) {
		client := keyedApp(t, (*schema.Blueprint).ULIDMorphs)
		c := signs[crate](t, client, "crates")
		forget(t, client, &c)
	})
}

// signs creates a signed record of M in the resource at slug, reads it back
// and filters it from an unsigned one, and returns it.
func signs[M any](t *testing.T, client *laraveltest.Client, slug string) M {
	t.Helper()
	editor := browser(client, &ada)
	list := "/admin/" + slug
	writer(editor).PostJSON(list, map[string]any{"title": "Lamps", "receipt": nil}).AssertFound()
	writer(editor).PostJSON(list, map[string]any{"title": "Books", "receipt": signedBy(editor, "resource="+slug, "Mai")}).AssertFound()
	record, err := model.Query[M]().WhereEq("title", "Books").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	signed, err := signature.New[M]("receipt").Find(client.Context(), &record)
	if err != nil || signed == nil || signed.Signer != "Mai" {
		t.Fatalf("the record holds %+v, %v", signed, err)
	}
	editor.Get(list+"/"+signed.RecordID+"/edit").AssertOK().AssertProp("record.receipt.signer", "Mai")
	halogentest.ReadList(t, editor.Get(list+"?filter[receipt]=true").AssertOK()).AssertCountTableRecords(1).AssertCanSeeTableRecords(signed.RecordID)

	return record
}

// forget deletes record, whose signature goes with it.
func forget[M any](t *testing.T, client *laraveltest.Client, record *M) {
	t.Helper()
	if err := model.Delete(client.Context(), record); err != nil {
		t.Fatal(err)
	}
	client.AssertDatabaseCount("halogen_signatures", 0)
	if left := pictures(t, client); len(left) != 0 {
		t.Errorf("the disk keeps %v", left)
	}
}

func TestTheFieldSpeaksThePanelsLanguage(t *testing.T) {
	client := newApp(t, panel().Locale("vi"))
	page := halogentest.ReadFormPage(t, browser(client, &ada).Get("/admin/deliveries/create").AssertOK())
	props, _ := page.Field("receipt")["props"].(map[string]any)
	if props["locale"] != "vi" || props["timeZone"] != "Asia/Ho_Chi_Minh" {
		t.Errorf("the props are %v", props)
	}
	file, err := os.ReadFile("lang/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	var words map[string]string
	if err := json.Unmarshal(file, &words); err != nil {
		t.Fatal(err)
	}
	translated := slices.Collect(maps.Values(words))
	labels, _ := props["labels"].(map[string]any)
	if labels["useName"] != "Dùng tên làm chữ ký" {
		t.Errorf("the labels are %v", labels)
	}
	for name, label := range labels {
		if text, _ := label.(string); !slices.Contains(translated, text) {
			t.Errorf("%s reads %v", name, label)
		}
	}
}

// Two requests may both find a record unsigned, and the table takes one.
func TestTheTableTakesOneSignatureOfARecord(t *testing.T) {
	client := deliveriesApp(t)
	d := signedDelivery(t, client, "Hanoi round")
	err := db.Transaction(client.Context(), func(ctx context.Context) error {
		held, err := receipt().Find(ctx, &d)
		if err != nil {
			return err
		}
		held.ID = 0
		return model.Create(ctx, held)
	})
	if !db.IsUniqueViolation(err) {
		t.Errorf("the second signature is stored: %v", err)
	}
}
