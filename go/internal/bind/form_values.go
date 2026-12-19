package bind

// FormValues is what a form's values hold beside their record: the probe
// that resolves the record's fields, the fields whose values the write
// takes, or that the page shows, and what went wrong as a hook read or set
// them. Field, when set, finds the form's field of a column that a hook
// sets, whose value the write takes from then on.
type FormValues struct {
	Probe   *Probe
	Written []Input
	Field   func(column string) (Input, bool)
	Err     error
	// Extra points to the form's extra input, or is nil for a form without
	// one, and Filled names its fields that the request sent or a hook set.
	Extra  any
	Filled []string
}

// FormData is what a form.FormData holds: a record, a pointer to a model,
// and the values of a form's write on it.
type FormData struct {
	record any
	values *FormValues
}

// Hold makes d hold values on record. A probe of record, and of the form's
// extra input, resolves their fields unless values come with one.
func (d *FormData) Hold(record any, values *FormValues) {
	if values.Probe == nil {
		values.Probe = ProbeOf(record)
		if values.Extra != nil {
			values.Probe.WithExtra(ProbeOf(values.Extra))
		}
	}
	d.record, d.values = record, values
}

// Held returns the record and the values that d holds.
func (d *FormData) Held() (any, *FormValues) {
	return d.record, d.values
}
