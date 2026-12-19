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

func TestANavigationItemTakesAPanelsMember(t *testing.T) {
	built, err := exec.Command("go", "build", "-o", os.DevNull, "./testdata/navigationtargets").CombinedOutput()
	if err == nil {
		t.Fatal("the navigation items take a name")
	}
	for _, method := range []string{"BindResourceItem", "BindPageItem", "BindClusterItem", "BindParentItem"} {
		if !strings.Contains(string(built), "missing method "+method) {
			t.Errorf("the build doesn't refuse a name for want of %s:\n%s", method, built)
		}
	}
}

func TestAHostsOwnTypeIsNoBuilder(t *testing.T) {
	built, err := exec.Command("go", "build", "-o", os.DevNull, "./testdata/hostbinders").CombinedOutput()
	if err == nil {
		t.Fatal("a resource takes a host's own table and action")
	}
	for _, refusal := range []string{"(wrong type for method BindTable)", "(missing method BindAction)"} {
		if !strings.Contains(string(built), refusal) {
			t.Errorf("the build doesn't refuse with %s:\n%s", refusal, built)
		}
	}
}

func TestASetterOfOneFieldTakesItsPointer(t *testing.T) {
	built, err := exec.Command("go", "build", "-o", os.DevNull, "./testdata/fieldvalues").CombinedOutput()
	if err == nil {
		t.Fatal("the setters of one field take its value")
	}
	for _, call := range []string{"list.DefaultSort", "tab.Filter", "tab.Constraint", "chip.Removing", "action.NewCopyClientAction", "action.NewSetClientAction"} {
		if !strings.Contains(string(built), "in call to "+call+", type string of p.") {
			t.Errorf("the build doesn't refuse %s a field's value:\n%s", call, built)
		}
	}
}
