package halogen

import "testing"

func TestADocumentsChannelNamesThePanelTheResourceTheRecordAndTheField(t *testing.T) {
	for _, c := range []struct{ path, tenant, slug, key, field, want string }{
		{"/admin", "", "posts", "42", "content", "halogen-collaboration.admin.posts.42.content"},
		{"/", "", "website/pages", "7", "body", "halogen-collaboration.root.website;pages.7.body"},
		{"/admin", "forge", "posts", "42", "content", "halogen-collaboration.admin.forge.posts.42.content"},
	} {
		if got := collaborationChannel(c.path, c.tenant, c.slug, c.key, c.field); got != c.want {
			t.Errorf("the channel is %s, not %s", got, c.want)
		}
	}
}
