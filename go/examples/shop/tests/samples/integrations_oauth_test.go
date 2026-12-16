package samples

import (
	"testing"

	oauth "shop/docs/integrations/oauth/admin"
)

func TestThePanelPublishesItsAuthorizationServerWithoutRegistration(t *testing.T) {
	client := client(t, oauth.Panel())

	client.GetJSON("/.well-known/oauth-authorization-server/admin").AssertOK().
		AssertJSONPath("issuer", "http://example.com/admin").
		AssertJSONPath("client_id_metadata_document_supported", true)
	client.PostJSON("/admin/oauth/register", map[string]any{"redirect_uris": []string{"http://127.0.0.1:3000/callback"}}).AssertNotFound()
}
