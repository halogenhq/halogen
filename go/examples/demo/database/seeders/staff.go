package seeders

import (
	"context"

	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/feature"
	"go.laravel.com/hash"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/ai"

	"demo/features"
	"demo/models"
)

// All log in with the password "password". The panel requires a second factor of the admin and the editor, and the
// browser suite's login computes their codes from the fixed demo secrets below.
type staffMember struct {
	name   string
	email  string
	role   models.Role
	locale string
	// Set for a member who works away from the Hanoi newsroom.
	timezone string
	bio      string
	// On the public disk.
	avatar   string
	verified bool
	// In base32, when they set an authenticator app up.
	secret   string
	recovery string
}

// The writers have portraits, which the website prints under their
// articles; the rest of the staff show their initials.
var staffMembers = []staffMember{
	{
		name: "Linh Tran", email: "test@example.com", role: models.RoleAdmin, locale: "en",
		bio:      "Editor-in-chief of The Forge, and its first writer.",
		verified: true, secret: "KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO",
		recovery: "forgeadmin-singlecode",
	},
	{
		name: "Minh Nguyen", email: "editor@example.com", role: models.RoleEditor, locale: "vi",
		bio:      "Edits the News and Tutorials sections.",
		verified: true, secret: "KRUGKICGN5ZGOZJ2EBGWS3TIEBHGO6LO",
	},
	{
		name: "An Pham", email: "author@example.com", role: models.RoleAuthor, locale: "en",
		bio:    "Staff writer on databases and the web.",
		avatar: "avatars/an-pham.png", verified: true,
	},
	{
		name: "Bao Le", email: "contributor@example.com", role: models.RoleContributor, locale: "vi",
		bio:    "Freelance writer in Da Nang, on Rust and WebAssembly.",
		avatar: "avatars/bao-le.png", verified: true,
	},
	{
		name: "Chi Vo", email: "moderator@example.com", role: models.RoleModerator, locale: "vi",
		bio:      "Runs the comments, the meetups and the newsletter's audience.",
		verified: true,
	},
	{
		// A board member who reads the panel from Berlin.
		name: "Dung Hoang", email: "viewer@example.com", role: models.RoleViewer, locale: "en",
		timezone: "Europe/Berlin", verified: true,
	},
	{name: "Hai Do", email: "invited@example.com", role: models.RoleAuthor, locale: "en"},
}

func staff(ctx context.Context) error {
	password, err := hash.Make(ctx, "password")
	if err != nil {
		return err
	}
	for index, member := range staffMembers {
		if member.avatar != "" {
			if err := store(ctx, "public", member.avatar); err != nil {
				return err
			}
		}
		joined := at(ctx, -720+index*30, 9, 0)
		user := models.User{
			Name:      member.name,
			Email:     member.email,
			Password:  password,
			Role:      member.role,
			Locale:    member.locale,
			Timezone:  optional(member.timezone),
			Bio:       optional(member.bio),
			Avatar:    optional(member.avatar),
			CreatedAt: joined,
		}
		if member.verified {
			user.EmailVerifiedAt = &joined
		}
		if member.secret != "" {
			user.AppAuthenticationSecret = new(crypt.NewEncrypted(member.secret))
		}
		if member.recovery != "" {
			digest, err := hash.Make(ctx, member.recovery)
			if err != nil {
				return err
			}
			user.AppAuthenticationRecoveryCodes = new(crypt.NewEncrypted([]string{digest}))
		}
		if err := model.Create(ctx, &user); err != nil {
			return err
		}
	}

	if err := forgottenToken(ctx); err != nil {
		return err
	}
	// The editor-in-chief opened the preview links to one writer so far.
	writer, err := member(ctx, "author@example.com")
	if err != nil {
		return err
	}

	return feature.For(&writer).Activate(ctx, features.SharedPreviews)
}

// The SHA-256 of a secret that the seed never knew, so that no request authenticates with the token.
const forgottenTokenHash = "792817c2ec3a4359de8f47ce781aa6d992369476f0cdbc5901ae72380b09d4db"

// The token that Bao Le, a freelance contributor, made in the newsroom for a script on his old laptop and forgot, which
// can still write his posts there for ten more days, and which an admin revokes from his Staff page. It writes the
// table's row itself, with the ULID of the moment it was created, as the Rust Forge does.
func forgottenToken(ctx context.Context) error {
	bao, err := member(ctx, "contributor@example.com")
	if err != nil {
		return err
	}
	createdAt := at(ctx, -80, 8, 0)

	return db.Table("halogen_access_tokens").Insert(ctx, db.Values{
		"id":           ulidAt(createdAt),
		"user_id":      bao.ID,
		"panel":        "/admin",
		"name":         "Old laptop script",
		"token_hash":   forgottenTokenHash,
		"scopes":       db.NewJSON(ai.NewGrant(ai.ScopeRead, ai.ScopeWrite).Only("posts")),
		"expires_at":   at(ctx, 10, 8, 0),
		"last_used_at": at(ctx, -61, 23, 40),
		"revoked_at":   nil,
		"created_at":   createdAt,
	})
}

func optional(value string) *string {
	if value == "" {
		return nil
	}

	return &value
}
