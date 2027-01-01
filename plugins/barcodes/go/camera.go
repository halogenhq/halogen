package barcodes

import (
	"context"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
)

// cameraLabels are the words of the camera, in the reader's language.
type cameraLabels struct {
	Use     string `json:"use"`
	Hint    string `json:"hint"`
	Light   string `json:"light"`
	Stop    string `json:"stop"`
	Refused string `json:"refused"`
	Missing string `json:"missing"`
	Busy    string `json:"busy"`
	Failed  string `json:"failed"`
}

// withCamera is the panel's plugin, whatever the panel's user type.
type withCamera interface{ readsCamera() bool }

func (p *Plugin[U]) readsCamera() bool { return p.hasCamera }

// cameraLabelsIn returns nil where the panel of ctx has no camera.
func cameraLabelsIn(ctx context.Context) *cameraLabels {
	plugin, err := halogen.PluginOf[withCamera](ctx)
	if err != nil || !plugin.readsCamera() {
		return nil
	}

	return &cameraLabels{
		Use:     lang.Get(ctx, "Use the camera"),
		Hint:    lang.Get(ctx, "Hold the code in front of the camera."),
		Light:   lang.Get(ctx, "Flashlight"),
		Stop:    lang.Get(ctx, "Stop the camera"),
		Refused: lang.Get(ctx, "The browser lets this page use no camera. Allow it in the page's settings, or type the code."),
		Missing: lang.Get(ctx, "This device has no camera. Type the code."),
		Busy:    lang.Get(ctx, "Another application uses the camera. Close it, or type the code."),
		Failed:  lang.Get(ctx, "The camera can't read codes now. Type the code."),
	}
}
