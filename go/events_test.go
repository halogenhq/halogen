package halogen

import (
	"bytes"
	"context"
	"encoding/json/v2"
	"log/slog"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestASecurityEventIsLoggedAtItsKindsLevel(t *testing.T) {
	var logs bytes.Buffer
	defer slog.SetDefault(slog.Default())
	slog.SetDefault(slog.New(slog.NewTextHandler(&logs, nil)))

	LoginFailed{Panel: "/admin", Login: "an@example.com", Reason: LoginFailureCredentials, IP: "203.0.113.7"}.log(context.Background())
	LoggedIn{Panel: "/admin", Actor: "7", IP: "203.0.113.7"}.log(context.Background())
	AuthorizationDenied{Panel: "/admin", Actor: "7", Method: "PATCH", Path: "/admin/posts/42"}.log(context.Background())
	script := Origin{Kind: schema.ActivityOriginKindAPI, Client: "Digest", Token: "01k7xrwx0e4cmfrgz8f5t0xfjn"}
	AuthorizationDenied{Panel: "/admin", Actor: "7", Origin: script, Method: "PATCH", Path: "/admin/api/posts/42"}.log(context.Background())
	acting := Origin{Kind: schema.ActivityOriginKindImpersonation, Impersonator: "1"}
	AuthorizationDenied{Panel: "/admin", Actor: "7", Origin: acting, Method: "GET", Path: "/admin/activity"}.log(context.Background())

	lines := strings.Split(strings.TrimSpace(logs.String()), "\n")
	for i, want := range []string{
		`level=WARN msg="Panel login failed" panel=/admin login=an@example.com reason=credentials ip=203.0.113.7`,
		`level=INFO msg="Panel login" panel=/admin actor=7 ip=203.0.113.7 remembered=false`,
		`level=WARN msg="Panel authorization denied" panel=/admin actor=7 origin=panel method=PATCH path=/admin/posts/42`,
		// The log names the client, never its token.
		`level=WARN msg="Panel authorization denied" panel=/admin actor=7 origin=api client=Digest method=PATCH path=/admin/api/posts/42`,
		`level=WARN msg="Panel authorization denied" panel=/admin actor=7 origin=impersonation impersonator=1 method=GET path=/admin/activity`,
	} {
		if i >= len(lines) || !strings.HasSuffix(lines[i], want) {
			t.Errorf("log line %d isn't %q:\n%s", i, want, logs.String())
		}
	}
}

func TestAnOriginIsThePanelsOwnPagesUntilAClientActs(t *testing.T) {
	ctx := context.Background()
	if origin := OriginOf(ctx); origin != (Origin{}) {
		t.Errorf("the origin outside a request is %+v", origin)
	}
	claude := Origin{Kind: schema.ActivityOriginKindMCP, Client: "Claude", Token: "01k7xrwx0e4cmfrgz8f5t0xfjn"}
	if origin := OriginOf(withOrigin(ctx, claude)); origin != claude {
		t.Errorf("the client's origin is %+v", origin)
	}
	for _, e := range []writeEvent{RecordCreated{}, RecordUpdated{}, RecordDeleted{}, FilesNotDeleted{}, ActionRan{}, BulkActionRan{}} {
		if got := reflect.ValueOf(e.from(claude)).FieldByName("Origin").Interface(); got != claude {
			t.Errorf("%T carries %+v", e, got)
		}
	}
	// The log's column reads as the Rust implementation writes it.
	stored, err := json.Marshal(claude)
	if want := `{"kind":"mcp","client":"Claude","token":"01k7xrwx0e4cmfrgz8f5t0xfjn"}`; err != nil || string(stored) != want {
		t.Errorf("the origin is stored as %s, %v", stored, err)
	}
}
