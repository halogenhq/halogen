package halogen

// DefaultFuncColumns returns the columns of the form's fields whose
// DefaultFunc computes their default for each request, such as the user's
// own key, which a schema snapshot redacts.
func (r *Resource[M, U]) DefaultFuncColumns() []string {
	var columns []string
	for _, input := range r.inputs {
		if input.DefaultFunc != nil {
			columns = append(columns, input.Field.Column)
		}
	}

	return columns
}
