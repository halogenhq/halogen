// Package optional turns the zero value into an absent one, for the schema's
// props that a builder leaves out, and back.
package optional

// Of returns a pointer to value, or nil for its type's zero value.
func Of[T comparable](value T) *T {
	var zero T
	if value == zero {
		return nil
	}

	return new(value)
}

// Value returns what value points to, or its type's zero value for nil.
func Value[T any](value *T) T {
	if value == nil {
		var zero T
		return zero
	}

	return *value
}
