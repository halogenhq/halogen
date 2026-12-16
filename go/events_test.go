package halogen

import (
	"bytes"
	"context"
	"log/slog"
	"strings"
	"testing"
)

func TestASecurityEventIsLoggedAtItsKindsLevel(t *testing.T) {
	var logs bytes.Buffer
	defer slog.SetDefault(slog.Default())
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))

	LoginFailed{Panel: "/admin", Login: "an@example.com", IP: "203.0.113.7"}.log(context.Background())
	LoggedIn{Panel: "/admin", Actor: "7", IP: "203.0.113.7"}.log(context.Background())
	AuthorizationDenied{Panel: "/admin", Actor: "7", Method: "PATCH", Path: "/admin/posts/42"}.log(context.Background())

	lines := strings.Split(strings.TrimSpace(logs.String()), "\n")
	for i, want := range []string{
		`level=WARN msg="Panel login failed" panel=/admin login=an@example.com ip=203.0.113.7`,
		`level=INFO msg="Panel login" panel=/admin actor=7 ip=203.0.113.7 remembered=false`,
		`level=WARN msg="Panel authorization denied" panel=/admin actor=7 method=PATCH path=/admin/posts/42`,
	} {
		if i >= len(lines) || !strings.HasSuffix(lines[i], want) {
			t.Errorf("log line %d isn't %q:\n%s", i, want, logs.String())
		}
	}
}
