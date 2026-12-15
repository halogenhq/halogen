package halogen

// A schema snapshot redacts these defaults, which differ for each request.
func (r *Resource[M, U]) defaultFuncColumns() []string {
	var columns []string
	for _, input := range r.inputs {
		if input.DefaultFunc != nil {
			columns = append(columns, input.Field.Column)
		}
	}

	return columns
}
