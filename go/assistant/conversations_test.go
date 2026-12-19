package assistant

import "testing"

func TestAPanelsPlacesAreItsOwnTenantsButNoNestedPanels(t *testing.T) {
	for _, place := range []struct {
		place string
		owned bool
	}{
		{"/admin", true},
		{"/admin/7", true},
		{"/admin/desk", false},
		{"/admin/desk/7", false},
		{"/administration", false},
	} {
		if owned := isPlaceOf(place.place, "/admin", true, []string{"/admin/desk"}); owned != place.owned {
			t.Errorf("%s is the panel's: %v", place.place, owned)
		}
	}
	if isPlaceOf("/admin/7", "/admin", false, nil) {
		t.Error("a panel without tenants owns a tenant's place")
	}
	// The LIKE pattern that finds the rows reads _ as any character.
	if isPlaceOf("/new-desk/7", "/new_desk", true, nil) {
		t.Error("/new_desk owns /new-desk's tenant")
	}
}
