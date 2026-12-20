package files_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/files"
)

func TestAPathIsTheFieldsOwnWhenASaveCouldHaveGivenIt(t *testing.T) {
	name := strings.Repeat("a", 40)
	covers := files.Upload{Directory: "covers"}
	named := files.Upload{Directory: "covers", FileName: strings.ToLower}
	for _, path := range []string{
		covers.Destination("Cover.PNG", "halogen-tmp/1/x.png"),
		covers.Destination("cover", "halogen-tmp/1/x"),
		named.Destination("Ảnh bìa.PNG", "halogen-tmp/1/x.png"),
	} {
		if _, ok := covers.StoredName(path); !ok {
			t.Errorf("%s isn't the field's", path)
		}
	}
	for _, path := range []string{
		"covers/default.png",
		name + ".png",
		"avatars/" + name + ".png",
		"covers/2027/" + name + ".png",
		"covers/../covers/" + name + ".png",
		"covers/" + name + "x.png",
		"covers/" + name + "/",
		"covers/" + name + "/..",
		"covers/" + name + "/../../secret.txt",
		"covers/" + name + ".png/../../secret.txt",
	} {
		if _, ok := covers.StoredName(path); ok {
			t.Errorf("%s is the field's", path)
		}
	}
	root := files.Upload{}
	if stored, ok := root.StoredName(name + ".png"); !ok || stored != name {
		t.Errorf("the root's file is named %q, %t", stored, ok)
	}
	if _, ok := root.StoredName("covers/" + name + ".png"); ok {
		t.Error("another directory's file is the root's")
	}
}
