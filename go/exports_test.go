package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
)

func TestAnExportsRetentionThatIsntPositiveStopsTheBoot(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).ExportsRetention(0))
	if want := "halogen: the admin panel: the exports' retention 0s isn't positive"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
