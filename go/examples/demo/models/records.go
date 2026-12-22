package models

import (
	"halogenhq.dev/halogen/i18n"

	"demo/resources"
)

// Records are the words of the magazine's records that the staff read in
// their language: the kinds, levels, languages and audiences of meetups, the
// headings that group the levels, the amenities of venues, where readers
// subscribed, the line above the current publication, the staff's roles, the
// comments' statuses, the posts' stages and visibilities and the policies'
// refusals. Its English messages are the catalog's fallback.
var Records = i18n.NewCatalog("records",
	"meetups.kinds.talk", "meetups.kinds.workshop", "meetups.kinds.social", "meetups.levels.open",
	"meetups.levels.beginner", "meetups.levels.intermediate", "meetups.levels.advanced",
	"meetups.levels.masterclass", "meetups.level_groups.hands_on", "meetups.level_groups.deep_dives",
	"meetups.languages.vi", "meetups.languages.en", "meetups.languages.zh", "meetups.languages.ja",
	"meetups.languages.ko", "meetups.languages.fr",
	"meetups.audiences.beginners", "meetups.audiences.experts", "meetups.audiences.students", "meetups.audiences.teams",
	"meetups.audience_descriptions.beginners", "meetups.audience_descriptions.experts",
	"meetups.audience_descriptions.students", "meetups.audience_descriptions.teams",
	"venues.amenities.wifi", "venues.amenities.step_free_access", "venues.amenities.projector", "venues.amenities.parking",
	"subscribers.sources.website", "subscribers.sources.panel", "subscribers.sources.import",
	"publications.current",
	"staff.roles.admin", "staff.roles.editor", "staff.roles.author", "staff.roles.contributor", "staff.roles.moderator",
	"staff.roles.viewer",
	"comments.statuses.pending", "comments.statuses.approved", "comments.statuses.spam",
	"posts.stages.pitch", "posts.stages.draft", "posts.stages.in_review", "posts.stages.ready",
	"posts.visibilities.public", "posts.visibilities.members", "posts.visibilities.private",
	"posts.visibilities.public_description", "posts.visibilities.members_description",
	"posts.visibilities.private_description",
	"refusals.writers_keep_drafts", "refusals.admins_see_fees", "refusals.already_in_review",
	"refusals.pitch_commissioned", "refusals.already_reviewed", "refusals.editors_review",
	"refusals.ready_needs_excerpt", "refusals.community_organises_meetups",
	"refusals.editors_change_settings", "refusals.confirmed_slot", "refusals.editors_set_programme",
	"refusals.editor_files_posts", "refusals.editors_keep_sections", "refusals.moderate_comments",
	"refusals.issue_sent", "refusals.editors_write_newsletter", "refusals.agenda_has_confirmed_slot",
	"refusals.editors_clear_agenda", "refusals.writer_and_editors_discuss", "refusals.no_posts",
	"refusals.edit_own_posts", "refusals.unpublish_first", "refusals.delete_own_posts",
	"refusals.editor_publishes", "refusals.publish_own_posts", "refusals.editor_hands_over",
	"refusals.editor_syncs_feed", "refusals.editor_chooses_reviewer", "refusals.export_mailing_list",
	"refusals.addresses_private", "refusals.editor_tags_posts", "refusals.editors_curate_tags",
	"refusals.no_staff_list", "refusals.admins_invite", "refusals.admins_edit_admins",
	"refusals.cant_edit_staff", "refusals.cant_delete_yourself", "refusals.admins_close_staff_accounts",
	"refusals.delete_account_in_portal", "refusals.admins_delete_staff",
	"refusals.own_role", "refusals.admins_change_roles", "refusals.manage_on_profile",
	"refusals.admins_reset_mfa", "refusals.admins_revoke_ai", "refusals.admins_manage_tokens",
	"refusals.community_books_venues", "refusals.editors_keep_settings", "refusals.editors_keep_images",
	"refusals.attach_from_editor", "refusals.image_in_use", "refusals.portal_for_writers",
	"refusals.publisher_admins", "refusals.editors_read_analytics", "refusals.style_guide_writers",
	"refusals.admins_choose_role", "refusals.admins_see_access", "refusals.editor_changes_published",
	"subscribers.statuses.pending", "subscribers.statuses.subscribed", "subscribers.statuses.unsubscribed", "subscribers.statuses.bounced",
	"issues.statuses.draft", "issues.statuses.scheduled", "issues.statuses.sent",
).Messages("en", resources.RecordsEn).Messages("vi", resources.RecordsVi)
