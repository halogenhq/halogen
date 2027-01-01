package halogen

import "halogenhq.dev/halogen/internal/bind"

// A schema snapshot redacts these defaults, which differ for each request.
func (r *resource) defaultFuncColumns() []string {
	var columns []string
	for _, input := range bind.FieldsOf(r.resolved.inputs, "") {
		if input.DefaultFunc != nil {
			columns = append(columns, input.Field.Column)
		}
	}

	return columns
}
