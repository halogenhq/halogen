package halogen

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/crypt"
)

func TestAVersionsHashIsTheApplicationsOwnThroughAKeysRotation(t *testing.T) {
	version := func(key, previous string) string {
		t.Helper()
		app, err := laravel.New(laravel.Options{Env: config.NewEnv(map[string]string{
			"APP_ENV": string(config.Testing), "APP_KEY": key, "APP_PREVIOUS_KEYS": previous,
		})})
		if err != nil {
			t.Fatal(err)
		}
		defer func() { _ = app.Close() }()
		version, err := hashVersion(app.Context(t.Context()), map[string]any{"id": 1, "title": "Hello", "margin": 40})
		if err != nil {
			t.Fatal(err)
		}
		return version.String()
	}
	one, other := crypt.GenerateKey(crypt.AES256CBC), crypt.GenerateKey(crypt.AES256CBC)

	if version(one, "") == version(other, "") {
		t.Error("two applications give a record one version, so a client could check its guess at a field it doesn't see")
	}
	if version(other, one) != version(one, "") {
		t.Error("a rotated key gives an unchanged record another version, which refuses the forms that are open")
	}
}
