package assistant

import (
	"encoding/json/v2"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"go.laravel.com/httpclient"
)

func TestEveryWireHoldsToTheSharedLimits(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(providerCases, "limits.json"))
	if err != nil {
		t.Fatal(err)
	}
	var limits struct {
		Attempts    int   `json:"attempts"`
		IdleSeconds int64 `json:"idleSeconds"`
		EventBytes  int   `json:"eventBytes"`
	}
	if err := json.Unmarshal(data, &limits); err != nil {
		t.Fatal(err)
	}
	if attempts := len(waits) + 1; attempts != limits.Attempts {
		t.Errorf("a request goes %d times at most, not %d", attempts, limits.Attempts)
	}
	if want := time.Duration(limits.IdleSeconds) * time.Second; idleTimeout != want {
		t.Errorf("a silent stream fails after %v, not %v", idleTimeout, want)
	}
	if eventBytes != limits.EventBytes {
		t.Errorf("an event holds %d bytes at most, not %d", eventBytes, limits.EventBytes)
	}
}

// An event of many short lines passes the limit too, which the framework's
// parser, holding a line alone to a size, would read whole.
func TestAnEventOfManyLinesFailsPastTheLimit(t *testing.T) {
	line := "data: " + strings.Repeat("x", 1000) + "\r\n"
	small := "data: {}\r\n\r\n" + strings.Repeat(line, eventBytes/len(line)) + "\r\n"
	if _, err := io.ReadAll(&limitedEvents{body: strings.NewReader(small + small)}); err != nil {
		t.Errorf("events under the limit fail: %v", err)
	}
	large := strings.Repeat(line, eventBytes/len(line)+1)
	events := 0
	var failed error
	for _, err := range httpclient.Events(&limitedEvents{body: strings.NewReader("data: {}\n\n" + large + "\n")}) {
		if err != nil {
			failed = err

			break
		}
		events++
	}
	if events != 1 || failed == nil {
		t.Errorf("the stream gave %d events and %v, not the first and an error", events, failed)
	}
}
