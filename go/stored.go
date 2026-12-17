package settings

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"strconv"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
)

const (
	table = "halogen_settings"
	kept  = 24 * time.Hour
)

// stored is a group as its row holds it, and as the cache keeps it: its JSON,
// with its secrets encrypted, and the number of saves that wrote it.
type stored struct {
	Payload  string `json:"payload"`
	Revision int64  `json:"revision"`
}

func cacheKey(name, tenant string) string {
	return "halogen-settings:" + name + ":" + tenant
}

func query(name, tenant string) *db.Query {
	return db.Table(table).Where("name", "=", name).Where("tenant", "=", tenant)
}

func read(ctx context.Context, name, tenant string, locked bool) (*stored, error) {
	rows := query(name, tenant)
	if locked {
		rows = rows.LockForUpdate()
	}
	found, err := rows.Limit(1).Get[stored](ctx)
	if err != nil || len(found) == 0 {
		return nil, err
	}

	return &found[0], nil
}

func cached(ctx context.Context, name, tenant string) (stored, error) {
	memo := cache.Memo()
	key := cacheKey(name, tenant)
	if group, ok, err := memo.Get[stored](ctx, key); err != nil || ok {
		return group, err
	}
	found, err := read(ctx, name, tenant, false)
	if err != nil {
		return stored{}, err
	}
	group := stored{Payload: "{}"}
	if found != nil {
		group = *found
	}
	// Add keeps what a save put after this read began, where Put would bring
	// the old values back.
	if _, err := memo.Add(ctx, key, group, kept); err != nil {
		return stored{}, err
	}

	return group, nil
}

func load[S Group](ctx context.Context, tenant string) (*S, error) {
	group := defaults[S]()
	row, err := cached(ctx, group.Group(), tenant)
	if err != nil {
		return nil, err
	}
	if err := json.Unmarshal([]byte(row.Payload), &group, opening(ctx)); err != nil {
		return nil, err
	}

	return &group, nil
}

func save[S Group](ctx context.Context, tenant string, group *S) error {
	name := (*group).Group()
	encoded, err := json.Marshal(group, sealing(ctx))
	if err != nil {
		return err
	}
	var values map[string]jsontext.Value
	if err := json.Unmarshal(encoded, &values); err != nil {
		return err
	}
	var saved stored
	err = db.Transaction(ctx, func(ctx context.Context) error {
		current, err := read(ctx, name, tenant, true)
		if err != nil {
			return err
		}
		payload := map[string]jsontext.Value{}
		if current != nil {
			if err := json.Unmarshal([]byte(current.Payload), &payload); err != nil {
				return err
			}
			saved.Revision = current.Revision
		}
		// The stored values that the struct doesn't declare stay, so a release
		// that is rolled back finds them.
		maps.Copy(payload, values)
		text, err := json.Marshal(payload, json.Deterministic(true))
		if err != nil {
			return err
		}
		saved = stored{Payload: string(text), Revision: saved.Revision + 1}
		now := date.Now(ctx)
		if current != nil {
			_, err = query(name, tenant).Update(ctx, db.Values{"payload": saved.Payload, "revision": saved.Revision, "updated_at": now})

			return err
		}

		return db.Table(table).Insert(ctx, db.Values{
			"name": name, "tenant": tenant, "payload": saved.Payload, "revision": saved.Revision, "created_at": now, "updated_at": now,
		})
	})
	if err != nil {
		return err
	}

	return db.AfterCommit(ctx, func(ctx context.Context) error {
		return cache.Memo().Put(ctx, cacheKey(name, tenant), saved, kept)
	})
}

// version returns the group's revision, read with its row locked, which the
// first read inserts so that a save has a row to lock too.
func version(ctx context.Context, name, tenant string) (string, error) {
	found, err := read(ctx, name, tenant, true)
	if err != nil {
		return "", err
	}
	if found == nil {
		now := date.Now(ctx)
		values := db.Values{"name": name, "tenant": tenant, "payload": "{}", "revision": 0, "created_at": now, "updated_at": now}
		if _, err := db.Table(table).InsertOrIgnore(ctx, values); err != nil {
			return "", err
		}
		if found, err = read(ctx, name, tenant, true); err != nil || found == nil {
			return "0", err
		}
	}

	return strconv.FormatInt(found.Revision, 10), nil
}

// sealing encrypts each form.Secret with the application's key.
func sealing(ctx context.Context) json.Options {
	return json.WithMarshalers(json.MarshalToFunc(func(enc *jsontext.Encoder, secret form.Secret) error {
		sealed, err := crypt.EncryptString(ctx, secret.Expose())
		if err != nil {
			return err
		}

		return enc.WriteToken(jsontext.String(sealed))
	}))
}

// opening decrypts each form.Secret, with the application's key or one of its
// previous keys.
func opening(ctx context.Context) json.Options {
	return json.WithUnmarshalers(json.UnmarshalFromFunc(func(dec *jsontext.Decoder, secret *form.Secret) error {
		var sealed string
		if err := json.UnmarshalDecode(dec, &sealed); err != nil {
			return err
		}
		text, err := crypt.DecryptString(ctx, sealed)
		if err != nil {
			return err
		}
		*secret = form.NewSecret(text)

		return nil
	}))
}
