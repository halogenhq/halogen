package admin

import (
	"context"
	"math"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/view"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
)

// MeetupCard is a card that invites a post's readers to a meetup to come,
// which the content stores as the meetup's key.
type MeetupCard struct {
	MeetupID int64 `json:"meetup_id"`
}

var meetupCard = form.NewCustomBlock("meetup-card", newsroom.Words.Label("posts.meetup_card"), func(ctx context.Context, c *MeetupCard) ([]form.Component, error) {
	upcoming, err := upcomingMeetups(ctx)
	if err != nil {
		return nil, err
	}
	return []form.Component{form.NewSelect(&c.MeetupID).Label(newsroom.Words.Label("posts.meetup")).Options(upcoming...).Required()}, nil
}).Icon(schema.IconCalendarDays).RenderFunc(renderMeetupCard)

// A deleted meetup leaves nothing in the article.
func renderMeetupCard(ctx context.Context, card *MeetupCard) (string, error) {
	meetup, err := model.Find[models.Meetup](ctx, card.MeetupID)
	if db.IsNotFound(err) {
		return "", nil
	}
	if err != nil {
		return "", err
	}
	place := "Online"
	if meetup.VenueID != nil {
		venue, err := model.Find[models.Venue](ctx, *meetup.VenueID)
		if err != nil && !db.IsNotFound(err) {
			return "", err
		}
		place = venue.Name
	}
	zone, err := time.LoadLocation(meetupZone)
	if err != nil {
		return "", err
	}
	html, err := view.Render(ctx, "blocks.meetup-card", map[string]any{
		"Title":     meetup.Title,
		"StartsAt":  meetup.StartsAt.UTC().Format(time.RFC3339),
		"When":      meetup.StartsAt.In(zone).Format("Monday 2 January 2006, 15:04"),
		"Place":     place,
		"Cancelled": meetup.CancelledAt != nil,
	})

	return string(html), err
}

func upcomingMeetups(ctx context.Context) ([]form.SelectOption, error) {
	meetups, err := model.Query[models.Meetup]().
		WhereGe("starts_at", time.Now()).
		WhereNull("cancelled_at").
		OrderBy("starts_at").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]form.SelectOption, 0, len(meetups))
	for _, meetup := range meetups {
		options = append(options, form.Option(strconv.FormatInt(meetup.ID, 10), meetup.Title))
	}

	return options, nil
}

// Images stay on the private disk. During review, the writer and the editor write the article together, in a draft that
// reaches the post only when one of them saves. Once the editor passes the post as ready, the copy is frozen.
func contentEditor(p *models.Post) *form.RichEditor {
	return form.NewRichEditor(&p.Content).
		Collaborative().
		DisabledWhen(form.Field(&p.Stage).Eq(models.StageReady)).
		Hint(newsroom.Words.Label("posts.content_locked")).
		ToolbarItems(
			[]form.ToolbarItem{
				form.Tool(schema.RichEditorToolBold),
				form.Tool(schema.RichEditorToolItalic),
				form.Tool(schema.RichEditorToolStrike),
				form.Tool(schema.RichEditorToolCode),
				form.Tool(schema.RichEditorToolHighlight),
				form.Tool(schema.RichEditorToolSmall),
				form.Tool(schema.RichEditorToolLink),
			},
			[]form.ToolbarItem{
				form.NewToolbarButtonGroup(newsroom.Words.Label("posts.heading_tools"), schema.RichEditorToolH2, schema.RichEditorToolH3, schema.RichEditorToolH4).TextualButtons(),
				form.Tool(schema.RichEditorToolLead),
			},
			[]form.ToolbarItem{
				form.Tool(schema.RichEditorToolBlockquote),
				form.Tool(schema.RichEditorToolCodeBlock),
				form.Tool(schema.RichEditorToolBulletList),
				form.Tool(schema.RichEditorToolOrderedList),
			},
			[]form.ToolbarItem{
				form.Tool(schema.RichEditorToolTable),
				form.Tool(schema.RichEditorToolGrid),
				form.Tool(schema.RichEditorToolDetails),
				form.Tool(schema.RichEditorToolAttachFiles),
				form.Tool(schema.RichEditorToolCustomBlocks),
			},
			[]form.ToolbarItem{form.Tool(schema.RichEditorToolUndo), form.Tool(schema.RichEditorToolRedo)},
		).
		FloatingToolbar(form.RichEditorNodeTable,
			schema.RichEditorToolTableAddColumnAfter,
			schema.RichEditorToolTableDeleteColumn,
			schema.RichEditorToolTableAddRowAfter,
			schema.RichEditorToolTableDeleteRow,
			schema.RichEditorToolTableToggleHeaderRow,
			schema.RichEditorToolTableDelete,
		).
		FloatingToolbar(form.RichEditorNodeGrid,
			schema.RichEditorToolGridAddColumnAfter,
			schema.RichEditorToolGridDeleteColumn,
			schema.RichEditorToolGridDelete,
		).
		CustomBlock(meetupCard).
		Mentions[models.User]("name", "name", "email").
		MinHeight("20rem").
		ResizableImages().
		FileAttachmentsDisk("local").
		FileAttachmentsDirectory("posts").
		FileAttachmentsAcceptedFileTypes("image/jpeg", "image/png", "image/webp").
		FileAttachmentsMaxSize(4096).
		// The Media library keeps an article's images for another one.
		WithoutDeletingFilesWithRecord().
		ColumnSpanFull()
}

// PostHTML renders post's content as its editor shows it, for the website:
// its meetup cards, and its private images behind signed URLs.
func PostHTML(ctx context.Context, post *models.Post) (string, error) {
	if post.Content == nil {
		return "", nil
	}

	return richcontent.NewRenderer().CustomBlock(meetupCard).FileAttachmentsDisk("local").HTML(ctx, *post.Content)
}

// The editor keeps or corrects it.
func fillReadingTime(_ context.Context, data *form.FormData[models.Post], post *models.Post) error {
	if minutes, ok := data.Get(&data.Record().ReadingTime); ok && minutes == nil {
		data.Set(&data.Record().ReadingTime, new(minutesToRead(post)))
	}

	return nil
}

// 200 words a minute, and one minute at least.
func minutesToRead(post *models.Post) int32 {
	words := float64(wordCount(post))

	return int32(max(1, math.Ceil(words/200)))
}

func wordCount(post *models.Post) int {
	if post.Content == nil {
		return 0
	}
	var text strings.Builder
	inTag := false
	for _, char := range *post.Content {
		switch {
		case char == '<':
			inTag = true
		case char == '>':
			inTag = false
			text.WriteRune(' ')
		case !inTag:
			text.WriteRune(char)
		}
	}

	return len(strings.Fields(text.String()))
}
