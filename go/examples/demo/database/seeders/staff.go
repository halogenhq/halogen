package seeders

import (
	"context"

	"go.laravel.com/crypt"
	"go.laravel.com/hash"
	"go.laravel.com/model"

	"demo/models"
)

// staffMember is a staff member of the seed: one per role, who all log in
// with the password "password", and an invitee who hasn't verified their
// email yet. The admin and the editor, of whom the panel requires a second
// factor, set their authenticator apps up with the fixed demo secrets below,
// from which the browser suite's login computes their codes, and the admin
// kept one recovery code.
type staffMember struct {
	name   string
	email  string
	role   models.Role
	locale string
	// timezone is the zone of a member who works away from the Hanoi
	// newsroom.
	timezone string
	bio      string
	// avatar is the path of their portrait on the public disk.
	avatar   string
	verified bool
	// secret is the base32 secret of their authenticator app, when they set
	// one up.
	secret string
	// recovery is the recovery code that they kept when they set their
	// authenticator app up.
	recovery string
}

var staffMembers = []staffMember{
	{
		name: "Linh Tran", email: "test@example.com", role: models.RoleAdmin, locale: "en",
		bio:    "Editor-in-chief of The Forge, and its first writer.",
		avatar: "avatars/linh-tran.png", verified: true, secret: "KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO",
		recovery: "forgeadmin-singlecode",
	},
	{
		name: "Minh Nguyen", email: "editor@example.com", role: models.RoleEditor, locale: "vi",
		bio:    "Edits the News and Tutorials sections.",
		avatar: "avatars/minh-nguyen.png", verified: true, secret: "KRUGKICGN5ZGOZJ2EBGWS3TIEBHGO6LO",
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
		bio:    "Runs the comments, the meetups and the newsletter's audience.",
		avatar: "avatars/chi-vo.png", verified: true,
	},
	{
		// A board member who reads the panel from Berlin.
		name: "Dung Hoang", email: "viewer@example.com", role: models.RoleViewer, locale: "en",
		timezone: "Europe/Berlin", avatar: "avatars/dung-hoang.png", verified: true,
	},
	{name: "Hai Do", email: "invited@example.com", role: models.RoleAuthor, locale: "en"},
}

// staff seeds the magazine's staff, who joined a month apart from two years
// ago.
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

	return nil
}

// optional returns a pointer to value, or nil for "".
func optional(value string) *string {
	if value == "" {
		return nil
	}

	return &value
}
