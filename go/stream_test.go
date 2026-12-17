package backup

import (
	"errors"
	"os"
	"path/filepath"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/storage"
)

var errEnough = errors.New("enough")

// first takes the first bytes and refuses the rest.
type first struct{ size int }

func (f *first) Write(p []byte) (int, error) {
	f.size = len(p)

	return 0, errEnough
}

// A sparse file takes no room, and nothing that buffers a tebibyte answers in
// time.
func TestADownloadSendsItsFirstBytesWithoutReadingTheArchive(t *testing.T) {
	root := t.TempDir()
	archive := filepath.Join(root, "huge.zip")
	if err := os.WriteFile(archive, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.Truncate(archive, 1<<40); err != nil {
		t.Fatal(err)
	}
	ctx := laraveltest.New(t, laravel.Options{Drivers: []db.Driver{sqlite.Driver}}, laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"})).Context()
	disk, err := storage.Build(ctx, config.LocalDisk{Root: root})
	if err != nil {
		t.Fatal(err)
	}
	write, err := stream(ctx, disk, "huge.zip")
	if err != nil {
		t.Fatal(err)
	}
	var sent first
	done := make(chan error, 1)
	go func() { done <- write(&sent) }()
	select {
	case err := <-done:
		if !errors.Is(err, errEnough) || sent.size == 0 || sent.size > 1<<24 {
			t.Errorf("sent %d bytes first: %v", sent.size, err)
		}
	case <-time.After(5 * time.Second):
		t.Fatal("the download reads the archive before it sends any of it")
	}
}
