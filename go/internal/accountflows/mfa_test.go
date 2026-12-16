package accountflows

import (
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/users"
)

type staffMember struct {
	ID                        int64                    `json:"id"`
	Email                     string                   `json:"email"`
	AppAuthenticationSecret   *crypt.Encrypted[string] `json:"-"`
	AppAuthenticationLastStep *int64                   `json:"-"`
	HasEmailAuthentication    bool                     `json:"has_email_authentication"`

	Passkeys *db.JSON[[]accounts.Passkey] `json:"-"`
}

func (u staffMember) AuthIdentifier() string    { return strconv.FormatInt(u.ID, 10) }
func (staffMember) AuthPassword() string        { return "" }
func (staffMember) AuthRememberToken() string   { return "" }
func (u staffMember) MailAddress() mail.Address { return mail.Address{Email: u.Email} }

func TestTheChallengeOffersTheEnabledProvidersInTheirOrder(t *testing.T) {
	factors := NewMultiFactor(users.Of[staffMember](), accounts.NewMultiFactorAuthentication().Email(accounts.NewEmailAuthentication()).
		Passkeys(accounts.NewPasskeyAuthentication()).App(accounts.NewAppAuthentication()).BindMultiFactorAuthentication())
	if err := factors.Check(); err != nil {
		t.Fatal(err)
	}
	user := &staffMember{HasEmailAuthentication: true, AppAuthenticationSecret: new(crypt.NewEncrypted("enabled"))}
	if got := factors.Enabled(user); !slices.Equal(got, []string{"email", "app"}) {
		t.Fatalf("providers in challenge order: %v", got)
	}
	user.Passkeys = new(db.NewJSON([]accounts.Passkey{{ID: "6c6170746f70"}}))
	if got := factors.Enabled(user); !slices.Equal(got, []string{"email", "passkey", "app"}) {
		t.Fatalf("providers in challenge order with a passkey: %v", got)
	}
}
