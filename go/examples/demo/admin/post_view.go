package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// postInfolist is what a post's View page shows: the post as readers meet
// it, then when it went out, and last, loaded once the section shows, its
// dates, its length and its comments.
func postInfolist(p *models.Post) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Title).
			HiddenLabel().
			Size(schema.TextSizeLG).
			Weight(schema.FontWeightSemibold).
			ColumnSpanFull(),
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
		// The lock or the globe says Private or Public on hover and to a
		// screen reader.
		entries.NewIconEntry(&p.Visibility).
			Icons(visibilityIcons()...).
			Colors(visibilityColors()...).
			Labels(visibilityLabels()...).
			IconOnly(),
		entries.NewTextEntry(&p.Excerpt).LineClamp(3).Placeholder("No excerpt yet").ColumnSpanFull(),
		// The server sanitizes the article, so a <script> that reached the
		// database never runs on the page.
		entries.NewTextEntry(&p.Content).
			HTML().
			Label("Article").
			Placeholder("Not written yet").
			ColumnSpanFull(),
		// The local disk is private: the cover shows by a signed URL that
		// expires.
		entries.NewImageEntry(&p.Cover).Alt("Cover").Disk("local").Placeholder("No cover").ColumnSpanFull(),
		entries.NewTextEntry(&p.SEOTitle).Label("SEO title").Limit(60).Placeholder("The title"),
		entries.NewTextEntry(&p.Slug).FontFamily(schema.FontFamilyMono).Copyable(),
		entries.NewTextEntry(&p.CanonicalURL).
			Label("Canonical URL").
			Placeholder("Written here").
			Copyable().
			SuffixURLAction(openOriginal()),
		// Only the admins who pay the writers see what a post earns, and the
		// others never receive it. The fee reads as the writers' contracts
		// write it, in đồng as Vietnam writes them, whatever the admin's
		// language.
		entries.NewTextEntry(&p.Fee).Money("VND").Locale("vi-VN").Placeholder("No fee").VisibleFor(policies.ViewFee),
		// The editor publishes the post from the heading of when it runs.
		form.NewSection("Publishing").HeaderActions(entries.HeaderAction[Publish]()).Schema(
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

// words is a post's word count, as a computed entry shows it.
func words(post *models.Post) any {
	return wordCount(post)
}

// visibilities is every visibility, in the order the form offers them.
var visibilities = []models.Visibility{models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate}

// visibilityIcons returns the icon of each visibility, by its value.
func visibilityIcons() []schema.ValueIcon {
	icons := map[models.Visibility]schema.Icon{models.VisibilityPublic: schema.IconGlobe, models.VisibilityMembers: schema.IconUsers, models.VisibilityPrivate: schema.IconLock}
	shown := make([]schema.ValueIcon, len(visibilities))
	for i, visibility := range visibilities {
		shown[i] = table.ValueIcon(string(visibility), icons[visibility])
	}

	return shown
}

// visibilityColors returns the color of each visibility's icon, by its
// value.
func visibilityColors() []schema.ValueColor {
	colors := map[models.Visibility]schema.Color{models.VisibilityPublic: schema.ColorSuccess, models.VisibilityMembers: schema.ColorInfo, models.VisibilityPrivate: schema.ColorGray}
	shown := make([]schema.ValueColor, len(visibilities))
	for i, visibility := range visibilities {
		shown[i] = table.ValueColor(string(visibility), colors[visibility])
	}

	return shown
}

// visibilityLabels returns the name of each visibility, by its value.
func visibilityLabels() []schema.ValueLabel {
	shown := make([]schema.ValueLabel, len(visibilities))
	for i, visibility := range visibilities {
		shown[i] = table.ValueLabel(string(visibility), visibility.Label())
	}

	return shown
}
