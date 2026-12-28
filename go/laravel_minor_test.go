package halogen

import (
	"os"
	"strings"
	"testing"
)

func TestTheDoctorNamesTheMinorOfLaravelThatTheModuleRequires(t *testing.T) {
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(mod), "\tgo.laravel.com "+laravelMinor+".") {
		t.Errorf("go.mod requires another Laravel than %s, which the doctor asks for", laravelMinor)
	}
}
