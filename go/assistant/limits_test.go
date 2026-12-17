package assistant

import (
	"encoding/json/v2"
	"os"
	"path/filepath"
	"testing"
	"time"
)

func TestEveryWireHoldsToTheSharedLimits(t *testing.T) {
	data, err := os.ReadFile(filepath.Join(providerCases, "limits.json"))
	if err != nil {
		t.Fatal(err)
	}
	var limits struct {
		Attempts    int   `json:"attempts"`
		IdleSeconds int64 `json:"idleSeconds"`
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
}
