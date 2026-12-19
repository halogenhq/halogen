package assistant

import (
	"context"
	"encoding/json/v2"
	"errors"
	"net/url"
	"testing"

	"go.laravel.com/httpclient"
)

func TestAFailureThatAnotherProviderMayTakeUpFailsOver(t *testing.T) {
	answered := func(status int, message string) error {
		address, _ := url.Parse("https://model.example/v1/chat/completions")
		body, _ := json.Marshal(map[string]any{"error": map[string]any{"message": message}})
		return wire{provider: "test"}.failure(&httpclient.StatusError{Response: &httpclient.Response{Status: status, Body: body, URL: address}})
	}
	unreached := func(cause error) error {
		return wire{provider: "test"}.failure(&httpclient.ConnectionError{URL: "https://model.example", Err: cause})
	}
	for _, failure := range []struct {
		name      string
		err       error
		failsOver bool
	}{
		{"rate limited", answered(429, "Rate limit reached for tokens per minute"), true},
		{"out of credits", answered(402, "Payment required"), true},
		{"out of quota", answered(429, "You exceeded your current quota: insufficient_quota"), true},
		{"out of credit balance", answered(400, "Your credit balance is too low"), true},
		{"overloaded", answered(529, "Overloaded"), true},
		{"unavailable", answered(503, "Service unavailable"), true},
		{"failing", answered(500, "Internal error"), true},
		{"timed out", answered(408, "Request timeout"), true},
		{"unreached", unreached(errors.New("dial tcp: connection refused")), true},
		{"stopped by its user", unreached(context.Canceled), false},
		{"a bad request", answered(400, "Invalid request"), false},
		{"a bad key", answered(401, "Invalid API key"), false},
		{"another error", errors.New("the run failed"), false},
	} {
		if got := IsFailoverable(failure.err); got != failure.failsOver {
			t.Errorf("%s fails over: %t, not %t", failure.name, got, failure.failsOver)
		}
	}
}
