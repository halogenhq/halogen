package policies

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/lang"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyIssues lets every staff member read the newsletter's issues.
var ViewAnyIssues = ability.New("IssuePolicy", "view_any", allow)

// CreateIssue lets the editors, who write the newsletter, start an issue.
var CreateIssue = ability.New("IssuePolicy", "create", editors("The editors write the newsletter."))

// UpdateIssue lets the editors compose an issue.
var UpdateIssue = ability.NewRecord("IssuePolicy", "update", func(ctx context.Context, user *models.User, _ *models.Issue) error {
	return editors("The editors write the newsletter.")(ctx, user)
})

// DeleteIssue lets the editors delete an issue.
var DeleteIssue = ability.NewRecord("IssuePolicy", "delete", func(ctx context.Context, user *models.User, _ *models.Issue) error {
	return editors("The editors write the newsletter.")(ctx, user)
})

// SendTestIssue lets the editors mail an issue to themselves.
var SendTestIssue = ability.NewRecord("IssuePolicy", "send_test", func(ctx context.Context, user *models.User, _ *models.Issue) error {
	return editors("The editors write the newsletter.")(ctx, user)
})

// SendIssue lets the editors send an issue that hasn't gone out.
var SendIssue = ability.NewRecord("IssuePolicy", "send", func(ctx context.Context, user *models.User, issue *models.Issue) error {
	if issue.Status == models.IssueStatusSent {
		return auth.Deny(lang.Get(ctx, "The issue is already sent."))
	}

	return editors("The editors write the newsletter.")(ctx, user)
})
