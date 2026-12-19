package halogen

import (
	"context"

	"halogenhq.dev/halogen/internal/doctor"
)

func (p *Panel[U]) Checkup(ctx context.Context) (doctor.Report, error) {
	return p.engine.Checkup(ctx)
}
