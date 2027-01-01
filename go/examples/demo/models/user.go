// Package models holds The Forge's models: the publisher's titles and their
// staff, the newsroom's sections, tags, posts and comments, the events desk's
// venues, meetups and their agendas, the audience desk's subscribers and
// newsletter issues, the publication's settings, the website's redirects and
// the lists' saved views, as the Rust Forge declares them.
package models

import (
	"context"
	"errors"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/feature"
	"go.laravel.com/mail"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
)

// Role is what a staff member does at the magazine, which decides what the
// panel lets them do.
type Role string

// The magazine's roles.
const (
	// RoleAdmin is the editor-in-chief and the publisher: everything, and
	// the only ones who see writers' fees and manage other staff.
	RoleAdmin Role = "admin"
	// RoleEditor is a section editor: every post, the taxonomy, issues and
	// settings.
	RoleEditor Role = "editor"
	// RoleAuthor is a staff writer, who reaches only their own posts.
	RoleAuthor Role = "author"
	// RoleContributor is a freelance writer: as an author, but an editor
	// publishes their posts and their licensed covers stay private.
	RoleContributor Role = "contributor"
	// RoleModerator is a community manager: comments, meetups, venues and
	// subscribers.
	RoleModerator Role = "moderator"
	// RoleViewer is a board member or an analyst, who reads everything but
	// subscribers and writes nothing.
	RoleViewer Role = "viewer"
)

// Label returns the role's name, as the panel shows it beside the staff member's, in the reader's language.
func (r Role) Label() string {
	switch r {
	case RoleAdmin:
		return "Admin"
	case RoleEditor:
		return "Editor"
	case RoleAuthor:
		return "Author"
	case RoleContributor:
		return "Contributor"
	case RoleModerator:
		return "Moderator"
	case RoleViewer:
		return "Viewer"
	}

	return string(r)
}

// CanEdit reports whether the role runs the magazine's content: posts, the
// taxonomy, issues, settings and the events' programme.
func (r Role) CanEdit() bool {
	return r == RoleAdmin || r == RoleEditor
}

// CanModerate reports whether the role runs the community: comments,
// meetups, venues and subscribers.
func (r Role) CanModerate() bool {
	return r.CanEdit() || r == RoleModerator
}

// IsWriter reports whether the role writes posts of its own and reaches no
// one else's.
func (r Role) IsWriter() bool {
	return r == RoleAuthor || r == RoleContributor
}

// User is a member of the magazine's staff, who logs in to the panel with
// their password and a second factor: a code from their authenticator app,
// with recovery codes for a lost phone, a code by email, or a passkey.
type User struct {
	model.Model

	ID              int64      `json:"id"`
	Name            string     `json:"name"`
	Email           string     `json:"email"`
	EmailVerifiedAt *time.Time `json:"email_verified_at"`
	Password        string     `json:"-"`
	RememberToken   *string    `json:"-"`
	Role            Role       `json:"role"`
	// Bio is the few lines the website prints under the staff member's
	// articles.
	Bio *string `json:"bio"`
	// Avatar is the path of the staff member's portrait on the public disk,
	// which the website shows too.
	Avatar *string `json:"avatar"`
	// Locale is the language the panel speaks to them, en or vi.
	Locale string `json:"locale" db:",default"`
	// PortalLocale is the language that a writer chose in the contributors'
	// portal's user menu, which follows them to another browser, or none
	// for the portal's Vietnamese.
	PortalLocale *string `json:"portal_locale"`
	// Timezone is the IANA time zone that the panel shows them times in, for
	// staff who work away from the newsroom, or none for the newsroom's own,
	// Hanoi's.
	Timezone *string `json:"timezone"`
	// APIToken is the token of the magazine's own API, which only admins see
	// and rotate in the panel.
	APIToken *string `json:"api_token" db:"api_token"`
	// AppAuthenticationSecret is the secret of the staff member's
	// authenticator app, encrypted, while app authentication is on.
	AppAuthenticationSecret *crypt.Encrypted[string] `json:"-"`
	// AppAuthenticationLastStep is the last time step whose code passed, so
	// that a code passes once.
	AppAuthenticationLastStep *int64 `json:"-"`
	// AppAuthenticationRecoveryCodes are the hashes of the unused recovery
	// codes, encrypted.
	AppAuthenticationRecoveryCodes *crypt.Encrypted[[]string] `json:"-"`
	// HasEmailAuthentication is whether the panel mails the staff member a
	// code as they log in.
	HasEmailAuthentication bool `json:"has_email_authentication" db:",default"`
	// Passkeys are the passkeys that the staff member registered on their
	// profile.
	Passkeys  *db.JSON[[]accounts.Passkey] `json:"-"`
	CreatedAt time.Time                    `json:"created_at"`
	UpdatedAt time.Time                    `json:"updated_at"`

	Posts []Post `json:"posts,omitzero" model:"has_many"`
	// PostsCount is how many posts the staff member writes, where the staff
	// list loads it.
	PostsCount *int64 `json:"posts_count,omitzero" model:"count"`
	// PostsSumFee is what the magazine paid for the staff member's posts,
	// where the staff list loads it.
	PostsSumFee *float64 `json:"posts_sum_fee,omitzero" model:"sum=posts.fee"`
	// PostsAvgReadingTime is the average reading time of their posts, where
	// the staff list loads it.
	PostsAvgReadingTime *float64 `json:"posts_avg_reading_time,omitzero" model:"avg=posts.reading_time"`
	// RecentPosts are those of their posts that readers got in the last 90
	// days.
	RecentPosts []Post `json:"recent_posts,omitzero" model:"has_many,scope=PublishedRecently"`
	// RecentPostsCount is how many those are, where the Top writers
	// lens loads it.
	RecentPostsCount *int64 `json:"recent_posts_count,omitzero" model:"count"`
	// RecentPostsSumFee is what the magazine paid for them, where the
	// Top writers lens loads it.
	RecentPostsSumFee *float64 `json:"recent_posts_sum_fee,omitzero" model:"sum=recent_posts.fee"`
	// ReviewedPosts are the posts the staff member reviews.
	ReviewedPosts []Post `json:"reviewed_posts,omitzero" model:"has_many,foreign_key=reviewer_id"`
	// Categories are the sections the staff member covers, their beats.
	Categories []Category `json:"categories,omitzero" model:"belongs_to_many"`
	// Publications are the titles the staff member works for. Admins run
	// every title, whether or not it lists them.
	Publications []Publication `json:"publications,omitzero" model:"belongs_to_many"`
}

// Beat is a staff member's beat, the row of category_user that links them to
// a section they cover.
type Beat struct {
	// LeadEditor is whether they lead the section's editors.
	LeadEditor bool `json:"lead_editor"`
	// Since is when they started covering it.
	Since *date.Date `json:"since"`
}

var _ auth.MustVerifyEmail = User{}

// AuthIdentifier returns the staff member's ID, which the session keeps.
func (u User) AuthIdentifier() string {
	return strconv.FormatInt(u.ID, 10)
}

// AuthPassword returns the hash of the staff member's password.
func (u User) AuthPassword() string {
	return u.Password
}

// AuthRememberToken returns the token of the staff member's remembered
// login, or "" for none.
func (u User) AuthRememberToken() string {
	if u.RememberToken == nil {
		return ""
	}

	return *u.RememberToken
}

// CanManageRedirects reports whether the staff member manages the website's
// redirects on the Redirects plugin's pages: the editors and admins.
func (u User) CanManageRedirects() bool {
	return u.Role.CanEdit()
}

// CanViewRedirects reports whether the staff member sees the redirects: those
// who manage them, and the board's viewers.
func (u User) CanViewRedirects() bool {
	return u.Role.CanEdit() || u.Role == RoleViewer
}

// CanManageTags reports whether the staff member keeps the meetups' topics on
// the Tags plugin's page: the editors, as they keep the posts' taxonomy.
func (u User) CanManageTags() bool {
	return u.Role.CanEdit()
}

// CanViewMedia reports whether the staff member sees the meetups' photos on
// the Media library plugin's page: the community team, who adds them, and the
// editors.
func (u User) CanViewMedia() bool {
	return u.Role.CanModerate()
}

// CanManageMedia reports whether the staff member renames and deletes the
// photos there: the editors.
func (u User) CanManageMedia() bool {
	return u.Role.CanEdit()
}

// CanViewEmailTexts reports whether the staff member reads the words of the
// readers' emails on the Email texts plugin's page: the community team, who
// keep the subscribers.
func (u User) CanViewEmailTexts() bool {
	return u.Role.CanModerate()
}

// CanManageEmailTexts reports whether the staff member changes those words:
// the community team.
func (u User) CanManageEmailTexts() bool {
	return u.Role.CanModerate()
}

// TestEmailAddress is where the plugin offers to send a test: the staff
// member's own address.
func (u User) TestEmailAddress() string {
	return u.Email
}

// CanViewHealth reports whether the staff member sees the Health plugin's
// checks: the admins, who call the host when one fails.
func (u User) CanViewHealth() bool {
	return u.IsAdmin()
}

// CanRunHealthChecks reports whether the staff member runs the checks.
func (u User) CanRunHealthChecks() bool {
	return u.IsAdmin()
}

// CanViewBackups reports whether the staff member sees the Backup plugin's
// archives: the admins, who answer for the magazine's data.
func (u User) CanViewBackups() bool {
	return u.IsAdmin()
}

// CanManageBackups reports whether the staff member backs the magazine up
// and deletes an archive.
func (u User) CanManageBackups() bool {
	return u.IsAdmin()
}

// CanDownloadBackups reports whether the staff member downloads an archive.
func (u User) CanDownloadBackups() bool {
	return u.IsAdmin()
}

// CanViewDocuments reports whether the staff member sees the Documents plugin's
// page, which lists the writers' fee statements: the admins, who see what the
// magazine pays.
func (u User) CanViewDocuments() bool {
	return u.IsAdmin()
}

// CanManageDocuments reports whether the staff member emails a kept statement
// again and deletes one.
func (u User) CanManageDocuments() bool {
	return u.IsAdmin()
}

// CanViewOperations reports whether the staff member sees the Operations
// plugin's queued work: the editors, who send the issues, and the admins.
func (u User) CanViewOperations() bool {
	return u.Role.CanEdit()
}

// CanViewWebhooks reports whether the staff member sees the Webhooks plugin's
// partners and deliveries, and the newsletter provider's calls: the editors,
// who deal with the partners, and the admins.
func (u User) CanViewWebhooks() bool {
	return u.Role.CanEdit()
}

// CanManageWebhooks reports whether the staff member adds a partner, sends to
// it again and processes a call again.
func (u User) CanManageWebhooks() bool {
	return u.Role.CanEdit()
}

// FeatureScope returns the key that Laravel stores the staff member's feature
// flags under.
func (u *User) FeatureScope() string {
	return feature.KeyOf("User", u.ID)
}

// CanViewFeatureFlags reports whether the staff member sees the Feature flags
// plugin's page, which says who has what: the editors and the admins.
func (u User) CanViewFeatureFlags() bool {
	return u.Role.CanEdit()
}

// CanManageFeatureFlags reports whether the staff member opens a feature to a
// colleague: the admins.
func (u User) CanManageFeatureFlags() bool {
	return u.IsAdmin()
}

// CanManageOperations reports whether the staff member retries or forgets
// what failed: the admins.
func (u User) CanManageOperations() bool {
	return u.IsAdmin()
}

// HasVerifiedEmail reports whether the staff member opened the link that
// verifies their email address, which the panel asks of them before it
// lets them in.
func (u User) HasVerifiedEmail() bool {
	return u.EmailVerifiedAt != nil
}

// EmailForVerification returns the address that the verification link
// goes to.
func (u User) EmailForVerification() string {
	return u.Email
}

// MailAddress is where the panel mails the staff member, such as their
// password reset and verification links.
func (u *User) MailAddress() mail.Address {
	return mail.Address{Name: u.Name, Email: u.Email}
}

// FindForSocialLogin finds the staff member whose address is their GitHub
// account's verified address: the panel never creates an account, which
// only admins do by inviting staff.
func (User) FindForSocialLogin(ctx context.Context, profile *social.Profile) (*User, error) {
	email := profile.VerifiedEmail()
	if email == "" {
		return nil, nil
	}

	return auth.ModelUsers[User]{}.FindByEmail(ctx, email)
}

// CanImpersonate lets only admins see a colleague's panel.
func (u *User) CanImpersonate() bool { return u.IsAdmin() }

// ChangeEmail marks the address verified when its signed link is accepted.
func (u *User) ChangeEmail(ctx context.Context, email string) error {
	return model.Update(ctx, u, db.Values{"email": email, "email_verified_at": date.Now(ctx)})
}

// IsAdmin reports whether the staff member is an admin.
func (u *User) IsAdmin() bool {
	return u.Role == RoleAdmin
}

// Tenants returns the titles that the staff member works for, by name,
// which the panel lets them open.
func (u *User) Tenants(ctx context.Context) ([]Publication, error) {
	return u.publications().OrderBy("name").Get(ctx)
}

// DefaultTenant returns the title that the staff member joined first, which
// the panel opens on, or nil for none.
func (u *User) DefaultTenant(ctx context.Context) (*Publication, error) {
	first, err := u.publications().OrderBy("created_at").OrderBy("id").Limit(1).Get(ctx)
	if err != nil || len(first) == 0 {
		return nil, err
	}

	return &first[0], nil
}

// CanAccessTenant reports whether the staff member works for publication:
// any other title's pages are a 404 to them.
func (u *User) CanAccessTenant(ctx context.Context, publication *Publication) (bool, error) {
	return u.publications().Where("id", "=", publication.ID).Exists(ctx)
}

// HandOverPosts gives a freelance writer's posts, drafts and published
// alike, to an editor of the title each was written for, or to the first
// admin where the title has no editor, before their account goes, so that
// nothing the magazine commissioned goes with them.
func (u *User) HandOverPosts(ctx context.Context) error {
	publications, err := model.Query[Post]().WhereEq("user_id", u.ID).Distinct().Pluck[int64](ctx, "publication_id")
	if err != nil {
		return err
	}
	for _, publication := range publications {
		heir, err := heirOf(ctx, publication)
		if err != nil {
			return err
		}
		posts := model.Query[Post]().WhereEq("user_id", u.ID).WhereEq("publication_id", publication)
		if _, err := posts.Update(ctx, db.Values{"user_id": heir}); err != nil {
			return err
		}
	}

	return nil
}

func heirOf(ctx context.Context, publication int64) (int64, error) {
	editors, err := model.Query[User]().WhereEq("role", RoleEditor).WhereRelationEq("publications", "id", publication).
		OrderBy("id").Limit(1).Pluck[int64](ctx, "id")
	if err != nil || len(editors) > 0 {
		return first(editors), err
	}
	admins, err := model.Query[User]().WhereEq("role", RoleAdmin).OrderBy("id").Limit(1).Pluck[int64](ctx, "id")
	if err == nil && len(admins) == 0 {
		err = errors.New("models: the magazine has no admin to hand the posts to")
	}

	return first(admins), err
}

func first(keys []int64) int64 {
	if len(keys) == 0 {
		return 0
	}

	return keys[0]
}

// An admin works for every title, whether or not it lists them.
func (u *User) publications() *model.Builder[Publication] {
	if u.IsAdmin() {
		return model.Query[Publication]()
	}

	return model.Related[Publication](u)
}
