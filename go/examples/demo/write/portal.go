package write

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// Portal is a key of the portal's own words, beside Halogen's messages: the
// portal speaks Vietnamese, and its English messages are the catalog's
// fallback.
type Portal string

// The portal's words.
const (
	PortalSignUpHeading   Portal = "sign_up.heading"
	PortalSignUpNotice    Portal = "sign_up.notice"
	PortalSignUpByline    Portal = "sign_up.byline"
	PortalPost            Portal = "drafts.post"
	PortalPosts           Portal = "drafts.posts"
	PortalMyPosts         Portal = "drafts.my_posts"
	PortalTitle           Portal = "drafts.title"
	PortalStage           Portal = "drafts.stage"
	PortalExcerpt         Portal = "drafts.excerpt"
	PortalContent         Portal = "drafts.content"
	PortalUpdated         Portal = "drafts.updated"
	PortalSubmitForReview Portal = "drafts.submit_for_review"
	PortalTooManyDrafts   Portal = "drafts.too_many"
	PortalSlugTaken       Portal = "drafts.slug_taken"
	PortalMeetupCalendar  Portal = "calendar.title"
	PortalMeetups         Portal = "calendar.meetups"
	PortalMeetupsThisWeek Portal = "calendar.this_week"
)

// The portal's messages, the same files as the Rust edition's
// resources/lang/portal.
var (
	//go:embed lang/portal/en.json
	portalEn []byte
	//go:embed lang/portal/vi.json
	portalVi []byte
)

// Words is the portal's catalog, which the panel registers, so that it fails
// to boot when one of its locales lacks a key's message.
var Words = i18n.NewCatalog("portal",
	PortalSignUpHeading, PortalSignUpNotice, PortalSignUpByline,
	PortalPost, PortalPosts, PortalMyPosts, PortalTitle, PortalStage, PortalExcerpt, PortalContent, PortalUpdated,
	PortalSubmitForReview, PortalTooManyDrafts, PortalSlugTaken,
	PortalMeetupCalendar, PortalMeetups, PortalMeetupsThisWeek,
).Messages("en", portalEn).Messages("vi", portalVi)
