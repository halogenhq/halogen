package halogen

import "testing"

func TestTheContractsIconPropertiesAreThoseThatHoldIcons(t *testing.T) {
	properties, err := iconProperties()
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"icon", "icons", "prefixIcon", "hintIcon", "emptyStateIcon"} {
		if !properties[name] {
			t.Errorf("%s isn't one of the contract's icon properties", name)
		}
	}
	for _, name := range []string{"color", "iconColor", "iconPosition", "iconSize", "label"} {
		if properties[name] {
			t.Errorf("%s is one of the contract's icon properties", name)
		}
	}
}
