package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"shop/docs/users-and-access/registration/email-verification/admin"
	"shop/tests"
)

func TestThePanelWithEmailVerificationStarts(t *testing.T) {
	tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = admin.Panel()
	})).Get("/admin/login").AssertOK()
}
