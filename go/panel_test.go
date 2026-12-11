package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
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
		`the form's component 3: a string isn't a column of post`,
		`the form's component 4: a string isn't a column of post`,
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
		`its users belong to no tenants: implement halogen.HasTenants[publication] on user`,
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
