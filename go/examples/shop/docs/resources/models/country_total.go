// Package models holds the model over a view for "Model Keys and Connections".
package models

//#region resources/models/view
import "go.laravel.com/model"

type CountryTotal struct {
	model.Model

	ID        string `json:"country" db:"country"`
	Customers int64  `json:"customers"`
}

//#endregion resources/models/view
