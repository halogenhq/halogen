package admin

//#region extending/custom-components/8
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"
)

// StockLevelProps is what the stock's bar receives, in a cell and in an
// entry.
type StockLevelProps struct {
	// ReorderAt is the number of units below which the bar shows the
	// warning color.
	ReorderAt int `json:"reorderAt"`
	// FullAt is the number of units that fills the bar.
	FullAt int `json:"fullAt"`
}

// The shop reorders below 10 units, and a full shelf holds 100.
var levels = StockLevelProps{ReorderAt: 10, FullAt: 100}

// StockLevel returns the column of field, a stock count, whose cells the
// StockLevel component draws.
func StockLevel(field *int) *table.CustomColumn {
	return table.NewCustomColumn(field, "StockLevel").Props(levels)
}

// StockLevelEntry returns the entry of field, a stock count, that the
// StockLevelEntry component draws.
func StockLevelEntry(field *int) *entries.CustomEntry {
	return entries.NewCustomEntry(field, "StockLevelEntry").Props(levels)
}

//#endregion extending/custom-components/8
