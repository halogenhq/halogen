package plugins

import (
	"io/fs"
	"testing"
)

func TestTheModuleServesItsScriptAndStylesheet(t *testing.T) {
	if module() == nil {
		t.Fatal("the module is nil")
	}
	for _, name := range []string{"stock-alerts.js", "stock-alerts.css"} {
		if _, err := fs.Stat(bundle, name); err != nil {
			t.Error(err)
		}
	}
}
