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

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
)

// MeetupCard is a card that invites a post's readers to a meetup to come,
// which the content stores as the meetup's key.
type MeetupCard struct {
	MeetupID int64 `json:"meetup_id"`
}

// meetupCard is the block that a post's content inserts a meetup card with,
// choosing among the meetups to come that aren't called off.
var meetupCard = form.NewCustomBlock("meetup-card", "Meetup card", func(ctx context.Context, c *MeetupCard) ([]form.Component, error) {
	upcoming, err := upcomingMeetups(ctx)
	if err != nil {
		return nil, err
	}
	return []form.Component{form.NewSelect(&c.MeetupID).Label("Meetup").Options(upcoming...).Required()}, nil
}).Icon("calendar-days").RenderFunc(renderMeetupCard)

// renderMeetupCard renders the card of its meetup, in Hanoi's time, and
// nothing once the meetup is deleted.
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

// upcomingMeetups returns the meetups to come that aren't called off, the
// soonest first.
func upcomingMeetups(ctx context.Context) ([]schema.SelectOption, error) {
	meetups, err := model.Query[models.Meetup]().
		WhereGe("starts_at", time.Now()).
		WhereNull("cancelled_at").
		OrderBy("starts_at").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	options := make([]schema.SelectOption, 0, len(meetups))
	for _, meetup := range meetups {
		options = append(options, schema.SelectOption{Value: strconv.FormatInt(meetup.ID, 10), Label: meetup.Title})
	}

	return options, nil
}

// contentEditor is the article: its emphasis, links and headings, a lead
// paragraph, quotes, code, lists, a benchmark's table, pros and cons side by
// side, its FAQ in collapsible sections and a sponsor's disclosure in small
// print. A meetup's write-up invites readers to the next one with its card,
// and a writer asks a colleague to check a passage with an @-mention. Images
// stay on the private disk. During review, the writer and the editor write
// the article together, each seeing the other's caret and the images the
// other attaches, in a draft that reaches the post only when one of them
// saves. Once the editor passes the post as ready, the copy is frozen:
// changing it takes the post back to review.
func contentEditor(p *models.Post) *form.RichEditor {
	return form.NewRichEditor(&p.Content).
		Collaborative().
		DisabledWhen(form.Field(&p.Stage).Eq(models.StageReady)).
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
				form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3, schema.RichEditorToolH4).TextualButtons(),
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
		ColumnSpanFull()
}

// fillReadingTime gives a post without a reading time one from its words,
// which the editor keeps or corrects.
func fillReadingTime(_ context.Context, data *halogen.FormData[models.Post], post *models.Post) error {
	if minutes, ok := data.Get(&data.Record().ReadingTime); ok && minutes == nil {
		data.Set(&data.Record().ReadingTime, new(minutesToRead(post)))
	}

	return nil
}

// minutesToRead is the minutes that a post's words take at 200 a minute, one
// at least.
func minutesToRead(post *models.Post) int32 {
	words := float64(wordCount(post))

	return int32(max(1, math.Ceil(words/200)))
}

// wordCount counts the words of a post's content, without its tags.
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
