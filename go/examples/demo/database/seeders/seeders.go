// Package seeders is The Forge's seed: fixed rows from the tables beside it,
// with no fake data, and dates at fixed offsets from the run's date but for
// the readers of The Forge's launch year, so that every run gives the same
// records, keys and order as The Forge's Rust edition, and the HTTP cases and
// the browser scenarios need nothing else.
package seeders

import (
	"context"
	"embed"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/model"
	"go.laravel.com/storage"

	"demo/models"
)

// All are The Forge's seeders: database, which seeds the rest in order.
var All = []laravel.Seeder{
	{Name: "database", Run: database, WithoutEvents: true},
}

func database(ctx context.Context) error {
	for _, seed := range []func(context.Context) error{staff, publications, newsroom, events, audience} {
		if err := seed(ctx); err != nil {
			return err
		}
	}

	return nil
}

// media holds the files that the seed's records name: the covers, the
// venues' photos, the first meetup's deck and the staff's portraits.
//
//go:embed media
var media embed.FS

// store puts the seed's file of each of paths on the disk named disk, under
// the path that its record names.
func store(ctx context.Context, disk string, paths ...string) error {
	for _, path := range paths {
		contents, err := media.ReadFile("media/" + path)
		if err != nil {
			return err
		}
		if err := storage.Use(disk).Put(ctx, path, contents); err != nil {
			return err
		}
	}

	return nil
}

// at returns the moment days from the run's date, at hour:minute UTC.
func at(ctx context.Context, days, hour, minute int) time.Time {
	midnight := date.TodayIn(ctx, time.UTC).AddDays(days).In(time.UTC)

	return midnight.Add(time.Duration(hour)*time.Hour + time.Duration(minute)*time.Minute)
}

// crockford is the alphabet of a ULID's text.
const crockford = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"

// ulidAt returns the key of a row made at moment, a discussion's message,
// which orders the rows by that moment, as a row made live is keyed, and
// stays the same from one run to the next: the moment's milliseconds, with
// no random part.
func ulidAt(moment time.Time) string {
	// A ULID is 26 characters of 5 bits: the first 10 hold the 48 bits of
	// milliseconds, and the 16 after them the random part, zero here.
	milliseconds := uint64(moment.UnixMilli())
	id := []byte("0000000000" + "0000000000000000")
	for i := 9; i >= 0; i-- {
		id[i] = crockford[milliseconds&31]
		milliseconds >>= 5
	}

	return string(id)
}

// member returns the seeded staff member whose email is email.
func member(ctx context.Context, email string) (models.User, error) {
	return model.Query[models.User]().WhereEq("email", email).First(ctx)
}

// title returns the seeded title whose slug is slug, forge or anvil.
func title(ctx context.Context, slug string) (models.Publication, error) {
	return model.Query[models.Publication]().WhereEq("slug", slug).First(ctx)
}
