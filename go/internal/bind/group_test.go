package bind

import (
	"context"
	"testing"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/localize"
)

func TestADayHoldsTheRecordsFromItsFirstMomentToItsLastInTheRequestsTimeZone(t *testing.T) {
	hanoi, err := time.LoadLocation("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	ctx := localize.WithTimezone(context.Background(), hanoi)
	instants := Group{Column: "created_at", Date: true}
	first, last, ok := instants.Day(ctx, "2026-03-04")
	if !ok {
		t.Fatal("2026-03-04 names no day")
	}
	if want := time.Date(2026, 3, 3, 17, 0, 0, 0, time.UTC); first != want {
		t.Errorf("the day starts at %v, want %v", first, want)
	}
	if want := time.Date(2026, 3, 4, 16, 59, 59, 999999000, time.UTC); last != want {
		t.Errorf("the day ends at %v, want %v", last, want)
	}
	if _, _, ok := instants.Day(ctx, "someday"); ok {
		t.Error("a key that names no day has bounds")
	}
	dates := Group{Column: "expires_on", Date: true, Dates: true}
	first, last, _ = dates.Day(ctx, "2026-03-04")
	if day := (date.Date{Year: 2026, Month: time.March, Day: 4}); first != day || last != day {
		t.Errorf("a day of dates runs from %v to %v, want %v", first, last, day)
	}
	if _, _, ok := (Group{Column: "status"}).Day(ctx, "2026-03-04"); ok {
		t.Error("a group by values has days")
	}
}
