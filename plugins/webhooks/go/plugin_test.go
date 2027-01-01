package webhooks_test

import (
	"cmp"
	"context"
	"errors"
	"net/http"
	"net/http/httptest"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	webhookclient "github.com/spatie/laravel-webhook-client-go"
	webhookserver "github.com/spatie/laravel-webhook-server-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/event"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	laravelschema "go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	webhooks "github.com/halogenhq/halogen-webhooks/go"
	"github.com/halogenhq/halogen-webhooks/go/webhookstest"
)

// member is the tests' user. The first changes the webhooks, the second sees
// them, and the third doesn't.
type member struct{ ID int64 }

func (m member) AuthIdentifier() string  { return strconv.FormatInt(m.ID, 10) }
func (member) AuthPassword() string      { return "" }
func (member) AuthRememberToken() string { return "" }
func (m member) CanViewWebhooks() bool   { return m.ID <= 2 }
func (m member) CanManageWebhooks() bool { return m.ID == 1 }

func (member) Tenants(ctx context.Context) ([]Publication, error) {
	return model.Query[Publication]().OrderBy("id").Get(ctx)
}

func (member) CanAccessTenant(context.Context, *Publication) (bool, error) { return true, nil }

var ada, bao, eve = member{ID: 1}, member{ID: 2}, member{ID: 3}

// Publication keeps webhooks of its own in a panel with tenants.
type Publication struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
	Name string `json:"name"`
}

func (Publication) RouteKeyName() string { return "slug" }

func (p Publication) TenantName() string { return p.Name }

// postPublished is an event of the application.
type postPublished struct {
	ID          int64
	Title       string
	Publication int64
}

func (postPublished) WebhookName() string  { return "post.published" }
func (postPublished) WebhookLabel() string { return "A post is published" }

func (e postPublished) WebhookTenant() string {
	if e.Publication == 0 {
		return ""
	}

	return "Publication:" + strconv.FormatInt(e.Publication, 10)
}

func (e postPublished) WebhookPayload(context.Context) (any, error) {
	return map[string]any{"title": e.Title, "id": e.ID}, nil
}

var hello = postPublished{ID: 7, Title: "Hello"}

// processMailerCall is what the application does with a mailer's call.
type processMailerCall struct{ Call int64 }

func (processMailerCall) Handle(context.Context) error { return nil }

func mailer() *webhooks.Sender {
	return webhooks.NewSender(webhookclient.NewProcessor(
		webhookclient.NewWebhookConfig("mailer", "shared"),
		webhookclient.DatabaseWebhookCallModel{},
		webhookclient.NewQueuedJob(func(call webhookclient.WebhookCall) processMailerCall { return processMailerCall{call.ID} }),
	)).Label("Mailer").EventAt("type").SearchableAt("email", "message.id")
}

func everyone() auth.Ability[member] {
	return func(context.Context, *member) error { return nil }
}

func plugin() *webhooks.Plugin[member] {
	return webhooks.New[member]().Event[postPublished]()
}

func panel(plugin *webhooks.Plugin[member]) *halogen.Panel[member] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

func createPublications(ctx context.Context) error {
	return laravelschema.Create(ctx, "publications", func(table *laravelschema.Blueprint) {
		table.ID()
		table.String("slug").Unique()
		table.String("name")
	})
}

// newApp returns an application with panel, on SQLite in memory or on the
// database that DATABASE_URL names. Its jobs run as they're dispatched, and
// its webhook client receives the mailer's calls.
func newApp(t *testing.T, panel *halogen.Panel[member], options ...laraveltest.Option) *laraveltest.Client {
	t.Helper()
	env := laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")})

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{webhookclient.New(), panel, console.New[member]()},
		Jobs:     []any{processMailerCall{}},
		Migrations: []db.Migration{
			{Name: "0001_01_01_000000_create_publications_table", Run: createPublications},
			{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
		},
	}, append([]laraveltest.Option{env, laraveltest.RefreshDatabase}, options...)...)
}

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func endpoint(t *testing.T, ctx context.Context, tenant *string, url string, events ...string) webhooks.Endpoint {
	t.Helper()
	stored := webhooks.Endpoint{
		Tenant: tenant, Name: "Partner", URL: url, Events: db.NewJSON(events), Secret: crypt.NewEncrypted("s3cret-of-the-partner"), IsActive: true,
	}
	must(t, model.Create(ctx, &stored))

	return stored
}

const partner = "https://partner.example/hooks"

func firstEndpoint(t *testing.T, ctx context.Context) webhooks.Endpoint {
	t.Helper()
	stored, err := model.Query[webhooks.Endpoint]().First(ctx)
	must(t, err)

	return stored
}

func deliveries(t *testing.T, ctx context.Context) []webhooks.Delivery {
	t.Helper()
	stored, err := model.Query[webhooks.Delivery]().With("tries").OrderBy("created_at").Get(ctx)
	must(t, err)

	return stored
}

func answers(client *laraveltest.Client, answer httpclienttest.Answer) *httpclienttest.Fake {
	return httpclienttest.New(client).PreventStrayRequests().Respond("partner.example/*", answer)
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(plugin().Sender(mailer())), "webhooks", schemas)
	halogentest.AssertPluginConforms(t, panel(webhooks.New[member]().
		NavigationGroup("Integrations").
		WithoutDisabling()), "webhooks", schemas)
	halogentest.AssertPluginConforms(t, panel(plugin().Cluster(halogen.NewCluster("Integrations"))), "webhooks", schemas)
	halogentest.AssertPluginConforms(t, panel(plugin().Sender(mailer()).AcrossTenants()).Tenant[Publication](), "webhooks", schemas)
	checked := halogen.NewPanel("admin", func() auth.Ability[webhooks.CheckUser] {
		return func(context.Context, *webhooks.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(webhooks.New[webhooks.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "webhooks", schemas)
}

func TestTheBootNamesASettingThatIsWrong(t *testing.T) {
	for want, panel := range map[string]*halogen.Panel[member]{
		"call AcrossTenants":                       panel(plugin().Sender(mailer())).Tenant[Publication](),
		`two events are named "post.published"`:    panel(plugin().Event[postPublished]()),
		`two senders are named "mailer"`:           panel(plugin().Sender(mailer()).Sender(mailer())),
		"a webhook is tried at least once":         panel(plugin().Tries(0)),
		"the deliveries' retention isn't positive": panel(plugin().Retention(0)),
	} {
		_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot says %v, not %s", err, want)
		}
	}
}

func TestAnEventGoesToTheWebhooksThatAskForIt(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	fake := answers(client, httpclienttest.Text("Thanks\x00 a lot"))
	asked := endpoint(t, ctx, nil, partner, "post.published")
	endpoint(t, ctx, nil, partner, "post.withdrawn")
	must(t, event.Dispatch(ctx, hello))

	fake.AssertSentCount(1)
	sent := deliveries(t, ctx)
	if len(sent) != 1 || sent[0].EndpointID != asked.ID || sent[0].Status != webhooks.DeliveryDelivered || sent[0].Attempts != 1 {
		t.Fatalf("the deliveries are %+v", sent)
	}
	fake.AssertSent(func(req *httpclienttest.Request) bool {
		data, _ := req.Data()["data"].(map[string]any)

		return req.URL == partner &&
			req.HasHeader("Webhook-Id", sent[0].ID.String()) &&
			req.Header.Get("Signature") != "" &&
			string(req.Body) == string(sent[0].Payload) &&
			req.Data()["type"] == "post.published" &&
			data["title"] == "Hello"
	})
	if tries := sent[0].Tries; len(tries) != 1 || tries[0].ResponseBody == nil || *tries[0].ResponseBody != "Thanks a lot" {
		t.Errorf("the tries are %+v", tries)
	}
}

func TestAnEventOfARolledBackTransactionIsNeverSent(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	fake := answers(client, httpclienttest.Status(200))
	endpoint(t, ctx, nil, partner, "post.published")
	unsaved := errors.New("the post wasn't saved")
	err := db.Transaction(ctx, func(ctx context.Context) error {
		if err := event.Dispatch(ctx, hello); err != nil {
			return err
		}

		return unsaved
	})
	if !errors.Is(err, unsaved) {
		t.Fatal(err)
	}
	fake.AssertNothingSent()
}

func TestATestOfTheApplicationAssertsWhatItSends(t *testing.T) {
	client := newApp(t, panel(plugin()))
	fake := queuetest.New(client)
	must(t, event.Dispatch(client.Context(), hello))
	webhookstest.AssertWebhookSent[postPublished](fake)
}

func TestAWebhookThatIsOffReceivesNothing(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	fake := answers(client, httpclienttest.Status(200))
	off := endpoint(t, ctx, nil, partner, "post.published")
	must(t, model.Update(ctx, &off, db.Values{"is_active": false}))
	must(t, event.Dispatch(ctx, hello))
	fake.AssertNothingSent()
	if sent := deliveries(t, ctx); len(sent) != 0 {
		t.Errorf("the deliveries are %+v", sent)
	}
}

// queuedCall returns the call that an event's job queued, whose tries a
// worker of the database queue runs.
func queuedCall(t *testing.T, client *laraveltest.Client) webhooks.CallWebhook {
	t.Helper()
	fake := queuetest.New(client)
	client.Attempt(webhooks.SendEvent{Event: "post.published", Body: "{}"}).AssertSucceeded()
	calls := fake.Pushed[webhooks.CallWebhook]()
	if len(calls) != 1 {
		t.Fatalf("%d calls are queued", len(calls))
	}

	return calls[0].Job
}

func TestAFailedTryWaitsLongerEachTimeAndTheLastOneEndsIt(t *testing.T) {
	client := newApp(t, panel(plugin()), laraveltest.Queue("database"))
	ctx := client.Context()
	answers(client, httpclienttest.Status(500))
	endpoint(t, ctx, nil, partner, "post.published")
	call := queuedCall(t, client)

	client.Attempt(call, queuetest.Number(1)).AssertReleasedAfter(10 * time.Second)
	client.Attempt(call, queuetest.Number(4)).AssertReleasedAfter(10_000 * time.Second)
	if pending := deliveries(t, ctx)[0]; pending.Status != webhooks.DeliveryPending || pending.Attempts != 2 {
		t.Fatalf("the delivery is %+v", pending)
	}
	client.Attempt(call, queuetest.Number(5)).AssertDeleted()
	failed := deliveries(t, ctx)[0]
	if failed.Status != webhooks.DeliveryFailed || failed.Attempts != 3 || failed.ResponseStatus == nil || *failed.ResponseStatus != 500 {
		t.Fatalf("the delivery is %+v", failed)
	}
	if len(failed.Tries) != 3 || failed.Tries[0].Error == nil {
		t.Errorf("the tries are %+v", failed.Tries)
	}
}

func TestACallOfADeletedWebhookStops(t *testing.T) {
	client := newApp(t, panel(plugin()), laraveltest.Queue("database"))
	ctx := client.Context()
	fake := answers(client, httpclienttest.Status(200))
	deleted := endpoint(t, ctx, nil, partner, "post.published")
	call := queuedCall(t, client)
	must(t, model.Delete(ctx, &deleted))
	client.Attempt(call).AssertDeleted()
	fake.AssertNothingSent()
}

func TestAWaitingTryTakesTheWebhookAsItIsAndStopsWhenItGoesOff(t *testing.T) {
	client := newApp(t, panel(plugin()), laraveltest.Queue("database"))
	ctx := client.Context()
	fake := answers(client, httpclienttest.Status(500))
	stored := endpoint(t, ctx, nil, partner, "post.published")
	call := queuedCall(t, client)
	client.Attempt(call, queuetest.Number(1)).AssertReleased()

	must(t, model.Update(ctx, &stored, db.Values{"url": partner + "/moved", "secret": crypt.NewEncrypted("another-secret")}))
	client.Attempt(call, queuetest.Number(2)).AssertReleased()
	sent := fake.Sent()
	if sent[1].URL != partner+"/moved" || string(sent[0].Body) != string(sent[1].Body) ||
		sent[0].Header.Get("Webhook-Id") != sent[1].Header.Get("Webhook-Id") || sent[0].Header.Get("Signature") == sent[1].Header.Get("Signature") {
		t.Errorf("the calls are %+v", sent)
	}

	must(t, model.Update(ctx, &stored, db.Values{"is_active": false}))
	client.Attempt(call, queuetest.Number(3)).AssertDeleted()
	fake.AssertSentCount(2)
	if ended := deliveries(t, ctx)[0]; ended.Status != webhooks.DeliveryFailed || ended.Attempts != 2 || ended.FinishedAt == nil {
		t.Errorf("the delivery is %+v", ended)
	}
}

func TestACallThatTheQueueGivesUpOnEndsItsDelivery(t *testing.T) {
	client := newApp(t, panel(plugin()), laraveltest.Queue("database"))
	ctx := client.Context()
	endpoint(t, ctx, nil, partner, "post.published")
	must(t, queuedCall(t, client).Failed(ctx, errors.New("the worker stopped")))
	if ended := deliveries(t, ctx)[0]; ended.Status != webhooks.DeliveryFailed || ended.FinishedAt == nil {
		t.Errorf("the delivery is %+v", ended)
	}
}

// queueDown is a queue that takes no job.
type queueDown struct{ queue.Driver }

func (queueDown) Push(context.Context, string, []byte, time.Duration) error {
	return errors.New("the queue is down")
}

func TestADeliveryThatIsntQueuedKeepsItsOutcome(t *testing.T) {
	client := newApp(t, panel(plugin()), laraveltest.Env(map[string]string{"WEBHOOK_SERVER_CONNECTION": "down"}),
		laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
			options.QueueConnections = map[string]queue.Connection{"down": {Driver: queueDown{}}}
		}))
	ctx := client.Context()
	stored := endpoint(t, ctx, nil, partner, "post.published")
	again := webhooks.Delivery{
		EndpointID: stored.ID, Event: "post.published", Payload: "{}", Status: webhooks.DeliveryDelivered, CreatedAt: time.Now(), FinishedAt: new(time.Now()),
	}
	must(t, model.Create(ctx, &again))
	browser := client.ActingAs(&ada).From("/admin/webhook-deliveries").Client
	ran := halogentest.CallAction(browser, "/admin/webhook-deliveries/"+again.ID.String(), "send-again", nil)
	halogentest.AssertNotified(t, ran, schema.StatusDanger, "It wasn't queued. The log has the error.")
	if kept, err := model.Find[webhooks.Delivery](ctx, again.ID); err != nil || kept.Status != webhooks.DeliveryDelivered || kept.FinishedAt == nil {
		t.Errorf("the delivery is %+v, %v", kept, err)
	}

	record := "/admin/webhooks/" + strconv.FormatInt(stored.ID, 10)
	ran = halogentest.CallAction(client.ActingAs(&ada).From(record).Client, record, "send-ping", nil)
	halogentest.AssertNotified(t, ran, schema.StatusDanger, "The test wasn't queued. The log has the error.")
	test, err := model.Query[webhooks.Delivery]().WhereEq("event", "ping").First(ctx)
	if err != nil || test.Status != webhooks.DeliveryFailed || test.Attempts != 0 || test.FinishedAt == nil {
		t.Errorf("the test is %+v, %v", test, err)
	}
}

func TestAPrivateAddressIsNeverCalled(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	// localhost resolves to the machine itself on every one that runs the tests, and no fake answers.
	for _, address := range []string{"https://127.0.0.1/hooks", "https://localhost/hooks"} {
		endpoint(t, ctx, nil, address, "post.published")
	}
	must(t, event.Dispatch(ctx, hello))
	sent := deliveries(t, ctx)
	if len(sent) != 2 {
		t.Fatalf("%d deliveries are stored", len(sent))
	}
	for _, delivery := range sent {
		if len(delivery.Tries) != 1 || delivery.Tries[0].Error == nil || !strings.Contains(*delivery.Tries[0].Error, "the address isn't a public one") {
			t.Errorf("the tries are %+v", delivery.Tries)
		}
	}
}

func TestARedirectIsAFailureAndTheStartOfAnAnswerIsKept(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Location", "/elsewhere")
		w.WriteHeader(http.StatusFound)
		_, _ = w.Write([]byte(strings.Repeat("a", 20*1024)))
	}))
	defer server.Close()
	client := newApp(t, panel(plugin().PrivateHosts("127.0.0.1")))
	ctx := client.Context()
	endpoint(t, ctx, nil, server.URL, "post.published")
	must(t, event.Dispatch(ctx, hello))
	sent := deliveries(t, ctx)
	if len(sent) != 1 || sent[0].Status != webhooks.DeliveryFailed || *sent[0].ResponseStatus != http.StatusFound {
		t.Fatalf("the deliveries are %+v", sent)
	}
	if body := sent[0].Tries[0].ResponseBody; body == nil || len(*body) != 16*1024 {
		t.Error("the start of the answer isn't 16 KB")
	}
}

// An application that lists Spatie's webhook server keeps its own calls and
// settings.
func TestAnApplicationsOwnWebhookServerSendsThePluginsCallsToo(t *testing.T) {
	own := webhookserver.New(func(cfg *webhookserver.Config) { cfg.IDHeader = "X-Id" }, webhooks.Configure)
	client := newApp(t, panel(plugin()), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append([]laravel.Package{own}, options.Packages...)
	}))
	ctx := client.Context()
	fake := answers(client, httpclienttest.Status(200))
	endpoint(t, ctx, nil, partner, "post.published")
	must(t, event.Dispatch(ctx, hello))
	fake.AssertSent(func(req *httpclienttest.Request) bool { return req.Header.Get("X-Id") != "" })
}

func TestAWebhookGoesOffOnceItsFailuresSpanADay(t *testing.T) {
	client := newApp(t, panel(plugin().DisableAfter(2)))
	ctx := client.Context()
	answers(client, httpclienttest.Status(500))
	endpoint(t, ctx, nil, partner, "post.published")
	for range 3 {
		must(t, event.Dispatch(ctx, hello))
	}
	if on := firstEndpoint(t, ctx); on.Status() != webhooks.EndpointOn || on.Failures != 3 {
		t.Fatalf("the webhook is %+v", on)
	}

	events := eventtest.New(client, eventtest.Only(webhooks.WebhookDisabled{}))
	client.Travel(25 * time.Hour)
	must(t, event.Dispatch(ctx, hello))
	off := firstEndpoint(t, ctx)
	if off.Status() != webhooks.EndpointFailing {
		t.Fatalf("the webhook is %+v", off)
	}
	events.AssertDispatched(func(e webhooks.WebhookDisabled) bool { return e.ID == off.ID && e.Failures == 4 })
	client.ActingAs(&bao).Get("/admin/webhooks").AssertOK().ReloadOnly("navigationBadges").
		AssertProp("navigationBadges./admin/webhooks", map[string]any{"label": "1", "color": "danger"})

	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/webhooks/"+strconv.FormatInt(off.ID, 10), map[string]any{
		"name": "Partner", "url": partner, "event_names": []string{"post.published"}, "is_active": true,
	}).AssertFound()
	if on := firstEndpoint(t, ctx); on.Status() != webhooks.EndpointOn || on.Failures != 0 || on.DisabledAt != nil {
		t.Errorf("the webhook is %+v", on)
	}
}

func TestADeliveryThatArrivesEndsTheCountOfFailures(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	answers(client, httpclienttest.NewSequence(httpclienttest.Status(500), httpclienttest.Status(200)))
	endpoint(t, ctx, nil, partner, "post.published")
	for _, want := range []int64{1, 0} {
		must(t, event.Dispatch(ctx, hello))
		if stored := firstEndpoint(t, ctx); stored.Failures != want {
			t.Errorf("the webhook has %d failures, not %d", stored.Failures, want)
		}
	}
}

func TestAUserAddsAWebhookWhoseSecretThePluginMakes(t *testing.T) {
	client := newApp(t, panel(plugin()))
	fields := func(url string) map[string]any {
		return map[string]any{"name": "Partner", "url": url, "event_names": []string{"post.published"}, "is_active": true}
	}
	client.ActingAs(&bao).WithoutRedirects().PostJSON("/admin/webhooks", fields(partner))
	client.AssertDatabaseEmpty("halogen_webhook_endpoints")
	for _, refused := range []string{"http://partner.example", "https://10.0.0.8", "https://ada:pw@partner.example"} {
		client.ActingAs(&ada).From("/admin/webhooks/create").PostJSON("/admin/webhooks", fields(refused)).AssertInvalid("url")
	}
	client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/webhooks", fields(partner)).AssertFound()
	stored := firstEndpoint(t, client.Context())
	if !slices.Equal(stored.Events.V, []string{"post.published"}) || len(stored.Secret.Value) != 40 || stored.Tenant != nil {
		t.Errorf("the webhook is %+v", stored)
	}
}

func TestTheSecretShowsToWhoConfirmsTheirPasswordAlone(t *testing.T) {
	const secret = "s3cret-of-the-partner"
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	stored := endpoint(t, ctx, nil, partner, "post.published")
	record := "/admin/webhooks/" + strconv.FormatInt(stored.ID, 10)
	client.ActingAs(&ada).Get(record).AssertOK().AssertDontSee(secret)

	halogentest.CallAction(halogentest.WithPasswordConfirmed(client.ActingAs(&bao), &bao).Client, record, "show-secret", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&ada).From(record).Client, record, "show-secret", nil).AssertDontSee(secret)
	confirmed := halogentest.WithPasswordConfirmed(client.ActingAs(&ada), &ada)
	halogentest.CallAction(confirmed.From(record).Client, record, "show-secret", nil).AssertSee(secret)

	halogentest.CallAction(confirmed.From(record).Client, record, "change-secret", nil).AssertOK()
	if changed := firstEndpoint(t, ctx); changed.Secret.Value == secret {
		t.Error("the secret is the same")
	}
}

func TestATestShowsItsAnswerAndCountsNoFailure(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	answers(client, httpclienttest.Status(404))
	off := endpoint(t, ctx, nil, partner, "post.published")
	must(t, model.Update(ctx, &off, db.Values{"is_active": false}))
	record := "/admin/webhooks/" + strconv.FormatInt(off.ID, 10)
	ran := halogentest.CallAction(client.ActingAs(&ada).From(record).Client, record, "send-ping", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "The test is on its way. Its answer shows below.")
	if sent := deliveries(t, ctx); len(sent) != 1 || sent[0].Event != "ping" || *sent[0].ResponseStatus != 404 {
		t.Errorf("the deliveries are %+v", sent)
	}
	if stored := firstEndpoint(t, ctx); stored.Failures != 0 {
		t.Errorf("the webhook has %d failures", stored.Failures)
	}
	client.ActingAs(&ada).Get("/admin/webhook-deliveries?filter[event]=ping").AssertOK().AssertProp("records.total", 1)
}

func TestSendAgainKeepsTheBodyAndTheID(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	fake := answers(client, httpclienttest.NewSequence(httpclienttest.Status(500), httpclienttest.Text("Thanks")))
	endpoint(t, ctx, nil, partner, "post.published")
	must(t, event.Dispatch(ctx, hello))
	id := deliveries(t, ctx)[0].ID.String()
	record := "/admin/webhook-deliveries/" + id
	halogentest.CallAction(client.ActingAs(&bao).Client, record, "send-again", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&ada).WithoutRedirects().Client, record, "send-again", nil).AssertFound()

	if delivered := deliveries(t, ctx)[0]; delivered.Status != webhooks.DeliveryDelivered || delivered.Attempts != 2 {
		t.Errorf("the delivery is %+v", delivered)
	}
	sent := fake.Sent()
	if len(sent) != 2 || string(sent[0].Body) != string(sent[1].Body) || sent[0].Header.Get("Webhook-Id") != sent[1].Header.Get("Webhook-Id") {
		t.Fatalf("the calls are %+v", sent)
	}
	client.ActingAs(&bao).Get(record).AssertOK().AssertSee("Thanks").AssertProp("record.payload.type", "post.published")
	client.ActingAs(&bao).Get("/admin/webhook-deliveries?search="+id).AssertOK().AssertProp("records.total", 1)
	client.ActingAs(&bao).Get("/admin/webhook-deliveries?search=hello").AssertOK().AssertProp("records.total", 0)
	client.ActingAs(&eve).Get("/admin/webhook-deliveries").AssertForbidden()
}

func TestPruneDeletesTheDeliveriesOfAMonthAgo(t *testing.T) {
	client := newApp(t, panel(plugin()))
	ctx := client.Context()
	answers(client, httpclienttest.Status(200))
	endpoint(t, ctx, nil, partner, "post.published")
	must(t, event.Dispatch(ctx, hello))
	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseCount("halogen_webhook_deliveries", 1)
	client.Travel(31 * 24 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	client.AssertDatabaseEmpty("halogen_webhook_deliveries").AssertDatabaseEmpty("halogen_webhook_attempts")
}

func TestATenantsEventReachesItsOwnWebhooksAlone(t *testing.T) {
	client := newApp(t, panel(plugin()).Tenant[Publication]())
	ctx := client.Context()
	fake := answers(client, httpclienttest.Status(200))
	first, second := Publication{Slug: "first", Name: "First"}, Publication{Slug: "second", Name: "Second"}
	must(t, model.Create(ctx, &first))
	must(t, model.Create(ctx, &second))
	own := endpoint(t, ctx, new("Publication:"+strconv.FormatInt(first.ID, 10)), partner, "post.published")
	other := endpoint(t, ctx, new("Publication:999"), partner, "post.published")
	must(t, event.Dispatch(ctx, postPublished{ID: 7, Title: "Hello", Publication: first.ID}))
	fake.AssertSentCount(1)
	if sent := deliveries(t, ctx); len(sent) != 1 || sent[0].EndpointID != own.ID {
		t.Fatalf("the deliveries are %+v", sent)
	}
	// An event that names no tenant reaches nobody.
	must(t, event.Dispatch(ctx, hello))
	fake.AssertSentCount(1)

	client.ActingAs(&ada).Get("/admin/first/webhooks").AssertOK().AssertProp("records.total", 1)
	client.ActingAs(&ada).Get("/admin/first/webhooks/" + strconv.FormatInt(other.ID, 10)).AssertNotFound()
	client.ActingAs(&ada).Get("/admin/second/webhook-deliveries").AssertOK().AssertProp("records.total", 0)
}

func receive(t *testing.T, ctx context.Context, name string, payload map[string]any, failure string) webhookclient.WebhookCall {
	t.Helper()
	call := webhookclient.WebhookCall{
		Name: name, URL: "https://app.example/webhooks/mailer", Payload: db.NewJSON(payload),
		Headers: db.NewJSON(http.Header{"X-Mailer": {"a", "b"}}),
	}
	if failure != "" {
		call.Exception = new(db.NewJSON(webhookclient.Exception{Message: failure}))
	}
	must(t, model.Create(ctx, &call))

	return call
}

func TestTheReceivedCallsAreFoundByWhatTheyCarry(t *testing.T) {
	client := newApp(t, panel(plugin().Sender(mailer())))
	ctx := client.Context()
	bounce := receive(t, ctx, "mailer", map[string]any{"type": "bounce", "email": "reader@example.com", "message": map[string]any{"id": "m-7"}}, "")
	receive(t, ctx, "mailer", map[string]any{"type": "open", "email": "other@example.com"}, "")
	receive(t, ctx, "shop", map[string]any{"email": "reader@example.com"}, "The queue is down.")

	for _, search := range []string{"reader@example", "m-7"} {
		client.ActingAs(&bao).Get("/admin/received-webhooks?search="+search).AssertOK().
			AssertProp("records.total", 1).
			AssertProp("records.data.0.event", "bounce").
			AssertProp("records.data.0.sender", "Mailer")
	}
	client.ActingAs(&bao).Get("/admin/received-webhooks?filter[status]=failed").AssertOK().
		AssertProp("records.total", 1).
		AssertProp("records.data.0.sender", "shop")
	client.ActingAs(&bao).Get("/admin/received-webhooks/"+strconv.FormatInt(bounce.ID, 10)).AssertOK().
		AssertProp("record.payload.message.id", "m-7").
		AssertProp("record.headers.X-Mailer", "a, b")
}

func TestAReceivedCallIsProcessedAgainByItsSendersJob(t *testing.T) {
	client := newApp(t, panel(plugin().Sender(mailer())))
	ctx := client.Context()
	fake := queuetest.New(client)
	bounce := receive(t, ctx, "mailer", map[string]any{"type": "bounce"}, "The queue is down.")
	unknown := receive(t, ctx, "shop", map[string]any{}, "")
	again := func(browser *laraveltest.Client, call webhookclient.WebhookCall) {
		halogentest.CallAction(browser.From("/admin/received-webhooks").Client, "/admin/received-webhooks/"+strconv.FormatInt(call.ID, 10), "process-again", nil)
	}
	again(client.ActingAs(&bao), bounce)
	fake.AssertNotPushed[processMailerCall]()
	again(client.ActingAs(&ada), bounce)
	again(client.ActingAs(&ada), unknown)
	fake.AssertPushedTimes[processMailerCall](1)
	fake.AssertPushed(func(job queuetest.Job[processMailerCall]) bool { return job.Job.Call == bounce.ID })
	if stored, err := model.Find[webhookclient.WebhookCall](ctx, bounce.ID); err != nil || stored.Exception != nil {
		t.Errorf("the call is %+v, %v", stored, err)
	}
}
