package admin

import (
	"context"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// The article in the main column, and beside it where the post stands, who
// wrote it and how search engines see it. On a phone, where it stands comes
// first. The comments load once their section shows.
func postInfolist(p *models.Post) *entries.Infolist {
	return entries.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
		form.NewGroup().Schema(
			form.NewSection("Article").Schema(
				entries.NewTextEntry(&p.Excerpt).LineClamp(3).Placeholder("No excerpt yet").ColumnSpanFull(),
				// The server sanitizes the article, so a <script> that reached the
				// database never runs on the page, and shows its private images by
				// signed URLs.
				entries.NewTextEntry(&p.Content).
					HTML().
					CustomBlock(meetupCard).
					FileAttachmentsDisk("local").
					Label("Article").
					HiddenLabel().
					Placeholder("Not written yet").
					ColumnSpanFull(),
				// The local disk is private: the cover shows by a signed URL that
				// expires. A cover whose file a cleanup deleted reads as no cover.
				entries.NewImageEntry(&p.Cover).Alt("Cover").Disk("local").CheckFileExistence().Placeholder("No cover").ColumnSpanFull(),
			),
			form.NewSection("Comments").Lazy().Schema(
				entries.NewRelationshipRepeatableEntry(&p.Comments).
					Label("Comments").
					HiddenLabel().
					Placeholder("No comments yet").
					ResponsiveColumns(from(schema.ContainerSizeMD, 1, 4)).
					Schema(func(c *models.Comment) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&c.Body).HiddenLabel().ColumnSpan(3),
							entries.NewTextEntry(&c.CreatedAt).
								Label("Written").
								HiddenLabel().
								Since().
								Size(schema.TextSizeXS).
								Color(schema.ColorGray).
								Alignment(schema.AlignmentEnd),
						}
					}).
					ColumnSpanFull(),
			),
		),
		form.NewGroup().WithoutGrow().Schema(
			form.NewSection("Publishing").ResponsiveColumns(from(schema.ContainerSizeLG, 2, 3)).ColumnOrder(always(-1)).Schema(
				entries.NewTextEntry(&p.Stage).Badge().EnumLabels(workflow...).EnumColors(workflow...).EnumIcons(workflow...),
				// The lock or the globe beside Private or Public.
				entries.NewIconEntry(&p.Visibility).
					EnumIcons(visibilities...).
					EnumColors(visibilities...).
					EnumLabels(visibilities...).
					Size(schema.IconSizeSM),
				entries.NewIconEntry(&p.Published).Boolean().Size(schema.IconSizeSM),
				entries.NewTextEntry(&p.PublishedAt).
					Since().
					DateTimeTooltip().
					Placeholder("Not published"),
				entries.NewTextEntry(&p.ExpiresOn).Date().Placeholder("No expiry"),
				// Only the admins who pay the writers see what a post earns, and
				// the others never receive it. It reads as the writers' contracts
				// write it, in đồng as Vietnam writes them, whatever the admin's
				// language.
				entries.NewTextEntry(&p.Fee).Money("VND").Locale("vi-VN").Placeholder("No fee").VisibleFor(policies.ViewFee),
			),
			form.NewSection("Details").ResponsiveColumns(always(2)).Schema(
				entries.NewRelationshipTextEntry(&p.User, "name").Label("Author").Avatar().SuffixAction[ChangeAuthor]().ColumnSpanFull(),
				entries.NewRelationshipTextEntry(&p.Tags, "handle").
					Label("Tags").
					Badge().
					Prefix("#").
					LimitList(5).
					ExpandableLimitedList().
					Placeholder("No tags").
					ColumnSpanFull(),
				entries.NewTextEntry(&p.ReadingTime).Numeric(0).Suffix(" min").Placeholder("Not timed"),
				entries.NewComputedTextEntry("word_count", words).Label("Words").Tooltip("Counted from the content"),
				entries.NewTextEntry(&p.CreatedAt).Label("Created").Since(),
				entries.NewTextEntry(&p.UpdatedAt).Label("Updated").DateTime(),
			),
			form.NewSection("Search engines").Schema(
				entries.NewTextEntry(&p.SEOTitle).Label("SEO title").Limit(60).Placeholder("The title").ColumnSpanFull(),
				entries.NewTextEntry(&p.Slug).FontFamily(schema.FontFamilyMono).Copyable().ColumnSpanFull(),
				entries.NewTextEntry(&p.CanonicalURL).
					Label("Canonical URL").
					Placeholder("Written here").
					Copyable().
					SuffixURLAction(openOriginal()).
					ColumnSpanFull(),
			),
		),
	))
}

// The value at every width of its container.
func always(value int) schema.Responsive[int] {
	return schema.Responsive[int]{Default: &value}
}

// The value below size, and the other from it up.
func from(size schema.ContainerSize, below, up int) schema.Responsive[int] {
	return schema.Responsive[int]{Default: &below, At: map[schema.ContainerSize]int{size: up}}
}

func words(_ context.Context, post *models.Post) any {
	return wordCount(post)
}

// In the order the form offers them.
var visibilities = []models.Visibility{models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate}
