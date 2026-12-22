package samples

import (
	"testing"

	"go.laravel.com/laraveltest"

	deployment "shop/docs/test-and-deploy/deployment/bootstrap"
)

func TestShopAnswersItsHostsBehindTheLoadBalancer(t *testing.T) {
	client := laraveltest.New(t, deployment.Options(), laraveltest.Env(map[string]string{
		"APP_ENV": "testing", "DATABASE_URL": "sqlite::memory:", "APP_URL": "https://shop.example.com",
	}))
	client.Get("/up").AssertOK()
}
