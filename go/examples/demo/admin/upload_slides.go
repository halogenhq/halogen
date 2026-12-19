package admin

import (
	"context"
	"maps"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// UploadSlidesInput is the decks that the speakers send after the meetup,
// with the names they had on their computers.
type UploadSlidesInput struct {
	Slides     []string          `json:"slides"`
	SlideNames map[string]string `json:"slide_names"`
}

// UploadSlides adds the speakers' decks to a meetup once it's over, beside
// those it holds, without opening its whole form: the decks keep their
// names, which the event page downloads them under.
type UploadSlides struct{}

// Definition is the modal's decks.
func (UploadSlides) Definition(d *action.Definition[models.Meetup, UploadSlidesInput]) *action.Definition[models.Meetup, UploadSlidesInput] {
	return d.Label(newsroom.Words.Label("meetups.upload_slides")).Schema(func(in *UploadSlidesInput) []form.Component {
		return []form.Component{
			form.NewFileUpload(&in.Slides).
				Disk("public").
				Directory("slides").
				AcceptedFileTypes("application/pdf").
				MaxSize(20_480).
				Required().
				MaxFiles(8).
				StoreFileNamesIn(&in.SlideNames),
			form.NewHidden(&in.SlideNames),
		}
	})
}

// Authorize lets whoever runs the meetup's logistics upload its decks.
func (UploadSlides) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	return policies.UpdateMeetup(meetup)(ctx, user)
}

// Handle adds the decks and their names to the meetup's.
func (UploadSlides) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, input UploadSlidesInput) (*action.Result, error) {
	slides := append(meetup.Slides.V, input.Slides...)
	names := maps.Clone(meetup.SlideNames.V)
	if names == nil {
		names = map[string]string{}
	}
	maps.Copy(names, input.SlideNames)
	if err := model.Update(ctx, meetup, db.Values{"slides": db.NewJSON(slides), "slide_names": db.NewJSON(names)}); err != nil {
		return nil, err
	}

	return action.Success(newsroom.Words.Message(ctx, "meetups.slides_uploaded")), nil
}
