package halogen_test

import (
	"context"
	"net/url"
	"path"
	"strings"
	"sync"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/session"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

// customer is a user of the shop's panel, whose IDs are apart from the colleagues'.
type customer struct{ colleague }

type customers struct{ colleagues }

func customerOf(user *colleague, err error) (*customer, error) {
	if user == nil {
		return nil, err
	}

	return &customer{*user}, err
}

func (c *customers) Find(ctx context.Context, id string) (*customer, error) {
	return customerOf(c.colleagues.Find(ctx, id))
}

func (c *customers) FindForLogin(ctx context.Context, login string) (*customer, error) {
	return customerOf(c.colleagues.FindForLogin(ctx, login))
}

func (c *customers) FindByEmail(ctx context.Context, email string) (*customer, error) {
	return customerOf(c.colleagues.FindByEmail(ctx, email))
}

func (c *customers) UpdatePassword(ctx context.Context, user *customer, hash string) error {
	return c.colleagues.UpdatePassword(ctx, &user.colleague, hash)
}

func (c *customers) UpdateRememberToken(ctx context.Context, user *customer, token string) error {
	return c.colleagues.UpdateRememberToken(ctx, &user.colleague, token)
}

// sessionsByUser ends the sessions of a user by their ID, as the database's store does.
type sessionsByUser struct {
	*session.MemoryStore
	mu    sync.Mutex
	users map[string]string
}

func (s *sessionsByUser) Write(ctx context.Context, id string, payload []byte, write session.Write) error {
	s.mu.Lock()
	s.users[id] = write.UserID
	s.mu.Unlock()

	return s.MemoryStore.Write(ctx, id, payload, write)
}

func (s *sessionsByUser) DestroyOthers(ctx context.Context, userID, except string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	for id, user := range s.users {
		if user != userID || id == except {
			continue
		}
		if err := s.Destroy(ctx, id); err != nil {
			return err
		}
	}

	return nil
}

func bootDevices(t *testing.T, change func(admin *halogen.Panel[colleague]), shop bool) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	admin := halogen.NewPanel("admin", letIn[colleague]).Renderer(renderer).LoginField("username").Timebox(time.Millisecond).
		Profile(halogen.NewPage[emailChange]("Profile", letIn[colleague]).
			Form(func(c *emailChange) *form.Form { return form.New(form.NewTextInput(&c.Email)) }))
	if change != nil {
		change(admin)
	}
	options := laravel.Options{
		Packages: []laravel.Package{admin},
		Register: func(app *laravel.Registrar) error {
			app.SessionStore("by-user", &sessionsByUser{MemoryStore: session.NewMemoryStore(time.Hour), users: map[string]string{}})
			return nil
		},
		Users: []laravel.UserProvider{
			laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(1, "ada")}}),
			laravel.Users[customer](&customers{colleagues{rows: []*colleague{newColleague(1, "bob")}}}),
		},
	}
	if shop {
		options.Packages = append(options.Packages, halogen.NewPanel("shop", letIn[customer]).Renderer(renderer).LoginField("username").Timebox(time.Millisecond))
	}

	return laraveltest.New(t, options, laraveltest.Env(map[string]string{"SESSION_DRIVER": "by-user"}))
}

func loggedInBrowser(t *testing.T, client *laraveltest.Client, panel, username string) *webtest.Client {
	t.Helper()
	browser := client.Client.NewBrowser()
	logIn(browser, panel, username, "password", false).AssertRedirect("/" + panel)

	return browser.WithoutRedirects()
}

func TestEndingAUsersOtherSessionsKeepsTheUserOfAnotherTypeWithTheirID(t *testing.T) {
	for name, end := range map[string]func(laptop *webtest.Client) *webtest.Response{
		"the button": func(laptop *webtest.Client) *webtest.Response {
			return laptop.From("/admin/profile").DeleteJSON("/admin/devices", map[string]any{"password": "password"})
		},
		"a changed password": func(laptop *webtest.Client) *webtest.Response {
			return laptop.From("/admin/profile").PutJSON("/admin/password", map[string]any{
				"current_password": "password", "password": "a-new-password", "password_confirmation": "a-new-password",
			})
		},
	} {
		t.Run(name, func(t *testing.T) {
			client := bootDevices(t, nil, true)
			customer := loggedInBrowser(t, client, "shop", "bob")
			phone := loggedInBrowser(t, client, "admin", "ada")
			laptop := loggedInBrowser(t, client, "admin", "ada")

			end(laptop).AssertRedirect("/admin/profile")

			laptop.Get("/admin/profile").AssertOK()
			phone.Get("/admin/profile").AssertRedirect("/admin/login")
			customer.Get("/shop").AssertOK()
		})
	}
}

func TestAPasswordResetByEmailKeepsTheUserOfAnotherTypeWithTheID(t *testing.T) {
	client := bootDevices(t, func(admin *halogen.Panel[colleague]) { admin.PasswordReset() }, true)
	emails := mailtest.New(client)
	customer := loggedInBrowser(t, client, "shop", "bob")
	phone := loggedInBrowser(t, client, "admin", "ada")
	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.From("/admin/forgot-password").PostJSON("/admin/forgot-password", map[string]any{"email": "ada@example.com"}).
		AssertRedirect("/admin/forgot-password")
	sent := emails.Queued[auth.ResetPasswordEmail]()
	if len(sent) != 1 {
		t.Fatalf("the links queued are %+v", sent)
	}
	link, err := url.Parse(sent[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}

	guest.PostJSON("/admin/reset-password", map[string]any{
		"email": "ada@example.com", "token": path.Base(link.Path),
		"password": "a-new-password", "password_confirmation": "a-new-password",
	}).AssertRedirect("/admin/login")

	phone.Get("/admin/profile").AssertRedirect("/admin/login")
	customer.Get("/shop").AssertOK()
}

func TestAReloadKeepsItsPageOnceThePasswordChangedElsewhere(t *testing.T) {
	ada := newColleague(1, "ada")
	users := &colleagues{rows: []*colleague{ada}}
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{halogen.NewPanel("admin", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).
			LoginField("username").Timebox(time.Millisecond)},
		Users: []laravel.UserProvider{laravel.Users[colleague](users)},
	})
	phone := loggedInBrowser(t, client, "admin", "ada")
	phone.Get("/admin").AssertOK()
	if err := users.change(ada, func(row *colleague) { row.Password = strings.Replace(row.Password, "2y", "2b", 1) }); err != nil {
		t.Fatal(err)
	}

	phone.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Partial-Component", "Halogen/Dashboard").
		WithHeader("X-Inertia-Partial-Data", "widgets").Get("/admin").
		AssertUnauthorized().AssertExactJSON(map[string]any{"message": "Unauthenticated."})
	phone.Get("/admin").AssertRedirect("/admin/login")
}

func TestADevicesLogoutTakesThePassword(t *testing.T) {
	client := bootDevices(t, nil, false)
	events := eventtest.New(client)
	phone := loggedInBrowser(t, client, "admin", "ada")
	laptop := loggedInBrowser(t, client, "admin", "ada")

	// The store has no list of its sessions.
	laptop.Get("/admin/profile").AssertOK().AssertProp("devices", map[string]any{"logoutUrl": "http://example.com/admin/devices"})
	laptop.DeleteJSON("/admin/devices", nil).AssertInvalid("password")
	laptop.DeleteJSON("/admin/devices", map[string]any{"password": "wrong"}).AssertInvalidMessage("password", "The password is incorrect.")
	phone.Get("/admin/profile").AssertOK()

	laptop.From("/admin/profile").DeleteJSON("/admin/devices", map[string]any{"password": "password"}).AssertRedirect("/admin/profile")
	phone.Get("/admin/profile").AssertRedirect("/admin/login")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.OtherDevicesLoggedOut) bool {
		return e.Panel == "/admin" && e.Actor == "1"
	})
}

func TestAPanelLeavesOutTheDevices(t *testing.T) {
	client := bootDevices(t, func(admin *halogen.Panel[colleague]) { admin.WithoutDevices() }, false)
	laptop := loggedInBrowser(t, client, "admin", "ada")

	laptop.Get("/admin/profile").AssertOK().AssertPropMissing("devices")
	laptop.DeleteJSON("/admin/devices", map[string]any{"password": "password"}).AssertNotFound()
}
