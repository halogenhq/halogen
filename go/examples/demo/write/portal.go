package write

import (
	"halogenhq.dev/halogen/i18n"

	"demo/resources"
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
	PortalExcerpt         Portal = "drafts.excerpt"
	PortalUpdated         Portal = "drafts.updated"
	PortalSubmitForReview Portal = "drafts.submit_for_review"
	PortalTooManyDrafts   Portal = "drafts.too_many"
	PortalSlugTaken       Portal = "drafts.slug_taken"
	PortalMeetup          Portal = "meetups.model"
	PortalMeetups         Portal = "meetups.plural"
	PortalMeetupsItem     Portal = "meetups.navigation"
	PortalMeetupsThisWeek Portal = "meetups.this_week"
	PortalVenue           Portal = "meetups.venue"
	PortalOnline          Portal = "meetups.online"
	PortalProfile         Portal = "profile.title"
	PortalProfileSaved    Portal = "profile.saved"
)

// Words is the portal's catalog, which the panel registers, so that it fails
// to boot when one of its locales lacks a key's message.
var Words = i18n.NewCatalog("portal",
	PortalSignUpHeading, PortalSignUpNotice, PortalSignUpByline,
	PortalPost, PortalPosts, PortalMyPosts, PortalExcerpt, PortalUpdated,
	PortalSubmitForReview, PortalTooManyDrafts, PortalSlugTaken,
	PortalMeetup, PortalMeetups, PortalMeetupsItem, PortalMeetupsThisWeek, PortalVenue, PortalOnline,
	PortalProfile, PortalProfileSaved,
).Messages("en", resources.PortalEn).Messages("vi", resources.PortalVi)
