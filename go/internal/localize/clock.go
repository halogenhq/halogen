package localize

import "time"

// Wall returns the date and time that the clocks of zone show at a moment,
// as a time in UTC.
func Wall(at time.Time, zone *time.Location) time.Time {
	at = at.In(zone)
	year, month, day := at.Date()

	return time.Date(year, month, day, at.Hour(), at.Minute(), at.Second(), at.Nanosecond(), time.UTC)
}

// At returns the moment at which the clocks of zone show the date and time
// of wall. A time that a change of the clocks skips gives the moment after
// it, by as much, and one that a change repeats the first of the two, where
// time.Date promises neither.
func At(wall time.Time, zone *time.Location) time.Time {
	year, month, day := wall.Date()
	utc := time.Date(year, month, day, wall.Hour(), wall.Minute(), wall.Second(), wall.Nanosecond(), time.UTC)
	_, before := utc.AddDate(0, 0, -1).In(zone).Zone()
	first := utc.Add(-time.Duration(before) * time.Second).In(zone)
	at := time.Date(year, month, day, wall.Hour(), wall.Minute(), wall.Second(), wall.Nanosecond(), zone)
	if !Wall(first, zone).Equal(utc) && Wall(at, zone).Equal(utc) {
		return at
	}

	return first
}
