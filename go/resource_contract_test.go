package halogen_test

import (
	"os"
	"os/exec"
	"strings"
	"testing"
)

func TestAResourceOfAnotherUserTypeDoesNotCompile(t *testing.T) {
	built, err := exec.Command("go", "build", "-o", os.DevNull, "./testdata/wronguser").CombinedOutput()
	if err == nil {
		t.Fatal("a panel of the staff takes a resource of the readers")
	}
	// The compiler names the method whose type carries the user's.
	if !strings.Contains(string(built), "does not implement halogen.PanelResource") || !strings.Contains(string(built), "panelResource") {
		t.Errorf("the build fails for another reason than the resource's user type:\n%s", built)
	}
}

func TestASocialLoginWithoutALookupDoesNotCompile(t *testing.T) {
	built, err := exec.Command("go", "build", "-o", os.DevNull, "./testdata/socialloginwithoutlookup").CombinedOutput()
	if err == nil {
		t.Fatal("a panel offers a social login that finds no user")
	}
	if !strings.Contains(string(built), "FindForSocialLogin") {
		t.Errorf("the build fails for another reason than the user's missing lookup:\n%s", built)
	}
}
