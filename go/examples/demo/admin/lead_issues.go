package admin

import (
	"context"

	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
)

// PostIssues is the issues that lead with a post, on the post's pages. An
// editor drafts the issue that leads with the post from here, or makes a
// draft lead with it, and lets it go. The issue's morph_to relation lead
// holds the post's type and key.
func PostIssues() *halogen.RelationManager[models.Post, models.Issue, models.User] {
	return leadIssues(panels.NewRelationManager(func(p *models.Post) *[]models.Issue { return &p.Issues }))
}

// MeetupIssues is the issues that lead with a meetup, on the meetup's pages,
// where the community team sees which issue announces it.
func MeetupIssues() *halogen.RelationManager[models.Meetup, models.Issue, models.User] {
	return leadIssues(panels.NewRelationManager(func(m *models.Meetup) *[]models.Issue { return &m.Issues }))
}

// The issue's number and subject, which a draft starts from: the issue's own pages write the rest. A sent issue keeps
// the lead it went out with.
func leadIssues[O any](manager *halogen.RelationManager[O, models.Issue, models.User]) *halogen.RelationManager[O, models.Issue, models.User] {
	return manager.
		Title("Issues that led with it").
		Icon(schema.IconSend).
		RecordTitleAttribute(func(i *models.Issue) *string { return &i.Subject }).
		FormLockedFunc(func(ctx context.Context, issue *models.Issue) (string, error) {
			if issue.Status == models.IssueStatusSent {
				return lang.Get(ctx, "This issue has been sent, so it can't change"), nil
			}
			return "", nil
		}).
		Form(func(i *models.Issue) *form.Form {
			return form.New(
				form.NewTextInput(&i.Number).Required().MinValue(1).Unique().DisabledOn(schema.OperationEdit),
				form.NewTextInput(&i.Subject).
					Required().
					MaxLength(150).
					MergeTags(form.Option(string(models.SubscriberTagFirstName), "First name")),
			)
		}).
		Table(func(i *models.Issue) *table.Table {
			return table.New(
				table.NewTextColumn(&i.Number).Prefix("#").Sortable(),
				table.NewTextColumn(&i.Subject).Searchable().Limit(60).Grow(),
				table.NewTextColumn(&i.Status).Badge().
					Labels(issueStatusLabels()...).
					Colors(table.ValueColor(models.IssueStatusScheduled, schema.ColorWarning), table.ValueColor(models.IssueStatusSent, schema.ColorSuccess)),
				table.NewTextColumn(&i.SendAt).Label("Sends").DateTime(),
			).DefaultSort(&i.Number, table.SortDirectionDesc)
		}).
		HeaderActions(
			action.NewCreateAction(),
			action.NewAssociateAction().Scope(func(query *model.Builder[models.Issue]) *model.Builder[models.Issue] {
				return query.Where("status", "!=", models.IssueStatusSent)
			}),
		).
		RecordActions(
			action.NewEditAction(),
			action.NewDissociateAction().VisibleFunc(func(i *models.Issue) bool { return i.Status != models.IssueStatusSent }),
		)
}
