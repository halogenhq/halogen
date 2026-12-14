package halogentest

import (
	"encoding/json/v2"
	"net/http"
	"os"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// postsList returns an Inertia response with the contract's list page of the posts, which the user
// may create in, with the errors and the head that the framework adds to every page, which the
// props' type leaves out.
func postsList(t *testing.T) *webtest.Response {
	t.Helper()
	data, err := os.ReadFile("../../conformance/contract/v1/resources-index-props.json")
	if err != nil {
		t.Fatal(err)
	}
	var presence struct {
		Document map[string]any `json:"document"`
	}
	if err := json.Unmarshal(data, &presence); err != nil {
		t.Fatal(err)
	}
	props := presence.Document
	props["resource"].(map[string]any)["slug"] = "posts"
	props["canCreate"] = true
	props["errors"] = map[string]any{}
	props["head"] = map[string]any{"title": "Posts"}
	body, err := json.Marshal(map[string]any{"component": "Halogen/Resources/Index", "props": props, "url": "/admin/posts", "version": "1"})
	if err != nil {
		t.Fatal(err)
	}

	return &webtest.Response{Status: http.StatusOK, Header: http.Header{"X-Inertia": {"true"}}, Body: string(body)}
}

func TestAPageReadsIntoItsPropsTypeWithTheSharedProps(t *testing.T) {
	list := ReadPage[schema.ResourcesIndexProps](t, postsList(t))
	if !list.CanCreate {
		t.Error("the list reads as one that the user may not create in")
	}
	if list.Resource == nil || list.Resource.Slug != "posts" {
		t.Errorf("the list's resource reads as %+v", list.Resource)
	}
	if list.Records.Paginator == nil {
		t.Errorf("the list's records read as %+v, not a paginator with its total", list.Records)
	}
	if list.Auth.User == nil {
		t.Error("the list's shared props read without the user")
	}
}
