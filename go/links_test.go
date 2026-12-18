package medialibrary

import (
	"context"
	"errors"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
)

func TestAPrivateFileIsSignedWhereItsDiskSignsAndRoutedWhereItDoesnt(t *testing.T) {
	everybody := func() auth.Ability[CheckUser] { return func(context.Context, *CheckUser) error { return nil } }
	panel := halogen.NewPanel("admin", everybody).Renderer(react.New()).Plugins(New[CheckUser]())
	private := t.TempDir()
	ctx := laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver},
		Packages: []laravel.Package{panel},
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.Filesystems.Disks["private"] = config.LocalDisk{Root: private}
		},
	}, laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"}), laraveltest.FakeDisk("local", "public")).Context()
	link := func(disk string, visibility schema.FileVisibility) (string, error) {
		l := newLinks(ctx, visibility)
		return l.url(ctx, spatie.Media{ID: 7, Disk: disk, OriginalPath: "7/stage.png", MIMEType: "image/png"}, "")
	}

	for _, want := range []struct {
		disk       string
		visibility schema.FileVisibility
		at         string
		signed     bool
	}{
		{"public", "", "/storage/7/stage.png", false},
		{"local", "", "/storage/private/local/7/stage.png", true},
		{"private", "", "/media-library/files/7", true},
		{"public", schema.FileVisibilityPrivate, "/storage/7/stage.png", true},
	} {
		got, err := link(want.disk, want.visibility)
		if err != nil || !strings.Contains(got, want.at) || strings.Contains(got, "signature=") != want.signed {
			t.Errorf("a file of the %s disk, %q, is at %s: %v", want.disk, want.visibility, got, err)
		}
	}
	if _, err := link("private", schema.FileVisibilityPublic); !errors.Is(err, errors.ErrUnsupported) {
		t.Errorf("a public file of a disk without public URLs has one: %v", err)
	}
}

func TestAMIMETypeTellsTheKind(t *testing.T) {
	for mimeType, want := range map[string]MediaKind{
		"image/webp":      MediaKindImage,
		"video/mp4":       MediaKindVideo,
		"audio/mpeg":      MediaKindAudio,
		"application/pdf": MediaKindDocument,
		"application/vnd.openxmlformats-officedocument.wordprocessingml.document": MediaKindDocument,
		"application/zip": MediaKindOther,
	} {
		if got := kindOf(mimeType); got != want {
			t.Errorf("%s is a %s, not a %s", mimeType, got, want)
		}
	}
}
