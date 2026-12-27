package localize

import "time"

// At returns the moment at which the clocks of zone show the date and time
// of wall. A time that a change of the clocks skips gives the moment after
// it, by as much, where time.Date promises neither side.
func At(wall time.Time, zone *time.Location) time.Time {
	year, month, day := wall.Date()
	utc := time.Date(year, month, day, wall.Hour(), wall.Minute(), wall.Second(), wall.Nanosecond(), time.UTC)
	at := time.Date(year, month, day, wall.Hour(), wall.Minute(), wall.Second(), wall.Nanosecond(), zone)
	if _, offset := at.Zone(); at.Add(time.Duration(offset) * time.Second).Equal(utc) {
		return at
	}
	_, before := at.AddDate(0, 0, -1).Zone()

	return utc.Add(-time.Duration(before) * time.Second).In(zone)
}
