package halogen_test

import (
	"context"
	"fmt"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The models of these tests are fixtures of misuse: a resource that names
// fields that aren't its model's columns, which the panel refuses at boot.

type user struct {
	ID       int64  `json:"id"`
	Email    string `json:"email"`
	Password string `json:"-"`
}

func (u user) AuthIdentifier() string    { return "" }
func (u user) AuthPassword() string      { return u.Password }
func (u user) AuthRememberToken() string { return "" }

type post struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	// Body's JSON name isn't its column's, body.
	Body string `json:"content"`
	// Draft is no column.
	Draft string `db:"-" json:"-"`
}

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// open lets every user do everything with the records of M.
func open[M any]() halogen.Policy[M, user] {
	all := func() auth.Ability[user] { return everyone() }
	each := func(*M) auth.Ability[user] { return everyone() }

	return halogen.Policy[M, user]{ViewAny: all, Create: all, Update: each, Delete: each}
}

// hooks returns what the tests read of resource beyond its public API.
func hooks(resource any) testhook.Resource {
	hooked, ok := testhook.ResourceOf(resource)
	if !ok {
		panic(fmt.Sprintf("%T is no resource", resource))
	}

	return hooked
}

// boot returns the error that an application with panel fails to start with.
func boot(t *testing.T, panel *halogen.Panel[user]) string {
	t.Helper()
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("the application started")
	}

	return err.Error()
}

func TestAPanelRefusesEveryFieldThatIsntAColumnAtOnce(t *testing.T) {
	outside := ""
	posts := halogen.NewResource[post, user]().
		Policy(open[post]()).
		Form(func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).UniqueWhere(func(query *model.Builder[user]) *model.Builder[user] { return query }),
				form.NewTextInput(&p.Body),
				form.NewTextInput(&p.Draft),
				form.NewTextInput(&outside),
			)
		}).
		Table(func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Title))
		})

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(posts))
	for _, want := range []string{
		`the admin panel's posts resource`,
		`its title field's UniqueWhere narrows a query of another model than post: write it over *model.Builder[post]`,
		`post's body column is "content" in JSON: tag it json:"body"`,
		`the form's component 3: a field of type string isn't a column of post`,
		`the form's component 4: a field of type string isn't a column of post`,
		`the table has two columns of post's title column`,
		`the admin panel has no renderer`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesTwoResourcesWithOneSlug(t *testing.T) {
	posts := func() *halogen.Resource[post, user] {
		return halogen.NewResource[post, user]().Policy(open[post]()).Table(func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title))
		})
	}

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(posts(), posts()))
	if !strings.Contains(message, "the admin panel has two resources with the slug posts") {
		t.Errorf("the boot error doesn't name the slug:\n%s", message)
	}
}

// publication is a tenant that the fixture's users don't belong to.
type publication struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
}

func TestAPanelWithTenantsRefusesUsersOfNoTenantAndAResourceThatNoTenantOwns(t *testing.T) {
	posts := halogen.NewResource[post, user]().Policy(open[post]()).Table(func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title))
	})

	message := boot(t, halogen.NewPanel("admin", everyone()).Tenant[publication]().Resources(posts))
	for _, want := range []string{
		`its users belong to no tenants: implement tenancy.HasTenants[publication] on user`,
		`the admin panel's posts resource doesn't say which tenant owns its records`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAPanelRefusesAResourceWithNoTableOrAnIDThatIsntKebabCase(t *testing.T) {
	posts := halogen.NewResource[post, user]().Policy(open[post]()).Slug("Blog_Posts")

	message := boot(t, halogen.NewPanel("Admin", everyone()).Resources(posts))
	for _, want := range []string{
		`the panel's ID "Admin" isn't in kebab case`,
		`it has no table: give it one with Table`,
		`its slug "Blog_Posts" isn't in kebab case: set one with Slug, such as "blog-posts"`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

// note is a fixture of a model's required columns: its title and its
// words take no empty value, and the others are a pointer, a timestamp and
// a column with a database default.
type note struct {
	ID        int64   `json:"id"`
	Title     string  `json:"title"`
	Words     int     `json:"words"`
	Summary   *string `json:"summary"`
	Pinned    bool    `json:"pinned" db:",default"`
	CreatedAt string  `json:"created_at"`
}

func TestAResourceRefusesAFormThatACreateCouldSubmitWithoutARequiredColumn(t *testing.T) {
	notes := func(build func(n *note) *form.Form) *halogen.Resource[note, user] {
		return halogen.NewResource[note, user]().
			Policy(open[note]()).
			Form(build).
			Table(func(n *note) *table.Table { return table.New(table.NewTextColumn(&n.Title)) })
	}
	for want, build := range map[string]func(n *note) *form.Form{
		"a create could leave out title, whose column the model requires": func(n *note) *form.Form {
			return form.New(form.NewTextInput(&n.Title), form.NewTextInput(&n.Words))
		},
		"a create could leave out title, words, whose column the model requires": func(n *note) *form.Form {
			hidden := form.Field(&n.Pinned).IsTrue()
			return form.New(form.NewToggle(&n.Pinned), form.NewTextInput(&n.Title).Required().HiddenWhen(hidden), form.NewTextInput(&n.Words).HiddenOn(schema.OperationCreate))
		},
	} {
		if message := boot(t, halogen.NewPanel("admin", everyone()).Resources(notes(build))); !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}

	// Boot alone draws a form of a field or two, as a docs sample's.
	if err := hooks(notes(func(n *note) *form.Form { return form.New(form.NewTextInput(&n.Title)) })).Boot(); err != nil {
		t.Errorf("a sample's form fails its boot: %v", err)
	}
	complete := notes(func(n *note) *form.Form {
		return form.New(
			form.NewTextInput(&n.Title).Required(),
			form.NewTextInput(&n.Words).HiddenOn(schema.OperationCreate).Default(0),
			form.NewTextInput(&n.Summary),
			form.NewToggle(&n.Pinned),
			form.NewTextInput(&n.CreatedAt),
		)
	})
	if message := boot(t, halogen.NewPanel("admin", everyone()).Resources(complete)); strings.Contains(message, "a create could leave out") {
		t.Errorf("a form that gives each required column a value fails: %s", message)
	}
}

func TestAPanelRefusesAQueuedExportAndAnImportThatNoNotificationReports(t *testing.T) {
	posts := halogen.NewResource[post, user]().
		Policy(open[post]()).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		Export(func(p *post) *export.Exporter { return export.New().Queued() }).
		Import(func(p *post) *imports.Importer { return imports.New(imports.NewColumn(&p.Title)) })

	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(posts))
	for _, want := range []string{
		"the admin panel's posts resource: its export is queued, or writes a file that doesn't stream, whose link a database notification sends: add DatabaseNotifications to the panel",
		"the admin panel's posts resource: its import tells its user how it went in a database notification: add DatabaseNotifications to the panel",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the panel's boot error doesn't say %q:\n%s", want, message)
		}
	}
}
