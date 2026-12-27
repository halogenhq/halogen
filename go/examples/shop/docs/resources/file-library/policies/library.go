// Package policies holds the policies of the page "Building a File Library"
// (docs/resources/file-library.md).
package policies

import (
	"context"

	"go.laravel.com/auth"

	library "shop/docs/resources/file-library/models"
	"shop/models"
)

type (
	// Asset is the page's.
	Asset = library.Asset
	// Folder is the page's.
	Folder = library.Folder
	// Campaign is the page's.
	Campaign = library.Campaign
)

//#region resources/file-library/policy

// ViewAnyAssets lets the whole team list the library.
func ViewAnyAssets() auth.Ability[models.User] { return everyone }

// CreateAsset lets the whole team add a picture.
func CreateAsset() auth.Ability[models.User] { return everyone }

// UpdateAsset lets an admin alone change a picture.
func UpdateAsset(*Asset) auth.Ability[models.User] { return admins }

// DeleteAsset lets an admin alone delete a picture.
func DeleteAsset(*Asset) auth.Ability[models.User] { return admins }

func everyone(context.Context, *models.User) error { return nil }

func admins(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

//#endregion resources/file-library/policy

// ViewAnyFolders lets the whole team list the folders.
func ViewAnyFolders() auth.Ability[models.User] { return everyone }

// CreateFolder lets the whole team add a folder.
func CreateFolder() auth.Ability[models.User] { return everyone }

// UpdateFolder lets an admin alone change a folder.
func UpdateFolder(*Folder) auth.Ability[models.User] { return admins }

// DeleteFolder lets an admin alone delete a folder.
func DeleteFolder(*Folder) auth.Ability[models.User] { return admins }

// ViewAnyCampaigns lets the whole team list the campaigns.
func ViewAnyCampaigns() auth.Ability[models.User] { return everyone }

// CreateCampaign lets the whole team add a campaign.
func CreateCampaign() auth.Ability[models.User] { return everyone }

// UpdateCampaign lets the whole team change a campaign.
func UpdateCampaign(*Campaign) auth.Ability[models.User] { return everyone }

// DeleteCampaign lets the whole team delete a campaign.
func DeleteCampaign(*Campaign) auth.Ability[models.User] { return everyone }
