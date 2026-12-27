package halogen

import (
	"os"
	"testing"

	"golang.org/x/mod/modfile"
	"golang.org/x/mod/semver"
)

func TestTheDoctorNamesTheMinorOfLaravelThatTheModuleRequires(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	mod, err := modfile.Parse("go.mod", data, nil)
	if err != nil {
		t.Fatal(err)
	}
	for _, require := range mod.Require {
		if require.Mod.Path == "go.laravel.com" {
			if minor := semver.MajorMinor(require.Mod.Version); minor != laravelMinor {
				t.Errorf("go.mod requires Laravel %s, and the doctor asks for %s", minor, laravelMinor)
			}

			return
		}
	}
	t.Error("go.mod requires no Laravel")
}
