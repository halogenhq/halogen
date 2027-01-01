package emailtexts

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/tenancy"
)

const (
	textsTable = "halogen_email_texts"
	kept       = time.Hour
	// application is the scope of the application's texts. A tenant's is its
	// key.
	application = ""
)

// stored is a text that the team wrote, as its row holds it and as the cache
// keeps it.
type stored struct {
	ID        int64      `json:"id"`
	Email     string     `json:"email"`
	Locale    string     `json:"locale"`
	Subject   string     `json:"subject"`
	Body      string     `json:"body"`
	Revision  int64      `json:"revision"`
	UpdatedAt *time.Time `json:"updated_at"`
}

func (s stored) wording() wording { return wording{subject: s.Subject, body: s.Body} }

// version names the row too, since the text after a reset starts at the first
// revision again.
func (s stored) version() string { return fmt.Sprintf("%d-%d", s.ID, s.Revision) }

// tenantScope is the scope of the tenant of the panel's request.
func tenantScope(ctx context.Context) (string, error) {
	tenant, ok := tenancy.Key[any](ctx)
	if !ok {
		return "", errors.New("emailtexts: the plugin keeps the texts of each tenant, and the request has none")
	}

	return fmt.Sprint(tenant), nil
}

// isLocale reports whether two spellings name one language, as pt-BR and pt_BR
// do.
func isLocale(one, other string) bool {
	return strings.EqualFold(strings.ReplaceAll(one, "_", "-"), strings.ReplaceAll(other, "_", "-"))
}

func cacheKey(scope string) string { return "halogen-email-texts:" + scope }

func ofScope(scope string) *db.Query { return db.Table(textsTable).WhereEq("tenant", scope) }

func read(ctx context.Context, rows *db.Query) ([]stored, error) {
	return rows.Select("id", "email", "locale", "subject", "body", "revision", "updated_at").OrderBy("id").Get[stored](ctx)
}

// textsOf returns the scope's texts of email. The cache keeps those of every
// email together: they are few, and a page counts those of each.
func textsOf(ctx context.Context, scope, email string) ([]stored, error) {
	memo := cache.Memo()
	texts, ok, err := memo.Get[[]stored](ctx, cacheKey(scope))
	if err != nil {
		return nil, err
	}
	if !ok {
		if texts, err = read(ctx, ofScope(scope)); err != nil {
			return nil, err
		}
		// Add keeps what a save put after this read began, where Put would
		// bring the old texts back.
		if _, err := memo.Add(ctx, cacheKey(scope), texts, kept); err != nil {
			return nil, err
		}
	}

	return slices.DeleteFunc(texts, func(text stored) bool { return text.Email != email }), nil
}

// fresh returns the scope's texts of email as the table has them, whatever the
// cache keeps.
func fresh(ctx context.Context, scope, email string) ([]stored, error) {
	return read(ctx, ofScope(scope).WhereEq("email", email))
}

// save writes the text over before, or the language's first where before is nil,
// and says whether it did.
func save(ctx context.Context, scope, email, locale string, text wording, before *stored) (bool, error) {
	now := date.Now(ctx)
	var written int64
	var err error
	if before == nil {
		written, err = db.Table(textsTable).InsertOrIgnore(ctx, db.Values{
			"email": email, "tenant": scope, "locale": locale, "subject": text.subject, "body": text.body,
			"revision": 1, "created_at": now, "updated_at": now,
		})
	} else {
		written, err = ofScope(scope).WhereEq("id", before.ID).WhereEq("revision", before.Revision).
			Update(ctx, db.Values{"subject": text.subject, "body": text.body, "revision": before.Revision + 1, "updated_at": now})
	}
	if err != nil || written == 0 {
		return false, err
	}

	return true, refresh(ctx, scope)
}

// reset takes the team's text away, so that the default goes out.
func reset(ctx context.Context, scope string, text *stored) error {
	if _, err := ofScope(scope).WhereEq("id", text.ID).Delete(ctx); err != nil {
		return err
	}

	return refresh(ctx, scope)
}

func refresh(ctx context.Context, scope string) error {
	return db.AfterCommit(ctx, func(ctx context.Context) error {
		texts, err := read(ctx, ofScope(scope))
		if err == nil {
			err = cache.Memo().Put(ctx, cacheKey(scope), texts, kept)
		}
		// The save has committed, so a cache that refuses the texts is reported
		// rather than failing it.
		if err != nil {
			laravel.Report(ctx, err)
		}

		return nil
	})
}
