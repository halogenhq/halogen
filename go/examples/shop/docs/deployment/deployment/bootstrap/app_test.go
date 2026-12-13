package bootstrap

import (
	"testing"

	"go.laravel.com/laraveltest"
)

func TestShopAnswersItsHostsBehindTheLoadBalancer(t *testing.T) {
	client := laraveltest.New(t, Options(), laraveltest.Env(map[string]string{
		"APP_ENV": "testing", "DATABASE_URL": "sqlite::memory:", "APP_URL": "https://shop.example.com",
	}))
	client.Get("/up").AssertOK()
}
