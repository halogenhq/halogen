package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region infolists/icon-entry/11

// ContactChannelsInfolist lets the channels' icons wrap.
func ContactChannelsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewIconEntry(&c.ContactChannels).
			Icons(
				table.ValueIcon(models.ContactChannelEmail, schema.IconMail),
				table.ValueIcon(models.ContactChannelSMS, schema.IconMessageSquare),
				table.ValueIcon(models.ContactChannelPhone, schema.IconPhone),
			).
			Labels(
				table.ValueLabel(models.ContactChannelEmail, "Email"),
				table.ValueLabel(models.ContactChannelSMS, "SMS"),
				table.ValueLabel(models.ContactChannelPhone, "Phone"),
			).
			Wrap(),
	)
}

//#endregion infolists/icon-entry/11
