package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"
)

// IssuePolicy says who writes and sends the newsletter's issues.
type IssuePolicy struct{}

// Issues is the issues' policy.
var Issues IssuePolicy

// ViewAny lets every staff member read the newsletter's issues.
func (IssuePolicy) ViewAny() auth.Ability[models.User] {
	return allow
}

// Create lets the editors, who write the newsletter, start an issue.
func (IssuePolicy) Create() auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}

// Update lets the editors compose an issue.
func (IssuePolicy) Update(*models.Issue) auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}

// Delete lets the editors delete an issue.
func (IssuePolicy) Delete(*models.Issue) auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}

// SendTest lets the editors mail an issue to themselves.
func (IssuePolicy) SendTest(*models.Issue) auth.Ability[models.User] {
	return editors("The editors write the newsletter.")
}

// Send lets the editors send an issue that hasn't gone out.
func (IssuePolicy) Send(issue *models.Issue) auth.Ability[models.User] {
	if issue.Status == models.IssueStatusSent {
		return func(context.Context, *models.User) error { return auth.Deny("The issue is already sent.") }
	}

	return editors("The editors write the newsletter.")
}
