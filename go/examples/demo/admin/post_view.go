package admin

import (
	"context"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// The last section loads once it shows.
func postInfolist(p *models.Post) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Title).
			Label(newsroom.Words.Label("posts.title")).
			HiddenLabel().
			Size(schema.TextSizeLG).
			Weight(schema.FontWeightSemibold).
			ColumnSpanFull(),
		// The post's short facts read across the page, as a property list,
		// rather than down it.
		form.NewGrid().Columns(3).ColumnSpanFull().Schema(
			entries.NewRelationshipTextEntry(&p.User, "name").Label(newsroom.Words.Label("posts.author")).SuffixAction[ChangeAuthor](),
			entries.NewTextEntry(&p.Stage).Label(newsroom.Words.Label("posts.stage")).Badge().Labels(stageLabels()...).Colors(stageValueColors()...),
			entries.NewRelationshipTextEntry(&p.Tags, "handle").
				Label(newsroom.Words.Label("posts.tags")).
				Badge().
				Prefix("#").
				LimitList(5).
				ExpandableLimitedList().
				Placeholder(newsroom.Words.Label("posts.no_tags")),
			entries.NewIconEntry(&p.Published).Label(newsroom.Words.Label("posts.is_published")).Boolean(),
			// The lock or the globe beside Private or Public.
			entries.NewIconEntry(&p.Visibility).
				Label(newsroom.Words.Label("posts.visibility")).
				Icons(visibilityIcons()...).
				Colors(visibilityColors()...).
				Labels(visibilityLabels()...),
		),
		entries.NewTextEntry(&p.Excerpt).Label(newsroom.Words.Label("posts.excerpt")).LineClamp(3).Placeholder(newsroom.Words.Label("posts.no_excerpt")).ColumnSpanFull(),
		// The server sanitizes the article, so a <script> that reached the
		// database never runs on the page, and shows its private images by
		// signed URLs.
		entries.NewTextEntry(&p.Content).
			HTML().
			FileAttachmentsDisk("local").
			Label(newsroom.Words.Label("posts.article")).
			Placeholder(newsroom.Words.Label("posts.not_written")).
			ColumnSpanFull(),
		// The local disk is private: the cover shows by a signed URL that
		// expires. A cover whose file a cleanup deleted reads as no cover.
		entries.NewImageEntry(&p.Cover).Label(newsroom.Words.Label("posts.cover")).Alt(newsroom.Words.Label("posts.cover")).Disk("local").CheckFileExistence().Placeholder(newsroom.Words.Label("posts.no_cover")).ColumnSpanFull(),
		form.NewGrid().Columns(3).ColumnSpanFull().Schema(
			entries.NewTextEntry(&p.SEOTitle).Label(newsroom.Words.Label("posts.seo_title")).Limit(60).Placeholder(newsroom.Words.Label("posts.seo_title_placeholder")),
			entries.NewTextEntry(&p.Slug).Label(newsroom.Words.Label("posts.slug")).FontFamily(schema.FontFamilyMono).Copyable(),
			entries.NewTextEntry(&p.CanonicalURL).
				Label(newsroom.Words.Label("posts.canonical_url")).
				Placeholder(newsroom.Words.Label("posts.written_here")).
				Copyable().
				SuffixURLAction(openOriginal()),
		),
		// Only the admins who pay the writers see what a post earns, and the
		// others receive neither the section nor the fee, which reads as the
		// writers' contracts write it, in đồng as Vietnam writes them,
		// whatever the admin's language.
		form.NewSection(newsroom.Words.Label("posts.fee")).Description(newsroom.Words.Label("posts.fee_description")).VisibleFor(policies.ViewFee).Schema(
			entries.NewTextEntry(&p.Fee).Label(newsroom.Words.Label("posts.fee")).Money("VND").Locale("vi-VN").Placeholder(newsroom.Words.Label("posts.no_fee")),
		),
		// The editor publishes the post from the heading of when it runs.
		form.NewSection(newsroom.Words.Label("posts.publishing")).HeaderActions(entries.HeaderAction[Publish]()).Columns(3).Schema(
			entries.NewTextEntry(&p.PublishedAt).
				Label(newsroom.Words.Label("posts.published_at")).
				Since().
				DateTimeTooltip().
				Placeholder(newsroom.Words.Label("posts.not_published")),
			entries.NewTextEntry(&p.ExpiresOn).Label(newsroom.Words.Label("posts.expires_on")).Date().Placeholder(newsroom.Words.Label("posts.never")),
			entries.NewTextEntry(&p.ReadingTime).Label(newsroom.Words.Label("posts.reading_time")).Numeric(0).Suffix(newsroom.Words.Label("posts.minutes_after")).Placeholder(newsroom.Words.Label("posts.not_timed")),
		),
		// Named apart from the activity log's card, which the View page
		// shows under it.
		form.NewSection(newsroom.Words.Label("posts.dates_words_comments")).Lazy().Collapsible().Schema(
			entries.NewTextEntry(&p.CreatedAt).Label(newsroom.Words.Label("posts.created")).Since(),
			entries.NewTextEntry(&p.UpdatedAt).Label(newsroom.Words.Label("posts.updated")).DateTime(),
			entries.NewComputedTextEntry("word_count", words).Label(newsroom.Words.Label("posts.words")).Tooltip(newsroom.Words.Label("posts.words_tooltip")),
			entries.NewRelationshipRepeatableEntry(&p.Comments).
				Label(newsroom.Words.Label("posts.comments")).
				Placeholder(newsroom.Words.Label("comments.empty_heading")).
				Schema(func(c *models.Comment) []form.Component {
					return []form.Component{
						entries.NewTextEntry(&c.Body).HiddenLabel().ColumnSpanFull(),
						entries.NewTextEntry(&c.CreatedAt).Label(newsroom.Words.Label("posts.comment_written")).Since(),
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
