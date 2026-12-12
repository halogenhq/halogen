package policies

import (
	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyIssues lets every staff member read the newsletter's issues.
func ViewAnyIssues() auth.Ability[models.User] {
	return allow
}

// CreateIssue lets the editors, who write the newsletter, start an issue.
func CreateIssue() auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}

// UpdateIssue lets the editors compose an issue.
func UpdateIssue(*models.Issue) auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}

// DeleteIssue lets the editors delete an issue.
func DeleteIssue(*models.Issue) auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}
