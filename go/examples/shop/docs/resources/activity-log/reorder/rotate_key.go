package admin

import (
	"context"

	"halogenhq.dev/halogen/action"
)

func rotated(ctx context.Context, old, key string) error {
	//#region resources/activity-log/secret
	return action.Changed(ctx, action.NewChange("api_key", "Carrier API key", old, key).Secret())
	//#endregion resources/activity-log/secret
}
