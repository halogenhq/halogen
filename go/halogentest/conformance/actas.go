package conformance

import (
	"context"
	"reflect"
	"slices"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"
	"halogenhq.dev/halogen/halogentest"
)

// ActAs returns a browser that sends its requests as the seeded staff member who first took the
// persona's role, such as through a context that names the user. [ActAsFirst] is one for a seed
// whose users hold their role in a column:
//
//	func(browser *webtest.Client, persona string) *webtest.Client {
//		user := staff[persona]
//		return browser.WithContext(func(ctx context.Context) context.Context {
//			return halogentest.WithMultiFactorChallengePassed(ctx, user)
//		})
//	}
type ActAs func(browser *webtest.Client, persona string) *webtest.Client

// ActAsFirst returns the [ActAs] of a seed whose users of type U hold their role in column: a
// persona's browser sends its requests as the user with the lowest key whose column is the
// persona, the staff member who first took the role, read through ctx, such as a laraveltest
// client's Context. It fails t when no user holds the persona's role.
//
//	cases.Case(t, name).Run(t, client, conformance.ActAsFirst[models.User](t, client.Context(), "role"))
func ActAsFirst[U auth.Authenticatable](t testing.TB, ctx context.Context, column string) ActAs {
	return func(browser *webtest.Client, persona string) *webtest.Client {
		t.Helper()
		user := firstOf[U](t, ctx, column, persona)

		return browser.WithContext(func(ctx context.Context) context.Context {
			return halogentest.WithMultiFactorChallengePassed(ctx, &user)
		})
	}
}

func firstOf[U any](t testing.TB, ctx context.Context, column, persona string) U {
	t.Helper()
	user, err := model.Query[U]().WhereEq(column, persona).OrderBy(keyColumn[U](t)).First(ctx)
	if err != nil {
		t.Fatalf("no user's %s is %s: %v", column, persona, err)
	}

	return user
}

func keyColumn[U any](t testing.TB) string {
	t.Helper()
	key, err := model.KeyField(reflect.TypeFor[U]())
	if err != nil {
		t.Fatal(err)
	}
	for _, field := range db.Fields(reflect.TypeFor[U]()) {
		if slices.Equal(field.Index, key.Index) {
			return field.Column
		}
	}
	t.Fatalf("the key of %s, its field %s, is no column", reflect.TypeFor[U](), key.Name)

	return ""
}
