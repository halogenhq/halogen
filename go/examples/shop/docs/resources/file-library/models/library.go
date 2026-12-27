// Package models holds the models of the page "Building a File Library"
// (docs/resources/file-library.md).
package models

import shop "shop/models"

// User is Shop's.
type User = shop.User

//#region resources/file-library/models

// Folder is a folder of the library, on its own or in another one.
type Folder struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	ParentID *int64 `json:"parent_id"`

	Parent *Folder `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
}

// Asset is a picture that many records may use.
type Asset struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	// File is the path of the picture on the public disk.
	File     string `json:"file"`
	FolderID *int64 `json:"folder_id"`

	Folder *Folder `json:"folder,omitzero" model:"belongs_to"`
}

// Campaign is an email campaign, which opens with a picture of the library.
type Campaign struct {
	ID        int64  `json:"id"`
	Name      string `json:"name"`
	PictureID int64  `json:"picture_id"`

	Picture *Asset `json:"picture,omitzero" model:"belongs_to"`
}

//#endregion resources/file-library/models
