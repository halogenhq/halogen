package halogen

// A schema snapshot redacts these defaults, which differ for each request.
func (r *resource) defaultFuncColumns() []string {
	var columns []string
	for _, input := range r.resolved.inputs {
		if input.DefaultFunc != nil {
			columns = append(columns, input.Field.Column)
		}
	}

	return columns
}
