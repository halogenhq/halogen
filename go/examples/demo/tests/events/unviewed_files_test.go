package events

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The viewers list a meetup, edit it and run its actions, and never view it.
var (
	viewPress = ability.NewRecord("PressPolicy", "view", func(_ context.Context, user *models.User, _ *models.Meetup) error {
		return auth.Allow(user.Role != models.RoleViewer)
	})
	updatePress = ability.NewRecord("PressPolicy", "update", func(context.Context, *models.User, *models.Meetup) error { return nil })
)

func pressArticle(m *models.Meetup) *entries.TextEntry {
	return entries.NewTextEntry(&m.Keywords).HTML().FileAttachmentsDisk("local")
}

func pressKit(m *models.Meetup) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&m.Title),
		entries.NewImageEntry(&m.StreamURL).Alt("Poster").Disk("public"),
		entries.NewImageEntry(&m.CancellationReason).Alt("Contract").Disk("local"),
		entries.NewImageEntry(&m.Slides).Alt("Slide").Disk("local"),
		pressArticle(m),
		entries.NewRepeatableEntry(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
			return []form.Component{
				entries.NewTextEntry(&s.Name),
				entries.NewImageEntry(&s.Headshot).Alt("Headshot").Disk("local"),
			}
		}),
	)
}

type AnnouncePress struct{}

func (AnnouncePress) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Content(pressKit)
}

func (AnnouncePress) Authorize(context.Context, *models.User, *models.Meetup) error { return nil }

func (AnnouncePress) Handle(context.Context, *models.Meetup, *models.User, struct{}) (*action.Result, error) {
	return action.Success("Announced."), nil
}

// The private files of a meetup that its reader lists but may not view. The Forge shows the calendar no such file, so
// the resource and its policy are these tests'.
func TestAPrivateFileShowsToWhomThePolicyLetsViewTheRecord(t *testing.T) {
	client := feed(t, panels.NewResource[models.Meetup]().Slug("press-kits").
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups, View: viewPress, Create: policies.CreateMeetup, Update: updatePress, Delete: policies.DeleteMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), pressArticle(m))
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title),
				table.NewImageColumn(&m.StreamURL).Alt("Poster").Disk("public"),
				table.NewImageColumn(&m.CancellationReason).Alt("Contract").Disk("local"),
			).Expand(pressKit(m))
		}).
		API(func(*models.Meetup) *api.Access { return api.NewReadAccess() }).
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess() }).
		Infolist(pressKit).
		RecordActions(action.NewRecordAction(AnnouncePress{})))
	meetup := &models.Meetup{
		Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour),
		StreamURL: new("press/poster.png"), CancellationReason: new("press/contract.png"),
		Slides:   db.NewJSON([]string{"press/slide.png"}),
		Keywords: new(`<p>The stage:</p><img alt="Stage" data-id="press/stage.png">`),
		Speakers: db.NewJSON([]models.Speaker{{Name: "Lan Phan", Topic: "Shipping Rust", Minutes: 30, Headshot: new("press/lan.png")}}),
	}
	if err := model.Create(client.Context(), meetup); err != nil {
		t.Fatal(err)
	}
	page := "/feed/press-kits/" + itoa(meetup.ID)

	for role, views := range map[models.Role]bool{models.RoleEditor: true, models.RoleViewer: false} {
		browser := tests.As(t, client, role)
		view := browser.Get(page + "/record-view")
		if views {
			view.AssertOK()
		} else {
			view.AssertForbidden()
		}
		row := browser.Get(page + "/expansion").AssertOK().JSON[schema.EntryStates]()
		modal := browser.Get(page + "/action-modal?action=announce-press").AssertOK().JSON[schema.ActionModal]()
		for place, states := range map[string]schema.EntryStates{"row": row, "modal": *modal.Content} {
			encoded, err := json.Marshal(states.Values)
			if err != nil {
				t.Fatal(err)
			}
			var values struct {
				Title    string   `json:"title"`
				Poster   string   `json:"stream_url"`
				Contract *string  `json:"cancellation_reason"`
				Slides   []string `json:"slides"`
				Article  string   `json:"keywords"`
				Speakers []struct {
					Values struct {
						Name     string  `json:"name"`
						Headshot *string `json:"headshot"`
					} `json:"values"`
				} `json:"speakers"`
			}
			if err := json.Unmarshal(encoded, &values); err != nil {
				t.Fatal(err)
			}
			if values.Title != "Rust Hanoi" || !strings.HasSuffix(values.Poster, "press/poster.png") ||
				!strings.Contains(values.Article, "The stage:") || values.Speakers[0].Values.Name != "Lan Phan" {
				t.Errorf("the %s's %s lacks what the list may show: %s", role, place, encoded)
			}
			// Each of the four has a URL of its own.
			signed := strings.Count(string(encoded), "signature=")
			shown := values.Contract != nil && values.Slides != nil && values.Speakers[0].Values.Headshot != nil
			hidden := values.Contract == nil && values.Slides == nil && values.Speakers[0].Values.Headshot == nil
			if views && (signed != 4 || !shown) || !views && (signed != 0 || !hidden) {
				t.Errorf("the %s's %s shows %d private files: %s", role, place, signed, encoded)
			}
		}
		edit := browser.Get(page + "/edit").AssertOK().Prop[string]("record.keywords")
		if strings.Contains(edit, "signature=") != views {
			t.Errorf("the %s's edit page shows the private image: %s", role, edit)
		}

		type listed struct {
			ID       int64   `json:"id"`
			Poster   string  `json:"stream_url"`
			Contract *string `json:"cancellation_reason"`
		}
		script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role)).
			Request(http.MethodGet, "/press-kits", nil).AssertOK().
			JSON[struct {
			Data []listed `json:"data"`
		}]().Data
		var agents []listed
		for _, record := range agent(t, client, role).Tool("list-records", map[string]any{"resource": "press-kits"}).AssertOK().
			Structured[struct {
			Records []struct {
				Attributes listed `json:"attributes"`
			} `json:"records"`
		}]().Records {
			agents = append(agents, record.Attributes)
		}
		for client, rows := range map[string][]listed{"script": script, "AI client": agents} {
			at := slices.IndexFunc(rows, func(row listed) bool { return strings.HasSuffix(row.Poster, "press/poster.png") })
			if at < 0 {
				t.Errorf("the %s's %s lists no public poster: %+v", role, client, rows)
			} else if (rows[at].Contract != nil) != views {
				t.Errorf("the %s's %s lists the private file: %+v", role, client, rows[at])
			}
		}

		// The script reads the address of each private file, the AI client its path, and neither a link that needs no token.
		read := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, client.Context(), role)).Get("press-kits", itoa(meetup.ID))
		told := agent(t, client, role).Tool("get-record", map[string]any{"resource": "press-kits", "key": itoa(meetup.ID)})
		if !views {
			read.AssertForbidden()
			told.AssertToolError("forbidden")
			continue
		}
		record := read.AssertOK().Body
		files := "http://example.com/feed/api/press-kits/" + itoa(meetup.ID) + "/files/"
		shows := map[string][]string{
			record: {`"` + files + `cancellation_reason"`, `["` + files + `slides.0"]`, `"` + files + `speakers.0.headshot"`, `press/stage.png`},
			string(told.AssertOK().Structured[struct {
				Attributes jsontext.Value `json:"attributes"`
			}]().Attributes): {`"press/contract.png"`, `["press/slide.png"]`, `"press/lan.png"`, `press/stage.png`},
		}
		for record, files := range shows {
			if strings.Contains(record, "signature=") {
				t.Errorf("the %s's program reads a link of a private file: %s", role, record)
			}
			for _, file := range files {
				if !strings.Contains(record, file) {
					t.Errorf("the %s's program doesn't read %s: %s", role, file, record)
				}
			}
		}
	}
}
