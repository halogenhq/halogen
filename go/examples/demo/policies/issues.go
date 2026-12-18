package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// ViewAnyIssues lets every staff member read the newsletter's issues.
func ViewAnyIssues() auth.Ability[models.User] {
	return allow
}

// CreateIssue lets the editors, who write the newsletter, start an issue.
func CreateIssue() auth.Ability[models.User] {
	return editors("refusals.editors_write_newsletter")
}

// UpdateIssue lets the editors compose an issue.
func UpdateIssue(*models.Issue) auth.Ability[models.User] {
	return editors("refusals.editors_write_newsletter")
}

// DeleteIssue lets the editors delete an issue.
func DeleteIssue(*models.Issue) auth.Ability[models.User] {
	return editors("refusals.editors_write_newsletter")
}

// SendTestIssue lets the editors mail an issue to themselves.
func SendTestIssue(*models.Issue) auth.Ability[models.User] {
	return editors("refusals.editors_write_newsletter")
}

// SendIssue lets the editors send an issue that hasn't gone out.
func SendIssue(issue *models.Issue) auth.Ability[models.User] {
	if issue.Status == models.IssueStatusSent {
		return func(ctx context.Context, _ *models.User) error {
			return auth.Deny(models.Records.Message(ctx, "refusals.issue_sent"))
		}
	}

	return editors("refusals.editors_write_newsletter")
}
