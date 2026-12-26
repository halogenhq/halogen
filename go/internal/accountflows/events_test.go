package accountflows

import (
	"bytes"
	"context"
	"log/slog"
	"strings"
	"testing"

	"halogenhq.dev/halogen/accounts"
)

func TestAnAccountEventIsLoggedByItsNameAtItsKindsLevel(t *testing.T) {
	var logs bytes.Buffer
	defer slog.SetDefault(slog.Default())
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))
	for want, e := range map[string]any{
		`level=INFO msg="Panel registration" panel=/admin actor=7 ip=203.0.113.7`:                          accounts.Registered{Panel: "/admin", Actor: "7", IP: "203.0.113.7"},
		`level=INFO msg="Panel email change requested" panel=/admin actor=7 ip=203.0.113.7`:                accounts.EmailChangeRequested{Panel: "/admin", Actor: "7", IP: "203.0.113.7"},
		`level=INFO msg="Panel email changed" panel=/admin actor=7 ip=203.0.113.7`:                         accounts.EmailChanged{Panel: "/admin", Actor: "7", IP: "203.0.113.7"},
		`level=WARN msg="Panel email change reverted" panel=/admin actor=7 ip=203.0.113.7`:                 accounts.EmailChangeReverted{Panel: "/admin", Actor: "7", IP: "203.0.113.7"},
		`level=INFO msg="Panel password confirmed" panel=/admin actor=7 ip=203.0.113.7`:                    accounts.PasswordConfirmed{Panel: "/admin", Actor: "7", IP: "203.0.113.7"},
		`level=WARN msg="Panel password confirmation failed" panel=/admin actor=7 ip=203.0.113.7`:          accounts.PasswordConfirmationFailed{Panel: "/admin", Actor: "7", IP: "203.0.113.7"},
		`level=WARN msg="Panel impersonation started" panel=/admin actor=7 impersonated=42 ip=203.0.113.7`: accounts.ImpersonationStarted{Panel: "/admin", Actor: "7", Impersonated: "42", IP: "203.0.113.7"},
		`level=INFO msg="Panel impersonation stopped" panel=/admin actor=7 impersonated=42 ip=203.0.113.7`: accounts.ImpersonationStopped{Panel: "/admin", Actor: "7", Impersonated: "42", IP: "203.0.113.7"},
	} {
		logs.Reset()
		logEvent(context.Background(), e)
		if line := strings.TrimSpace(logs.String()); !strings.HasSuffix(line, want) {
			t.Errorf("%T is logged as %q, not %q", e, line, want)
		}
	}
}
