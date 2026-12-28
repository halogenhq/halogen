package localize

import (
	"testing"
	"time"
)

func TestAWallTimeThatTheClocksSkipIsTheMomentAfterItAndOneTheyRepeatTheFirst(t *testing.T) {
	for _, test := range []struct{ zone, wall, want string }{
		{"Asia/Ho_Chi_Minh", "2026-03-08T02:30:00Z", "2026-03-07T19:30:00Z"},
		{"America/New_York", "2026-03-08T02:30:00Z", "2026-03-08T07:30:00Z"},
		{"America/New_York", "2026-03-08T03:30:00Z", "2026-03-08T07:30:00Z"},
		{"Africa/Cairo", "2026-04-24T00:00:00Z", "2026-04-23T22:00:00Z"},
		{"America/New_York", "2026-11-01T01:30:00Z", "2026-11-01T05:30:00Z"},
		{"America/New_York", "2026-11-01T02:30:00Z", "2026-11-01T07:30:00Z"},
		{"Asia/Amman", "2021-10-29T00:00:00Z", "2021-10-28T21:00:00Z"},
	} {
		zone, err := time.LoadLocation(test.zone)
		if err != nil {
			t.Fatal(err)
		}
		wall, err := time.Parse(time.RFC3339, test.wall)
		if err != nil {
			t.Fatal(err)
		}
		if got := At(wall, zone).UTC().Format(time.RFC3339); got != test.want {
			t.Errorf("%s in %s is %s, not %s", test.wall, test.zone, got, test.want)
		}
	}
}
