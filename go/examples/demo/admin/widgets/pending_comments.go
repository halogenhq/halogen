package widgets

import (
	"context"
	"time"

	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/models"
)

// PendingComments is the comments waiting for a moderator, newest first, in
// the moderation queue's own table, with its row actions, so that a
// moderator approves one from the dashboard as from the queue.
type PendingComments struct{}

// Heading titles the table, whose own heading is the comments resource's.
func (PendingComments) Heading(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) string {
	return newsroom.Words.Message(ctx, "widgets.pending_comments")
}

// Content opens the comments resource's table on its Pending tab, newest
// first.
func (PendingComments) Content(context.Context, *widgets.Context[models.User, DashboardFilters]) (*widgets.TableWidget[models.Comment], error) {
	return widgets.NewTableWidget[models.Comment]().
		Tab("pending").
		DefaultSort(func(c *models.Comment) *time.Time { return &c.CreatedAt }, table.SortDirectionDesc).
		RecordActions(), nil
}
