package files_test

import (
	"encoding/xml"
	"io"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/files"
)

// bucket is an S3 endpoint that holds keys, written in 2020, and refuses to
// delete the locked one.
type bucket struct {
	keys    []string
	locked  string
	deletes int
}

func (b *bucket) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	switch r.Method {
	case http.MethodHead:
		w.Header().Set("Last-Modified", time.Date(2020, 1, 1, 0, 0, 0, 0, time.UTC).Format(http.TimeFormat))
	case http.MethodGet:
		_, _ = io.WriteString(w, "<ListBucketResult><Contents><Key>"+strings.Join(b.keys, "</Key></Contents><Contents><Key>")+"</Key></Contents></ListBucketResult>")
	case http.MethodPost:
		b.deletes++
		var asked struct {
			Objects []struct{ Key string } `xml:"Object"`
		}
		body, _ := io.ReadAll(r.Body)
		_ = xml.Unmarshal(body, &asked)
		_, _ = io.WriteString(w, "<DeleteResult>")
		for _, object := range asked.Objects {
			if object.Key == b.locked {
				_, _ = io.WriteString(w, "<Error><Key>"+object.Key+"</Key><Code>AccessDenied</Code><Message>Access Denied</Message></Error>")
				continue
			}
			b.keys = slices.DeleteFunc(b.keys, func(key string) bool { return key == object.Key })
		}
		_, _ = io.WriteString(w, "</DeleteResult>")
	default:
		w.WriteHeader(http.StatusMethodNotAllowed)
	}
}

func onS3(t *testing.T, b *bucket) *laraveltest.Client {
	server := httptest.NewServer(b)
	t.Cleanup(server.Close)

	return laraveltest.New(t, laravel.Options{Configure: func(cfg *config.Config, _ *config.Env) {
		cfg.Filesystems.Disks["s3"] = config.S3Disk{
			Bucket: "forge", Region: "auto", Endpoint: server.URL, PathStyle: true,
			Credentials: config.AWSCredentials{AccessKeyID: "key", SecretAccessKey: "secret"},
		}
	}})
}

func TestTheFilesOfADiskGoInOneRequestAndTheOneItKeepsIsNamedAsGiven(t *testing.T) {
	b := &bucket{keys: []string{"covers/a.png", "covers/b.png", "covers/c.png"}, locked: "covers/b.png"}
	client := onS3(t, b)

	left := files.Storage{Disk: "s3"}.Delete(client.Context(), []string{"covers/a.png", "covers//b.png", "covers/c.png"})

	if len(left) != 1 || left[0].Path != "covers//b.png" || !strings.Contains(left[0].Err.Error(), "covers//b.png") {
		t.Errorf("the disk kept %v", left)
	}
	if b.deletes != 1 || !slices.Equal(b.keys, []string{"covers/b.png"}) {
		t.Errorf("%d requests left %v", b.deletes, b.keys)
	}
}

func TestAPruneCountsWhatTheDiskDeletedAndLeavesTheRest(t *testing.T) {
	b := &bucket{keys: []string{"halogen-tmp/1/a.png", "halogen-tmp/1/b.png", "halogen-tmp/2/c.png"}, locked: "halogen-tmp/1/a.png"}
	client := onS3(t, b)

	deleted, err := files.Prune(client.Context(), files.Storage{Disk: "s3"})

	if deleted != 2 || err == nil || !strings.Contains(err.Error(), "halogen-tmp/1/a.png") {
		t.Errorf("deleted %d: %v", deleted, err)
	}
	if !slices.Equal(b.keys, []string{b.locked}) {
		t.Errorf("the prune left %v", b.keys)
	}
}

func TestAnInvalidPathLeavesTheOthersToGo(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx, disk := client.Context(), files.Storage{Disk: "local"}
	if err := disk.Use(ctx).Put(ctx, "covers/a.png", []byte("png")); err != nil {
		t.Fatal(err)
	}

	left := disk.Delete(ctx, []string{"../b.png", "covers/a.png"})

	if len(left) != 1 || left[0].Path != "../b.png" {
		t.Errorf("the disk kept %v", left)
	}
	client.Disk("local").AssertMissing("covers/a.png")
}
