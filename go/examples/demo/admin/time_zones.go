package admin

import (
	"context"
	"os"
	"slices"
	"strings"
	"sync"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
)

// The zones that a user picks from, sorted: those of the zone.tab table that
// the IANA time zone database keeps for this, as the system's database
// installs it beside the zones that time.LoadLocation reads, since Go's
// standard library lists none, and UTC.
var timeZones = sync.OnceValue(func() []string {
	zones := []string{"UTC"}
	table, err := os.ReadFile("/usr/share/zoneinfo/zone.tab")
	if err != nil {
		return zones
	}
	for line := range strings.Lines(string(table)) {
		if strings.HasPrefix(line, "#") {
			continue
		}
		if fields := strings.Split(strings.TrimSpace(line), "\t"); len(fields) >= 3 {
			zones = append(zones, fields[2])
		}
	}
	slices.Sort(zones)

	return zones
})

// timeZoneSelect picks a staff member's zone among every zone as the user
// types, none for the newsroom's own.
func timeZoneSelect(zone **string) *form.Select {
	return form.NewSelect(zone).
		Label(newsroom.Words.Label("staff.time_zone")).
		SearchResultsFunc(timeZonesMatching).
		OptionLabelsFunc(timeZoneLabels).
		Placeholder(newsroom.Words.Label("staff.hanoi")).
		HelperText(newsroom.Words.Label("staff.time_zone_help"))
}

// timeZonesMatching returns the first 50 zones whose name holds search, as
// "Europe/Berlin".
func timeZonesMatching(_ context.Context, search string) ([]schema.SelectOption, error) {
	search = strings.ReplaceAll(strings.ToLower(search), " ", "_")
	var found []schema.SelectOption
	for _, zone := range timeZones() {
		if len(found) == 50 {
			break
		}
		if strings.Contains(strings.ToLower(zone), search) {
			found = append(found, timeZoneOption(zone))
		}
	}

	return found, nil
}

// timeZoneLabels names each of zones that the time zone database has.
func timeZoneLabels(_ context.Context, zones []string) ([]schema.SelectOption, error) {
	var named []schema.SelectOption
	for _, zone := range zones {
		// LoadLocation reads "" as UTC and "Local" as the server's zone.
		if zone == "" || zone == "Local" {
			continue
		}
		if _, err := time.LoadLocation(zone); err == nil {
			named = append(named, timeZoneOption(zone))
		}
	}

	return named, nil
}

func timeZoneOption(zone string) schema.SelectOption {
	return schema.SelectOption{Value: zone, Label: strings.ReplaceAll(zone, "_", " ")}
}

// The zone of a colleague who sets none, the panel's.
const newsroomZone = "Asia/Ho_Chi_Minh"

// inTimeZones keeps the staff who read the panel in one of zones: those who
// set it, and for the newsroom's own, those who set none.
func inTimeZones(_ context.Context, query *model.Builder[models.User], _ *models.User, zones []string) *model.Builder[models.User] {
	if !slices.Contains(zones, newsroomZone) {
		return query.WhereIn("timezone", zones)
	}

	return query.WhereGroup(func(q *model.Builder[models.User]) *model.Builder[models.User] {
		return q.WhereIn("timezone", zones).OrWhereGroup(func(q *model.Builder[models.User]) *model.Builder[models.User] {
			return q.WhereNull("timezone")
		})
	})
}
