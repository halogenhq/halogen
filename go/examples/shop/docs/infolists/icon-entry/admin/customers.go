package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

//#region infolists/icon-entry/11

// ContactChannelsInfolist lets the channels' icons wrap.
func ContactChannelsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&c.ContactChannels).
			EnumIcons(models.ContactChannels...).
			EnumLabels(models.ContactChannels...).
			Wrap(),
	)
}

//#endregion infolists/icon-entry/11
