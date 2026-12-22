package tests

//#region test-and-deploy/test-extensions/6
import (
	"halogenhq.dev/halogen/halogentest"

	"shop/models"
)

// RateCard is a carrier's service and the zone it ships to, which the
// shipping service keeps.
type RateCard struct {
	Service string `json:"service"`
	Zone    string `json:"zone"`
}

func fixtures(admin *models.User) *halogentest.StoreFixtures[RateCard, models.User] {
	return halogentest.NewStoreFixtures(admin, func(c *RateCard) *string { return &c.Service },
		"dhl-express", "ups-ground", "usps-priority").
		Search("ground", "ups-ground").
		Sort(func(c *RateCard) *string { return &c.Zone }).
		Outside("fedex-freight")
}

//#endregion test-and-deploy/test-extensions/6
