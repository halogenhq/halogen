package oauth

import (
	"encoding/json/v2"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/ai"
)

func members(t *testing.T, document any) map[string]any {
	t.Helper()
	written, err := json.Marshal(document)
	if err != nil {
		t.Fatal(err)
	}
	var members map[string]any
	if err := json.Unmarshal(written, &members); err != nil {
		t.Fatal(err)
	}

	return members
}

func TestAPanelWithoutOAuthListsNoAuthorizationServer(t *testing.T) {
	document := members(t, ProtectedResourceMetadata(mcpURL, "The Forge"))
	want := map[string]any{
		"resource": mcpURL, "authorization_servers": []any{}, "resource_name": "The Forge",
		"scopes_supported": []any{"read", "write", "delete", "actions"}, "bearer_methods_supported": []any{"header"},
	}
	if !reflect.DeepEqual(document, want) {
		t.Errorf("the document is %v, not %v", document, want)
	}
	if document := members(t, ProtectedResourceMetadata(mcpURL, "The Forge", issuer)); !reflect.DeepEqual(document["authorization_servers"], []any{issuer}) {
		t.Errorf("the authorization servers are %v", document["authorization_servers"])
	}
}

func TestTheServersMetadataListsOnlyWhatIsOn(t *testing.T) {
	document := members(t, New(ai.NewOAuthServer("halogen_oauth")).Metadata(issuer, false))
	for name, want := range map[string]any{
		"issuer": issuer, "token_endpoint": issuer + "/oauth/token", "authorization_endpoint": issuer + "/oauth/authorize",
		"revocation_endpoint": issuer + "/oauth/revoke", "code_challenge_methods_supported": []any{"S256"},
		"token_endpoint_auth_methods_supported": []any{"none"}, "client_id_metadata_document_supported": true,
		"authorization_response_iss_parameter_supported": true, "grant_types_supported": []any{"authorization_code", "refresh_token"},
	} {
		if !reflect.DeepEqual(document[name], want) {
			t.Errorf("%s is %v, not %v", name, document[name], want)
		}
	}
	for _, off := range []string{"registration_endpoint", "authorization_grant_profiles_supported"} {
		if _, ok := document[off]; ok {
			t.Errorf("the document lists %s while it is off", off)
		}
	}

	document = members(t, New(ai.NewOAuthServer("halogen_oauth").DynamicClientRegistration()).Metadata(issuer, true))
	for name, want := range map[string]any{
		"registration_endpoint": issuer + "/oauth/register", "authorization_grant_profiles_supported": []any{idJAGProfile},
		"grant_types_supported": []any{"authorization_code", "refresh_token", JWTBearer},
	} {
		if !reflect.DeepEqual(document[name], want) {
			t.Errorf("%s is %v, not %v", name, document[name], want)
		}
	}
}
