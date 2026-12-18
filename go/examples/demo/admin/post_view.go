package admin

import (
	"context"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// The last section loads once it shows.
func postInfolist(p *models.Post) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Title).
			HiddenLabel().
			Size(schema.TextSizeLG).
			Weight(schema.FontWeightSemibold).
			ColumnSpanFull(),
		// The post's short facts read across the page, as a property list,
		// rather than down it.
		form.NewGrid().Columns(3).ColumnSpanFull().Schema(
			entries.NewRelationshipTextEntry(&p.User, "name").Label("Author").SuffixAction[ChangeAuthor](),
			entries.NewTextEntry(&p.Stage).Badge().Labels(stageLabels()...).Colors(stageValueColors()...),
			entries.NewRelationshipTextEntry(&p.Tags, "handle").
				Label("Tags").
				Badge().
				Prefix("#").
				LimitList(5).
				ExpandableLimitedList().
				Placeholder("No tags"),
			entries.NewIconEntry(&p.Published).Boolean(),
			// The lock or the globe beside Private or Public.
			entries.NewIconEntry(&p.Visibility).
				Icons(visibilityIcons()...).
				Colors(visibilityColors()...).
				Labels(visibilityLabels()...),
		),
		entries.NewTextEntry(&p.Excerpt).LineClamp(3).Placeholder("No excerpt yet").ColumnSpanFull(),
		// The server sanitizes the article, so a <script> that reached the
		// database never runs on the page, and shows its private images by
		// signed URLs.
		entries.NewTextEntry(&p.Content).
			HTML().
			FileAttachmentsDisk("local").
			Label("Article").
			Placeholder("Not written yet").
			ColumnSpanFull(),
		// The local disk is private: the cover shows by a signed URL that
		// expires. A cover whose file a cleanup deleted reads as no cover.
		entries.NewImageEntry(&p.Cover).Alt("Cover").Disk("local").CheckFileExistence().Placeholder("No cover").ColumnSpanFull(),
		form.NewGrid().Columns(3).ColumnSpanFull().Schema(
			entries.NewTextEntry(&p.SEOTitle).Label("SEO title").Limit(60).Placeholder("The title"),
			entries.NewTextEntry(&p.Slug).FontFamily(schema.FontFamilyMono).Copyable(),
			entries.NewTextEntry(&p.CanonicalURL).
				Label("Canonical URL").
				Placeholder("Written here").
				Copyable().
				SuffixURLAction(openOriginal()),
		),
		// Only the admins who pay the writers see what a post earns, and the
		// others receive neither the section nor the fee, which reads as the
		// writers' contracts write it, in đồng as Vietnam writes them,
		// whatever the admin's language.
		form.NewSection("Fee").Description("What the magazine pays the writer, in đồng.").VisibleFor(policies.Posts.ViewFee).Schema(
			entries.NewTextEntry(&p.Fee).Money("VND").Locale("vi-VN").Placeholder("No fee"),
		),
		// The editor publishes the post from the heading of when it runs.
		form.NewSection("Publishing").HeaderActions(entries.HeaderAction[Publish]()).Columns(3).Schema(
			entries.NewTextEntry(&p.PublishedAt).
				Since().
				DateTimeTooltip().
				Placeholder("Not published"),
			entries.NewTextEntry(&p.ExpiresOn).Date().Placeholder("Never"),
			entries.NewTextEntry(&p.ReadingTime).Numeric(0).Suffix(" min").Placeholder("Not timed"),
		),
		// Named apart from the activity log's card, which the View page
		// shows under it.
		form.NewSection("Dates, words and comments").Lazy().Collapsible().Schema(
			entries.NewTextEntry(&p.CreatedAt).Label("Created").Since(),
			entries.NewTextEntry(&p.UpdatedAt).Label("Updated").DateTime(),
			entries.NewComputedTextEntry("word_count", words).Label("Words").Tooltip("Counted from the content"),
			entries.NewRelationshipRepeatableEntry(&p.Comments).
				Label("Comments").
				Placeholder("No comments yet").
				Schema(func(c *models.Comment) []form.Component {
					return []form.Component{
						entries.NewTextEntry(&c.Body).HiddenLabel().ColumnSpanFull(),
						entries.NewTextEntry(&c.CreatedAt).Label("Written").Since(),
					}
				}).
				ColumnSpanFull(),
		),
	)
}

func words(_ context.Context, post *models.Post) any {
	return wordCount(post)
}

// In the order the form offers them.
var visibilities = []models.Visibility{models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate}

func visibilityIcons() []schema.ValueIcon {
	icons := map[models.Visibility]schema.Icon{models.VisibilityPublic: schema.IconGlobe, models.VisibilityMembers: schema.IconUsers, models.VisibilityPrivate: schema.IconLock}
	shown := make([]schema.ValueIcon, len(visibilities))
	for i, visibility := range visibilities {
		shown[i] = table.ValueIcon(string(visibility), icons[visibility])
	}

	return shown
}

func visibilityColors() []schema.ValueColor {
	colors := map[models.Visibility]schema.Color{models.VisibilityPublic: schema.ColorSuccess, models.VisibilityMembers: schema.ColorInfo, models.VisibilityPrivate: schema.ColorGray}
	shown := make([]schema.ValueColor, len(visibilities))
	for i, visibility := range visibilities {
		shown[i] = table.ValueColor(string(visibility), colors[visibility])
	}

	return shown
}

func visibilityLabels() []i18n.ValueLabel {
	shown := make([]i18n.ValueLabel, len(visibilities))
	for i, visibility := range visibilities {
		shown[i] = table.ValueLabel(string(visibility), visibility.Label())
	}

	return shown
}
