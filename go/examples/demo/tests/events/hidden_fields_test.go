package events

import (
	"context"
	"encoding/json/v2"
	"maps"
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

func hall(t *testing.T, client *laraveltest.Client, name string) models.Venue {
	t.Helper()
	place := models.Venue{Name: name, Address: "1 Trang Tien", City: "Hanoi", CountryCode: "VN", Capacity: 80}
	if err := model.Create(client.Context(), &place); err != nil {
		t.Fatal(err)
	}

	return place
}

// What VisibleFor and VisibleFunc hide of a record, on each way that it leaves the server: the View page, a row's
// expansion, an action's modal, the timeline, the HTTP API and the MCP server. The Forge hides nothing of its meetups,
// so the resources are these tests', on a panel of their own at /feed.

// The admins alone see what these resources hide.
var adminsAlone = policies.ViewFee

func feed(t *testing.T, resources ...halogen.PanelResource[models.User]) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("feed", policies.ViewPanel).
			Renderer(renderer).
			AccessTokens(admin.AccessTokens).
			ActivityLog(admin.Activity).
			Resources(resources...).
			ResourcesFunc(func(_ halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
				return additions.OpenToAI()
			}).
			API(api.New()).
			MCP(mcp.New()))
	}))
}

// agent is the role's AI client, on the panel's MCP server.
func agent(t *testing.T, client *laraveltest.Client, role models.Role) *halogentest.MCP {
	t.Helper()

	return halogentest.NewMCP(t, client, "feed", "/feed/mcp", tests.Staff(t, client.Context(), role))
}

// reads is the record of key as the role's script and as their AI client read it.
func reads(t *testing.T, client *laraveltest.Client, role models.Role, resource string, key int64) map[string]map[string]any {
	t.Helper()
	script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role))

	return map[string]map[string]any{
		"script": script.Get(resource, key).AssertOK().JSON[map[string]any](),
		"AI client": agent(t, client, role).Tool("get-record", map[string]any{"resource": resource, "key": key}).AssertOK().
			Structured[struct {
			Attributes map[string]any `json:"attributes"`
		}]().Attributes,
	}
}

func hiding(slug string) *halogen.Resource[models.Meetup, models.User] {
	return creating(slug).WithoutCreatePage()
}

func creating(slug string) *halogen.Resource[models.Meetup, models.User] {
	return panels.NewResource[models.Meetup]().Slug(slug).
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup,
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
}

// Lan Phan gives the keynote, and Marco Rossi a talk.
func lineUp(t *testing.T, client *laraveltest.Client) *models.Meetup {
	t.Helper()
	speaker := func(name, topic, email string, keynote bool) models.Speaker {
		return models.Speaker{Name: name, Topic: topic, Minutes: 30, Email: &email, Keynote: keynote}
	}
	meetup := &models.Meetup{
		Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour),
		Price: new(int64(150000)), Capacity: new(int32(80)), ReservedSeats: 8,
		Speakers: db.NewJSON([]models.Speaker{
			speaker("Lan Phan", "Shipping Rust", "lan.phan@example.net", true),
			speaker("Marco Rossi", "Observability", "marco.rossi@example.net", false),
		}),
	}
	if err := model.Create(client.Context(), meetup); err != nil {
		t.Fatal(err)
	}

	return meetup
}

// A speaker's email is the admins' alone, and their topic shows for a keynote.
func speakersEntry(m *models.Meetup) *entries.RepeatableEntry {
	return entries.NewRepeatableEntry(&m.Speakers).
		Schema(func(s *models.Speaker) []form.Component {
			return []form.Component{
				entries.NewTextEntry(&s.Name),
				entries.NewTextEntry(&s.Email).VisibleFor(adminsAlone),
				entries.NewTextEntry(&s.Topic).VisibleFunc(func(s *models.Speaker) bool { return s.Keynote }),
			}
		}).
		Table(entries.NewTableColumn("Name"), entries.NewTableColumn("Email"), entries.NewTableColumn("Topic"))
}

// Announce shows the speakers in its modal.
type Announce struct{}

func (Announce) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Content(func(m *models.Meetup) *entries.Infolist { return entries.New(speakersEntry(m)) })
}

func (Announce) Authorize(context.Context, *models.User, *models.Meetup) error { return nil }

func (Announce) Handle(context.Context, *models.Meetup, *models.User, struct{}) (*action.Result, error) {
	return action.Success("Announced."), nil
}

func TestARepeatableEntryHidesAFieldOfItsItemsOnEveryWayOut(t *testing.T) {
	client := feed(t, hiding("line-ups").
		Table(func(m *models.Meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title)).Expand(entries.New(speakersEntry(m)))
		}).
		Infolist(func(m *models.Meetup) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&m.Title), speakersEntry(m))
		}).
		RecordActions(action.NewRecordAction(Announce{})).
		API(func(*models.Meetup) *api.Access { return api.NewReadAccess() }))
	meetup := lineUp(t, client)
	list := "/feed/line-ups"
	page := list + "/" + itoa(meetup.ID)
	type component struct {
		Name  string `json:"name"`
		Table []struct {
			Label string `json:"label"`
		} `json:"table"`
	}

	for role, want := range map[models.Role]struct {
		columns []string
		values  string
	}{
		models.RoleAdmin: {
			[]string{"Name", "Email", "Topic"},
			`[{"email":"lan.phan@example.net","name":"Lan Phan","topic":"Shipping Rust"},{"email":"marco.rossi@example.net","name":"Marco Rossi"}]`,
		},
		models.RoleEditor: {[]string{"Name", "Topic"}, `[{"name":"Lan Phan","topic":"Shipping Rust"},{"name":"Marco Rossi"}]`},
	} {
		browser := tests.As(t, client, role).WithoutRedirects()
		view, listed := browser.Get(page).AssertOK(), browser.Get(list).AssertOK()
		for way, components := range map[string][]component{
			"the View page":     view.Prop[[]component]("resource.infolist.components"),
			"a row's expansion": listed.Prop[[]component]("resource.table.expansion.components"),
		} {
			at := slices.IndexFunc(components, func(c component) bool { return c.Name == "speakers" })
			if at < 0 {
				t.Fatalf("%s has no speakers: %+v", way, components)
			}
			var columns []string
			for _, column := range components[at].Table {
				columns = append(columns, column.Label)
			}
			if !slices.Equal(columns, want.columns) {
				t.Errorf("%s heads the speakers with %v for the %s, not %v", way, columns, role, want.columns)
			}
		}

		script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role))
		modal := halogentest.ActionModal(t, browser, list, "announce", meetup.ID)
		if modal.Content == nil {
			t.Fatal("the modal has no content")
		}
		for way, speakers := range map[string][]schema.EntryStates{
			"the View page":     view.Prop[[]schema.EntryStates]("record.speakers"),
			"a row's expansion": statesIn(t, browser.Get(page + "/expansion").AssertOK().JSON[schema.EntryStates]()),
			"an action's modal": statesIn(t, *modal.Content),
			"the HTTP API's record": script.Get("line-ups", meetup.ID).AssertOK().JSON[struct {
				Speakers []schema.EntryStates `json:"speakers"`
			}]().Speakers,
			"the MCP server's record": agent(t, client, role).Tool("get-record", map[string]any{"resource": "line-ups", "key": meetup.ID}).AssertOK().
				Structured[struct {
				Attributes struct {
					Speakers []schema.EntryStates `json:"speakers"`
				} `json:"attributes"`
			}]().Attributes.Speakers,
		} {
			values := make([]any, len(speakers))
			for i, speaker := range speakers {
				values[i] = speaker.Values
			}
			if read, err := json.Marshal(values, json.Deterministic(true)); err != nil || string(read) != want.values {
				t.Errorf("%s shows the %s %s, not %s: %v", way, role, read, want.values, err)
			}
		}
	}
}

func statesIn(t *testing.T, states schema.EntryStates) []schema.EntryStates {
	t.Helper()
	var speakers []schema.EntryStates
	if err := json.Unmarshal(states.Values["speakers"], &speakers); err != nil {
		t.Fatal(err)
	}

	return speakers
}

// evening is a meetup as a feed reads it, with fields that another part of the panel each shows to the admins alone.
type evening struct {
	ID            int64            `json:"id"`
	Title         string           `json:"title"`
	Price         *int64           `json:"price"`
	Capacity      *int32           `json:"capacity"`
	ReservedSeats int32            `json:"reserved_seats"`
	Keywords      *string          `json:"keywords"`
	Speakers      []models.Speaker `json:"speakers"`
}

func TestARepresentationLeavesOutWhatEachPartHidesOfARecordAndItsLists(t *testing.T) {
	client := feed(t, hiding("evenings").
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title), form.NewTextInput(&m.Capacity), form.NewRepeater(&m.Speakers).
				Schema(func(s *models.Speaker) []form.Component {
					return []form.Component{form.NewTextInput(&s.Name), form.NewTextInput(&s.Email).VisibleFor(adminsAlone)}
				}))
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title), table.NewTextColumn(&m.Price).VisibleFor(adminsAlone)).
				Expand(entries.New(entries.NewTextEntry(&m.Title), entries.NewTextEntry(&m.ReservedSeats).VisibleFor(adminsAlone)))
		}).
		Lenses(halogen.For[models.User]().NewLens[models.Meetup]("by-keyword").Table(func(m *models.Meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title), table.NewTextColumn(&m.Keywords).VisibleFor(adminsAlone))
		})).
		Infolist(func(m *models.Meetup) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&m.Title),
				entries.NewTextEntry(&m.Capacity).VisibleFor(adminsAlone),
				entries.NewRepeatableEntry(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
					return []form.Component{entries.NewTextEntry(&s.Name), entries.NewTextEntry(&s.Topic).VisibleFor(adminsAlone)}
				}),
			)
		}).
		API(func(*models.Meetup) *api.Access {
			return api.NewReadAccess().Representation(func(m *models.Meetup) evening {
				return evening{m.ID, m.Title, m.Price, m.Capacity, m.ReservedSeats, m.Keywords, m.Speakers.V}
			})
		}))
	meetup := lineUp(t, client)

	for role, want := range map[models.Role][2][]string{
		models.RoleAdmin: {
			{"capacity", "id", "keywords", "price", "reserved_seats", "speakers", "title"},
			{"email", "github", "headshot", "keynote", "minutes", "name", "topic"},
		},
		models.RoleEditor: {{"id", "speakers", "title"}, {"github", "headshot", "keynote", "minutes", "name"}},
	} {
		script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role))
		listed := func(query string) map[string]any {
			rows := script.Request(http.MethodGet, "/evenings?per_page=50"+query, nil).AssertOK().JSON[struct {
				Data []map[string]any `json:"data"`
			}]().Data
			at := slices.IndexFunc(rows, func(read map[string]any) bool { return read["title"] == meetup.Title })
			if at < 0 {
				t.Fatalf("the list lacks the evening with %q", query)
			}

			return rows[at]
		}
		for place, read := range map[string]map[string]any{
			"the record": script.Get("evenings", meetup.ID).AssertOK().JSON[map[string]any](),
			"the list":   listed(""),
			"the lens":   listed("&lens=by-keyword"),
		} {
			if fields := slices.Sorted(maps.Keys(read)); !slices.Equal(fields, want[0]) {
				t.Errorf("the %s's script reads %v of %s, not %v", role, fields, place, want[0])
			}
			if fields := fieldsOfASpeaker(t, read); !slices.Equal(fields, want[1]) {
				t.Errorf("the %s's script reads %v of a speaker in %s, not %v", role, fields, place, want[1])
			}
		}
	}
}

func fieldsOfASpeaker(t *testing.T, read map[string]any) []string {
	t.Helper()
	speakers, _ := read["speakers"].([]any)
	if len(speakers) != 2 {
		t.Fatalf("the speakers are %v", read["speakers"])
	}
	speaker, _ := speakers[0].(map[string]any)

	return slices.Sorted(maps.Keys(speaker))
}

// A resource without an infolist shows its form on the View page. A program that some field is kept from reads the
// record again, from the model.
func TestAProgramReadsNoFieldThatTheFormHidesFromItsUser(t *testing.T) {
	for name, without := range map[string]func(m *models.Meetup) []any{
		"the whole resource":         func(*models.Meetup) []any { return nil },
		"a resource without a field": func(m *models.Meetup) []any { return []any{&m.ReservedSeats} },
	} {
		t.Run(name, func(t *testing.T) {
			client := feed(t, hiding("bookings").
				Form(func(m *models.Meetup) *form.Form {
					return form.New(form.NewTextInput(&m.Title), form.NewTextInput(&m.Price).VisibleFor(adminsAlone), form.NewRepeater(&m.Speakers).
						Schema(func(s *models.Speaker) []form.Component {
							return []form.Component{form.NewTextInput(&s.Name), form.NewTextInput(&s.Email).VisibleFor(adminsAlone)}
						}))
				}).
				API(func(m *models.Meetup) *api.Access { return api.NewReadAccess().WithoutFields(without(m)...) }).
				AI(func(m *models.Meetup) *ai.Access { return ai.NewReadAccess().WithoutFields(without(m)...) }))
			meetup := lineUp(t, client)
			for role, sees := range map[models.Role]bool{models.RoleAdmin: true, models.RoleEditor: false} {
				for program, read := range reads(t, client, role, "bookings", meetup.ID) {
					_, price := read["price"]
					if email := slices.Contains(fieldsOfASpeaker(t, read), "email"); price != sees || email != sees {
						t.Errorf("the %s's %s reads the price: %v, and a speaker's email: %v", role, program, price, email)
					}
				}
			}
		})
	}
}

// The View page masks the price, which the form hides from an editor, the reserved seats, which no other part shows, and
// each speaker's email.
func TestAProgramNeverReadsTheColumnThatAComputedEntryMasks(t *testing.T) {
	masked := func(context.Context, *models.Meetup) string { return "On request" }
	for name, test := range map[string]struct {
		without func(m *models.Meetup) []any
		want    any
	}{
		"the whole resource":         {func(*models.Meetup) []any { return nil }, "On request"},
		"a resource without a field": {func(m *models.Meetup) []any { return []any{&m.Capacity} }, nil},
	} {
		t.Run(name, func(t *testing.T) {
			client := feed(t, hiding("tickets").
				Form(func(m *models.Meetup) *form.Form {
					return form.New(form.NewTextInput(&m.Title), form.NewTextInput(&m.Price).VisibleFor(adminsAlone))
				}).
				Infolist(func(m *models.Meetup) *entries.Infolist {
					return entries.New(
						entries.NewTextEntry(&m.Title),
						entries.NewComputedTextEntry("price", masked),
						entries.NewComputedTextEntry("reserved_seats", masked),
						entries.NewRepeatableEntry(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
							return []form.Component{
								entries.NewTextEntry(&s.Name),
								entries.NewComputedTextEntry("email", func(context.Context, *models.Speaker) string { return "On request" }),
							}
						}),
					)
				}).
				API(func(m *models.Meetup) *api.Access { return api.NewReadAccess().WithoutFields(test.without(m)...) }).
				AI(func(m *models.Meetup) *ai.Access { return ai.NewReadAccess().WithoutFields(test.without(m)...) }))
			meetup := lineUp(t, client)
			for _, role := range []models.Role{models.RoleAdmin, models.RoleEditor} {
				for program, read := range reads(t, client, role, "tickets", meetup.ID) {
					if read["title"] != meetup.Title || read["price"] != test.want || read["reserved_seats"] != test.want {
						t.Errorf("the %s's %s reads %v", role, program, read)
					}
					speakers, err := json.Marshal(read["speakers"])
					if err != nil || !strings.Contains(string(speakers), "Lan Phan") || strings.Contains(string(speakers), "lan.phan@example.net") {
						t.Errorf("the %s's %s reads the speakers %s: %v", role, program, speakers, err)
					}
				}
			}
		})
	}
}

func venues() *halogen.Resource[models.Venue, models.User] {
	return panels.NewResource[models.Venue]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Venue]{
			ViewAny: policies.ViewAnyVenues, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name)) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
}

func rooftopLoft(t *testing.T, client *laraveltest.Client) models.Venue {
	t.Helper()
	loft := models.Venue{Name: "The rooftop loft", City: "Hanoi", Address: "1 Tràng Tiền", CountryCode: "VN", Capacity: 40}
	if err := model.Create(client.Context(), &loft); err != nil {
		t.Fatal(err)
	}

	return loft
}

// A relationship leads an AI client to the related record, so the venue stays out with the field that holds its key.
func TestAnAIClientFollowsNoRelationshipThatThePanelHidesFromItsUser(t *testing.T) {
	client := feed(t, venues(), hiding("rooms").
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title), form.NewTextInput(&m.VenueID))
		}).
		Infolist(func(m *models.Meetup) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&m.Title), entries.NewTextEntry(&m.VenueID).VisibleFor(adminsAlone))
		}))
	meetup := lineUp(t, client)
	loft := rooftopLoft(t, client)
	if err := model.Update(client.Context(), meetup, db.Values{"venue_id": loft.ID}); err != nil {
		t.Fatal(err)
	}

	for role, want := range map[models.Role][]string{models.RoleAdmin: {"venue_id of venues " + itoa(loft.ID)}, models.RoleEditor: nil} {
		read := agent(t, client, role).Tool("get-record", map[string]any{"resource": "rooms", "key": meetup.ID}).AssertOK().
			Structured[struct {
			Related []struct {
				Field    string `json:"field"`
				Resource string `json:"resource"`
				Key      string `json:"key"`
			} `json:"related"`
		}]()
		var related []string
		for _, of := range read.Related {
			related = append(related, of.Field+" of "+of.Resource+" "+of.Key)
		}
		if !slices.Equal(related, want) {
			t.Errorf("the %s's AI client follows %v, not %v", role, related, want)
		}
	}
}

// The View page shows the capacity of a meetup with a price, a speaker's topic for a keynote, and their email
// masked.
func TestAProgramReadsNoMoreThanAVisibleFuncShows(t *testing.T) {
	for name, test := range map[string]struct {
		access  func(m *models.Meetup) *api.Access
		clients []string
		second  []string
		refused []string
	}{
		"a resource without a field": {
			func(m *models.Meetup) *api.Access { return api.NewReadAccess().WithoutFields(&m.ReservedSeats) },
			[]string{"script", "AI client"},
			[]string{"github", "headshot", "keynote", "minutes", "name"},
			[]string{"id", "speakers", "title"},
		},
		"a representation": {
			func(*models.Meetup) *api.Access {
				return api.NewReadAccess().Representation(func(m *models.Meetup) evening {
					return evening{m.ID, m.Title, m.Price, m.Capacity, m.ReservedSeats, m.Keywords, m.Speakers.V}
				})
			},
			[]string{"script"},
			[]string{"email", "github", "headshot", "keynote", "minutes", "name"},
			[]string{"id", "keywords", "price", "reserved_seats", "speakers", "title"},
		},
	} {
		t.Run(name, func(t *testing.T) {
			client := feed(t, hiding("evenings").
				Infolist(func(m *models.Meetup) *entries.Infolist {
					return entries.New(
						entries.NewTextEntry(&m.Title),
						entries.NewTextEntry(&m.Capacity).VisibleFunc(func(m *models.Meetup) bool { return m.Price != nil }),
						entries.NewRepeatableEntry(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
							return []form.Component{
								entries.NewTextEntry(&s.Name),
								entries.NewTextEntry(&s.Topic).VisibleFunc(func(s *models.Speaker) bool { return s.Keynote }),
								entries.NewComputedTextEntry("email", func(context.Context, *models.Speaker) string { return "On request" }),
							}
						}),
					)
				}).
				API(test.access).
				AI(func(m *models.Meetup) *ai.Access { return ai.NewReadAccess().WithoutFields(&m.ReservedSeats) }))
			meetup := lineUp(t, client)
			priced := reads(t, client, models.RoleAdmin, "evenings", meetup.ID)
			for _, program := range test.clients {
				read := priced[program]
				if read["capacity"] != 80.0 {
					t.Errorf("the %s reads the capacity of a meetup with a price as %v", program, read["capacity"])
				}
				speakers, _ := read["speakers"].([]any)
				if len(speakers) != 2 {
					t.Fatalf("the %s reads the speakers %v", program, read["speakers"])
				}
				keynote, _ := speakers[0].(map[string]any)
				talk, _ := speakers[1].(map[string]any)
				if fields := slices.Sorted(maps.Keys(talk)); keynote["topic"] != "Shipping Rust" || !slices.Equal(fields, test.second) {
					t.Errorf("the %s reads the keynote %v, and %v of the talk, not %v", program, keynote, fields, test.second)
				}
			}

			if err := model.Update(client.Context(), meetup, db.Values{"price": nil}); err != nil {
				t.Fatal(err)
			}
			free := reads(t, client, models.RoleAdmin, "evenings", meetup.ID)
			for _, program := range test.clients {
				if fields := slices.Sorted(maps.Keys(free[program])); !slices.Equal(fields, test.refused) {
					t.Errorf("the %s reads %v of a free meetup, not %v", program, fields, test.refused)
				}
			}
		})
	}
}

// The View page shows the capacity of a meetup at a venue in Hanoi, and the reserved seats of one with a programme, which
// the form holds. A list's records load neither for their table.
func TestAVisibleFuncReadsTheRelationshipsOfOneRecordAndOfAList(t *testing.T) {
	meetups := hiding("evenings").
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title), form.NewHasManyRepeater(&m.AgendaItems).Schema(func(a *models.AgendaItem) []form.Component {
				return []form.Component{form.NewTextInput(&a.Title).Required(), form.NewTimePicker(&a.StartsAt).Required()}
			}))
		}).
		Infolist(func(m *models.Meetup) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&m.Title),
				entries.NewTextEntry(&m.Venue.Name),
				entries.NewTextEntry(&m.Capacity).VisibleFunc(func(m *models.Meetup) bool { return m.Venue != nil && m.Venue.City == "Hanoi" }),
				entries.NewTextEntry(&m.ReservedSeats).VisibleFunc(func(m *models.Meetup) bool { return len(m.AgendaItems) > 0 }),
			)
		}).
		API(func(*models.Meetup) *api.Access {
			return api.NewReadAccess().Representation(func(m *models.Meetup) evening {
				return evening{m.ID, m.Title, m.Price, m.Capacity, m.ReservedSeats, m.Keywords, m.Speakers.V}
			})
		}).
		AI(func(m *models.Meetup) *ai.Access { return ai.NewReadAccess().WithoutFields(&m.Level) })
	client := feed(t, venues(), meetups, admin.AgendaItems(meetups))
	ctx := client.Context()
	hanoi, _ := programme(t, ctx, "Rust Hanoi", "Opening talk")
	online, _ := programme(t, ctx, "Rust online")
	loft := rooftopLoft(t, client)
	for meetup, values := range map[*models.Meetup]db.Values{
		&hanoi:  {"venue_id": loft.ID, "capacity": 80, "reserved_seats": 8},
		&online: {"capacity": 500, "reserved_seats": 20},
	} {
		if err := model.Update(ctx, meetup, values); err != nil {
			t.Fatal(err)
		}
	}

	script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, ctx, models.RoleAdmin))
	listed := script.Request(http.MethodGet, "/evenings?per_page=50", nil).AssertOK().JSON[struct {
		Data []map[string]any `json:"data"`
	}]().Data
	for id, shown := range map[int64]bool{hanoi.ID: true, online.ID: false} {
		ways := reads(t, client, models.RoleAdmin, "evenings", id)
		ways["View page"] = tests.As(t, client, models.RoleAdmin).Get("/feed/evenings/" + itoa(id)).AssertOK().Prop[map[string]any]("record")
		at := slices.IndexFunc(listed, func(read map[string]any) bool { return read["id"] == float64(id) })
		if at < 0 {
			t.Fatalf("the list lacks the meetup %d", id)
		}
		ways["script's list"] = listed[at]
		for way, read := range ways {
			_, capacity := read["capacity"]
			_, seats := read["reserved_seats"]
			if capacity != shown || seats != shown {
				t.Errorf("the %s shows the capacity: %v, and the reserved seats: %v, of the meetup %d, not %v", way, capacity, seats, id, shown)
			}
		}
	}
}

// The View page shows the reading time of a post that an editor wrote. A moderator may list no staff, and the desk's
// panel lists the editors alone, so their posts' writers are missing where the rule reads them. A lens's query loads the
// writer whom its expansion's rule for the fee reads, which no other read of the post does.
func TestARepresentationAsksNoVisibleFuncWhoseRelationshipIsMissing(t *testing.T) {
	type article struct {
		ID          int64  `json:"id"`
		Title       string `json:"title"`
		ReadingTime *int32 `json:"reading_time"`
		Fee         *int64 `json:"fee"`
	}
	byAnEditor := func(p *models.Post) bool { return p.User.Role == models.RoleEditor }
	for name, test := range map[string]struct {
		reader models.Role
		desk   bool
		shown  bool
	}{
		"an editor":                      {models.RoleEditor, false, true},
		"a moderator":                    {models.RoleModerator, false, false},
		"an editor who lists no writers": {models.RoleEditor, true, true},
	} {
		t.Run(name, func(t *testing.T) {
			staff := panels.NewResource[models.User]().Slug("staff").WithoutCreatePage().WithoutEditPage().
				Policy(Policy[models.User]{
					ViewAny: policies.ViewAnyStaff, View: policies.ViewStaffMember, Create: policies.InviteStaff, Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
				}).
				Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
			if test.desk {
				staff.Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
					return query.WhereEq("role", models.RoleEditor)
				})
			}
			titles := func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title).Searchable()) }
			client := feed(t, staff, panels.NewResource[models.Post]().WithoutCreatePage().WithoutEditPage().
				Policy(Policy[models.Post]{
					ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, View: policies.ViewPost, Update: policies.UpdatePost, Delete: policies.DeletePost,
				}).
				Table(titles).
				Lenses(panels.NewLens[models.Post]("by-editors").
					Table(func(p *models.Post) *table.Table {
						return titles(p).Expand(entries.New(entries.NewTextEntry(&p.Fee).VisibleFunc(byAnEditor)))
					}).
					Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
						return query.With("user")
					})).
				Infolist(func(p *models.Post) *entries.Infolist {
					return entries.New(entries.NewTextEntry(&p.User.Name), entries.NewTextEntry(&p.ReadingTime).VisibleFunc(byAnEditor))
				}).
				API(func(*models.Post) *api.Access {
					return api.NewReadAccess().Representation(func(p *models.Post) article { return article{p.ID, p.Title, p.ReadingTime, p.Fee} })
				}))
			ctx := client.Context()
			want := map[int64][]string{}
			for writer, shown := range map[models.Role]bool{models.RoleEditor: test.shown, models.RoleContributor: false} {
				title := "Reading aloud, by the " + string(writer)
				post := models.Post{
					PublicationID: 1, UserID: tests.Staff(t, ctx, writer).ID, Title: title, Slug: models.Slug(title),
					Stage: models.StageInReview, Content: new("<p>Begin small.</p>"), ReadingTime: new(int32(4)), Fee: new(int64(1500000)),
				}
				if err := model.Create(ctx, &post); err != nil {
					t.Fatal(err)
				}
				want[post.ID] = []string{"id", "title"}
				if shown {
					want[post.ID] = []string{"id", "reading_time", "title"}
				}
			}

			script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, ctx, test.reader))
			for _, path := range []string{"/posts?search=Reading+aloud", "/posts?search=Reading+aloud&lens=by-editors"} {
				listed := script.Request(http.MethodGet, path, nil).AssertOK().JSON[struct {
					Data []map[string]any `json:"data"`
				}]().Data
				if len(listed) != len(want) {
					t.Fatalf("%s lists %v", path, listed)
				}
				for _, read := range listed {
					id, _ := read["id"].(float64)
					if fields := slices.Sorted(maps.Keys(read)); !slices.Equal(fields, want[int64(id)]) {
						t.Errorf("%s shows %v of the post %v, not %v", path, fields, id, want[int64(id)])
					}
				}
			}
			for id, fields := range want {
				read := script.Get("posts", id).AssertOK().JSON[map[string]any]()
				if shown := slices.Sorted(maps.Keys(read)); !slices.Equal(shown, fields) {
					t.Errorf("the post %d shows %v, not %v", id, shown, fields)
				}
			}
		})
	}
}

// The board may read a post and not edit it. Its form has no rule for the fee, which the View page shows to the admins
// alone, and its slug stands beside an entry of the same name that the admins alone see.
func TestAnEntryThatHidesAFieldTakesItOutOfTheTimelineAndARepresentation(t *testing.T) {
	type priced struct {
		ID    int64  `json:"id"`
		Title string `json:"title"`
		Slug  string `json:"slug"`
		Fee   *int64 `json:"fee"`
	}
	client := feed(t, panels.NewResource[models.Post]().WithoutCreatePage().
		Policy(Policy[models.Post]{
			ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, View: policies.ViewPost, Update: policies.UpdatePost, Delete: policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title),
				form.NewTextInput(&p.Slug),
				form.NewTextInput(&p.Fee),
				form.NewSection("Planning").VisibleFor(adminsAlone).Schema(entries.NewTextEntry(&p.Slug)),
			)
		}).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		Infolist(func(p *models.Post) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&p.Title), entries.NewTextEntry(&p.Fee).VisibleFor(adminsAlone))
		}).
		API(func(*models.Post) *api.Access {
			return api.NewReadAccess().Representation(func(p *models.Post) priced { return priced{p.ID, p.Title, p.Slug, p.Fee} })
		}))
	const page = "/feed/posts/2"
	tests.As(t, client, models.RoleViewer).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(page, map[string]any{"title": "Not theirs to write"})
	halogentest.AssertActivityNotLogged(t, client.Context(), admin.Activity, "/feed", "posts", 2)
	tests.As(t, client, models.RoleAdmin).WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(page, map[string]any{"title": "The compiler handbook", "fee": 1500000}).AssertFound()

	for role, want := range map[models.Role]struct {
		fee    bool
		fields []string
	}{
		models.RoleViewer: {false, []string{"id", "slug", "title"}},
		models.RoleAdmin:  {true, []string{"fee", "id", "slug", "title"}},
	} {
		timeline := tests.As(t, client, role).Get(page).AssertOK().ReloadOnly("activity").AssertOK()
		changed := map[string]string{}
		for _, change := range timeline.Prop[[]schema.ActivityChange]("activity.data.0.changes") {
			changed[change.Field] = string(change.New)
		}
		if _, ok := changed["fee"]; changed["title"] != `"The compiler handbook"` || ok != want.fee || strings.Contains(timeline.Body, "1500000") != want.fee {
			t.Errorf("the %s's timeline shows %v", role, changed)
		}
		script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role))
		listed := script.Index("posts").AssertOK().JSON[struct {
			Data []map[string]any `json:"data"`
		}]().Data
		if len(listed) == 0 {
			t.Fatal("the list is empty")
		}
		for _, read := range []map[string]any{script.Get("posts", 2).AssertOK().JSON[map[string]any](), listed[0]} {
			if fields := slices.Sorted(maps.Keys(read)); !slices.Equal(fields, want.fields) {
				t.Errorf("the %s's script reads %v, not %v", role, fields, want.fields)
			}
		}
	}
}

// A meetup's form edits its venue, whose phone number the admins alone see.
func TestEveryWayOutHidesAFieldOfTheRelatedRecordThatALayoutEdits(t *testing.T) {
	type hosted struct {
		ID    int64         `json:"id"`
		Title string        `json:"title"`
		Venue *models.Venue `json:"venue"`
	}
	venues := func() *halogen.Resource[models.Venue, models.User] {
		return panels.NewResource[models.Venue]().WithoutCreatePage().
			Policy(Policy[models.Venue]{
				ViewAny: policies.ViewAnyVenues, View: policies.ViewVenue, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
			}).
			Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
	}
	for name, access := range map[string]struct {
		api func(m *models.Meetup) *api.Access
		ai  func(m *models.Meetup) *ai.Access
	}{
		"the whole resource": {
			func(*models.Meetup) *api.Access { return api.NewReadAccess() },
			func(*models.Meetup) *ai.Access { return ai.NewReadAccess() },
		},
		"a resource without a field": {
			func(m *models.Meetup) *api.Access { return api.NewReadAccess().WithoutFields(&m.ReservedSeats) },
			func(m *models.Meetup) *ai.Access { return ai.NewReadAccess().WithoutFields(&m.ReservedSeats) },
		},
		"a representation": {
			func(*models.Meetup) *api.Access {
				return api.NewReadAccess().Representation(func(m *models.Meetup) hosted { return hosted{m.ID, m.Title, m.Venue} })
			},
			func(*models.Meetup) *ai.Access { return ai.NewReadAccess() },
		},
	} {
		t.Run(name, func(t *testing.T) {
			client := feed(t, venues(), hiding("gatherings").
				Form(func(m *models.Meetup) *form.Form {
					return form.New(form.NewTextInput(&m.Title), form.NewGroup().Relationship(&m.Venue, func(v *models.Venue) []form.Component {
						return []form.Component{
							form.NewTextInput(&v.Name).Required(),
							form.NewTextInput(&v.Address).Required(),
							form.NewTextInput(&v.City).Required(),
							form.NewTextInput(&v.CountryCode).Required(),
							form.NewTextInput(&v.Capacity).Required(),
							form.NewTextInput(&v.Phone).VisibleFor(adminsAlone),
						}
					}))
				}).
				API(access.api).AI(access.ai))
			venue := hall(t, client, "The Barn")
			meetup := lineUp(t, client)
			if err := model.Update(client.Context(), meetup, db.Values{"venue_id": venue.ID}); err != nil {
				t.Fatal(err)
			}
			page := "/feed/gatherings/" + itoa(meetup.ID)
			const phone = "+84 24 3936 0000"
			tests.As(t, client, models.RoleAdmin).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(page, map[string]any{"venue": map[string]any{
				"id": venue.ID, "name": "The Old Barn", "address": venue.Address, "city": venue.City,
				"country_code": venue.CountryCode, "capacity": venue.Capacity, "phone": phone,
			}}).AssertFound()

			for role, sees := range map[models.Role]bool{models.RoleAdmin: true, models.RoleEditor: false} {
				view := tests.As(t, client, role).Get(page).AssertOK()
				timeline := view.ReloadOnly("activity").AssertOK()
				changed := map[string]bool{}
				for _, change := range timeline.Prop[[]schema.ActivityChange]("activity.data.0.changes") {
					changed[change.Field] = true
				}
				if !changed["venue.name"] || changed["venue.phone"] != sees {
					t.Errorf("the %s's timeline shows changes of %v", role, changed)
				}
				for place, body := range map[string]string{"the View page": view.Body, "the timeline": timeline.Body} {
					if !strings.Contains(body, "The Old Barn") || strings.Contains(body, phone) != sees {
						t.Errorf("%s shows the %s %s", place, role, body)
					}
				}
				for program, read := range reads(t, client, role, "gatherings", meetup.ID) {
					venue, _ := read["venue"].(map[string]any)
					if _, ok := venue["phone"]; venue["name"] != "The Old Barn" || ok != sees {
						t.Errorf("the %s's %s reads the venue %v", role, program, venue)
					}
				}
			}
		})
	}
}

// A meetup's form edits its venue, which the editors may neither edit nor view, though they may book another. The
// representation holds the venue as the record does, and what the rule for the capacity reads loads without it, as the
// venues' list leaves it out.
func TestARepresentationLeavesOutTheRelatedRecordThatAPolicyRefuses(t *testing.T) {
	type hosted struct {
		ID    int64         `json:"id"`
		Title string        `json:"title"`
		Venue *models.Venue `json:"venue"`
	}
	admins := func(*models.Venue) auth.Ability[models.User] {
		return func(_ context.Context, user *models.User) error { return auth.Allow(user.IsAdmin()) }
	}
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().
		Policy(Policy[models.Venue]{
			ViewAny: policies.ViewAnyVenues, View: admins, Create: policies.ViewAnyVenues, Update: admins, Delete: policies.DeleteVenue,
		}).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Venue], user *models.User) (*model.Builder[models.Venue], error) {
			return query.WhereEqIf(!user.IsAdmin(), "id", 0), nil
		}).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
	client := feed(t, venues, hiding("gatherings").
		Scope(func(query *model.Builder[models.Meetup]) *model.Builder[models.Meetup] {
			return query.With("venue")
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title), form.NewGroup().Relationship(&m.Venue, func(v *models.Venue) []form.Component {
				return []form.Component{
					form.NewTextInput(&v.Name).Required(),
					form.NewTextInput(&v.Address).Required(),
					form.NewTextInput(&v.City).Required(),
					form.NewTextInput(&v.CountryCode).Required(),
					form.NewTextInput(&v.Capacity).Required(),
				}
			}))
		}).
		Infolist(func(m *models.Meetup) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&m.Venue.Name),
				entries.NewTextEntry(&m.Capacity).VisibleFunc(func(m *models.Meetup) bool { return m.Venue != nil }),
			)
		}).
		API(func(*models.Meetup) *api.Access {
			return api.NewReadAccess().Representation(func(m *models.Meetup) hosted { return hosted{m.ID, m.Title, m.Venue} })
		}))
	venue := hall(t, client, "The Barn")
	meetup := lineUp(t, client)
	if err := model.Update(client.Context(), meetup, db.Values{"venue_id": venue.ID}); err != nil {
		t.Fatal(err)
	}

	for role, want := range map[models.Role][]string{models.RoleAdmin: {"id", "title", "venue"}, models.RoleEditor: {"id", "title"}} {
		script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role))
		listed := script.Request(http.MethodGet, "/gatherings?per_page=50", nil).AssertOK().JSON[struct {
			Data []map[string]any `json:"data"`
		}]().Data
		at := slices.IndexFunc(listed, func(read map[string]any) bool { return read["id"] == float64(meetup.ID) })
		if at < 0 {
			t.Fatal("the list lacks the meetup")
		}
		for place, read := range map[string]map[string]any{
			"the record": script.Get("gatherings", meetup.ID).AssertOK().JSON[map[string]any](),
			"the list":   listed[at],
		} {
			if fields := slices.Sorted(maps.Keys(read)); !slices.Equal(fields, want) {
				t.Errorf("the %s's script reads %v of %s, not %v", role, fields, place, want)
			}
		}
	}
}

// A meetup's form holds its whole programme, and the agenda's resource lists the confirmed slots alone, which are those
// that a read shows. The record's tag is the edit page's version, so it covers the others too.
func TestARecordsTagCoversTheRelatedRecordsThatItsReadLeavesOut(t *testing.T) {
	for name, access := range map[string]*api.Access{
		"the whole resource": api.NewReadAccess().Update(),
		"a representation": api.NewReadAccess().Update().Representation(func(m *models.Meetup) evening {
			return evening{m.ID, m.Title, m.Price, m.Capacity, m.ReservedSeats, m.Keywords, m.Speakers.V}
		}),
	} {
		t.Run(name, func(t *testing.T) {
			evenings := hiding("evenings").
				Form(func(m *models.Meetup) *form.Form {
					return form.New(form.NewTextInput(&m.Title), form.NewHasManyRepeater(&m.AgendaItems).Schema(func(a *models.AgendaItem) []form.Component {
						return []form.Component{form.NewTextInput(&a.Title).Required(), form.NewTimePicker(&a.StartsAt).Required()}
					}))
				}).
				Infolist(func(m *models.Meetup) *entries.Infolist {
					return entries.New(
						entries.NewTextEntry(&m.Title).VisibleFunc(func(m *models.Meetup) bool { return len(m.AgendaItems) > 0 }),
						entries.NewRelationshipRepeatableEntry(&m.AgendaItems).Schema(func(a *models.AgendaItem) []form.Component {
							return []form.Component{entries.NewTextEntry(&a.Title)}
						}),
					)
				}).
				API(func(*models.Meetup) *api.Access { return access })
			client := feed(t, evenings, admin.AgendaItems(evenings).
				Scope(func(query *model.Builder[models.AgendaItem]) *model.Builder[models.AgendaItem] {
					return query.WhereEq("confirmed", true)
				}))
			ctx := client.Context()
			meetup, slots := programme(t, ctx, "Rust Hanoi", "Doors open", "Talks")
			change := func(slot string, values db.Values) {
				if _, err := db.Table("agenda_items").WhereEq("id", slots[slot]).Update(ctx, values); err != nil {
					t.Fatal(err)
				}
			}
			change("Talks", db.Values{"confirmed": true})

			script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, ctx, models.RoleAdmin)).Scopes(ai.ScopeRead, ai.ScopeWrite)
			read := script.Get("evenings", meetup.ID).AssertOK()
			if strings.Contains(read.Body, "Doors open") {
				t.Errorf("the read shows a slot that the agenda's list leaves out: %s", read.Body)
			}
			saved := script.WithHeader("If-Match", read.Header.Get("ETag")).Patch("evenings", meetup.ID, map[string]any{"title": "Rust Hanoi, live"}).AssertOK()
			change("Doors open", db.Values{"title": "Doors and drinks"})
			stale := script.WithHeader("If-Match", saved.Header.Get("ETag")).Patch("evenings", meetup.ID, map[string]any{"title": "Rust Hanoi, again"})
			halogentest.AssertProblemStatus(t, stale, http.StatusPreconditionFailed)
		})
	}
}

// The entry shows a column beside the field that writes it, and has no ability of its own in a form.
func TestAFormsEntryGoesByTheAbilityOfTheFieldBesideIt(t *testing.T) {
	client := feed(t, hiding("prices").
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title),
				form.NewTextInput(&m.Price).VisibleFor(adminsAlone),
				entries.NewTextEntry(&m.Price).URLFunc(func(_ context.Context, _ *models.Meetup) (string, error) { return "/fees", nil }),
			)
		}).
		API(func(*models.Meetup) *api.Access { return api.NewReadAccess() }).
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess() }))
	meetup := lineUp(t, client)
	page := "/feed/prices/" + itoa(meetup.ID)

	for role, sees := range map[models.Role]bool{models.RoleAdmin: true, models.RoleEditor: false} {
		browser := tests.As(t, client, role).WithoutRedirects()
		type sent struct {
			record map[string]any
			urls   map[string]string
		}
		ways := map[string]sent{}
		for way, path := range map[string]string{"the View page": page, "the edit page": page + "/edit"} {
			answer := browser.Get(path).AssertOK()
			ways[way] = sent{answer.Prop[map[string]any]("record"), answer.Prop[map[string]string]("entryUrls")}
		}
		view := browser.Get(page + "/record-view").AssertOK().JSON[schema.RecordView]()
		record := map[string]any{}
		for name, value := range view.Record {
			record[name] = value
		}
		ways["the record's view"] = sent{record, view.EntryURLs}
		for way, sent := range ways {
			_, value := sent.record["price"]
			_, url := sent.urls["price"]
			if value != sees || url != sees {
				t.Errorf("%s sends the %s the price: %v, and its URL: %v", way, role, value, url)
			}
		}
		for program, read := range reads(t, client, role, "prices", meetup.ID) {
			if _, price := read["price"]; price != sees {
				t.Errorf("the %s's %s reads the price: %v", role, program, price)
			}
		}
	}
}

func TestAListSendsNoDescriptionOfAHiddenColumn(t *testing.T) {
	client := feed(t, hiding("described").
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title),
				table.NewTextColumn(&m.Capacity).Description(&m.Price).VisibleFor(adminsAlone),
			)
		}).
		API(func(*models.Meetup) *api.Access { return api.NewReadAccess() }))
	meetup := lineUp(t, client)

	for role, sees := range map[models.Role]bool{models.RoleAdmin: true, models.RoleEditor: false} {
		pages := tests.As(t, client, role).Get("/feed/described?per_page=50").AssertOK().Prop[[]map[string]any]("records.data")
		script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role))
		listed := script.Request(http.MethodGet, "/described?per_page=50", nil).AssertOK().JSON[struct {
			Data []map[string]any `json:"data"`
		}]().Data
		for way, rows := range map[string][]map[string]any{"the list": pages, "the HTTP API": listed} {
			at := slices.IndexFunc(rows, func(row map[string]any) bool { return row["title"] == meetup.Title })
			if at < 0 {
				t.Fatalf("%s lacks the meetup", way)
			}
			if _, price := rows[at]["price"]; price != sees {
				t.Errorf("%s sends the %s the price that describes a column: %v", way, role, price)
			}
		}
	}
}

func TestAComputedColumnsOwnSearchLeavesOutAHiddenColumn(t *testing.T) {
	client := feed(t, hiding("labels").
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title),
				table.NewTextColumn(&m.ReservedSeats).VisibleFor(adminsAlone),
				table.NewComputedTextColumn("label", func(_ context.Context, m *models.Meetup) string { return m.Title }).
					SearchableBy(&m.Title, &m.ReservedSeats).SearchableIndividually(),
				table.NewComputedTextColumn("seats", func(_ context.Context, m *models.Meetup) string { return m.Title }).
					SearchableBy(&m.ReservedSeats).SearchableIndividually(),
			)
		}))
	meetup := lineUp(t, client)
	if _, err := model.Query[models.Meetup]().WhereEq("id", meetup.ID).Update(client.Context(), map[string]any{"reserved_seats": 73219}); err != nil {
		t.Fatal(err)
	}

	for role, finds := range map[models.Role][2]int{models.RoleAdmin: {1, 1}, models.RoleEditor: {0, -1}} {
		browser := tests.As(t, client, role)
		all := browser.Get("/feed/labels").AssertOK().Prop[int]("records.total")
		for at, column := range []string{"label", "seats"} {
			want := finds[at]
			if want < 0 {
				// A search that looks in no column the user sees keeps every record.
				want = all
			}
			found := browser.Get("/feed/labels?search_columns[" + column + "]=73219").AssertOK().Prop[int]("records.total")
			if found != want {
				t.Errorf("the %s's search of %s finds %d records, not %d", role, column, found, want)
			}
		}
	}
}

func TestASelectOfARelatedItemAnswersToItsOwnAbility(t *testing.T) {
	half := []schema.SelectOption{{Value: "30", Label: "Half an hour"}}
	slots := panels.NewResource[models.AgendaItem]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.AgendaItem]{
			ViewAny: policies.ViewAnyAgendaItems, Create: policies.CreateAgendaItem, Update: policies.UpdateAgendaItem, Delete: policies.DeleteAgendaItem,
		}).
		Table(func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	client := feed(t, slots, creating("stages").Form(func(m *models.Meetup) *form.Form {
		return form.New(form.NewTextInput(&m.Title).Required(), form.NewDateTimePicker(&m.StartsAt).Required(), form.NewHasManyRepeater(&m.AgendaItems).
			Schema(func(a *models.AgendaItem) []form.Component {
				return []form.Component{
					form.NewTextInput(&a.Title).Required(),
					form.NewTimePicker(&a.StartsAt).Required(),
					form.NewSelect(&a.Minutes).
						SearchResultsFunc(func(context.Context, string) ([]schema.SelectOption, error) { return half, nil }).
						OptionLabelsFunc(func(context.Context, []string) ([]schema.SelectOption, error) { return half, nil }).
						VisibleFor(adminsAlone),
				}
			}))
	}))

	for role, status := range map[models.Role]int{models.RoleAdmin: http.StatusOK, models.RoleModerator: http.StatusForbidden} {
		tests.As(t, client, role).WithHeader("Accept", "application/json").
			Get("/feed/stages/fields/agenda_items.minutes/options?search=half").AssertStatus(status)
	}
}
