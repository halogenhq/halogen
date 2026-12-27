// Package migrations holds the migrations of docs/prologue/upgrade/0-8.md.
package migrations

import "go.laravel.com/db"

// All are the migrations as make:migration lists them.
var All = []db.Migration{
	{Name: "2026_12_28_090000_add_record_title_to_activity_log_table", Run: addRecordTitleToActivityLogTable},
	{Name: "2026_12_28_090001_name_tabs_and_lenses_apart", Run: nameTabsAndLensesApart},
	{Name: "2026_12_28_090002_name_tabs_and_lenses_together", Run: nameTabsAndLensesTogether},
}
