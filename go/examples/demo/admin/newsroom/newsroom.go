// Package newsroom holds the staff panel's own words where its Vietnamese
// staff read them beside Halogen's messages: the desks of the sidebar, the
// names of the newsroom's records, the dashboards' filters, widgets and
// action, the global search's details, the posts' and the comments' tabs,
// titles and actions, the calendar's title, the queued tools' labels and the
// scripted assistant's words.
package newsroom

import (
	"halogenhq.dev/halogen/i18n"

	"demo/resources"
)

// Key is a key of the newsroom catalog.
type Key string

// Words is the newsroom catalog, the Rust edition's Newsroom over CI's copy
// of its resources/lang/newsroom, which the panel registers, so that it
// fails to boot when one of its locales lacks a key's message. Its English
// messages are its fallback.
var Words = i18n.NewCatalog[Key]("newsroom",
	"desks.newsroom", "desks.events", "desks.audience", "desks.administration", "desks.website",
	"desks.operations", "desks.overview", "desks.new_post", "desks.analytics",
	"dashboard.days",
	"search.author", "search.category", "search.uncategorized", "search.venue", "search.online", "search.date",
	"search.meetup",
	"posts.subheading", "posts.archived", "posts.archived_subheading",
	"comments.title",
	"posts.model", "posts.plural", "posts.navigation", "posts.tab_all", "posts.tab_needs_review",
	"posts.tab_scheduled", "posts.search", "posts.sync_feed",
	"comments.model", "comments.plural", "comments.navigation", "comments.tab_pending", "comments.tab_approved",
	"comments.tab_spam",
	"categories.model", "categories.plural", "categories.navigation",
	"media.model", "media.plural", "media.navigation",
	"meetups.model", "meetups.plural", "meetups.navigation",
	"venues.model", "venues.plural", "venues.navigation",
	"subscribers.model", "subscribers.plural", "subscribers.navigation",
	"issues.model", "issues.plural", "issues.navigation",
	"staff.model", "staff.plural", "staff.navigation",
	"dashboard.section", "dashboard.every_section",
	"calendar.title",
	"settings.rebuild_search_index",
	"subscribers.remind_pending_readers",
	"dashboard.from", "dashboard.to", "dashboard.remove_bounced", "dashboard.remove_bounced_description",
	"dashboard.bounced_removed",
	"widgets.new_subscribers", "widgets.subscribers", "widgets.audience_growth", "widgets.last_12_months",
	"widgets.by_year", "widgets.subscribers_by_status", "widgets.pending_comments", "widgets.upcoming_meetups",
	"widgets.next_meetup", "widgets.posts_by_section", "widgets.posts_by_subsection", "widgets.posts",
	"widgets.published_per_week", "widgets.no_section", "widgets.writer_fees", "widgets.fees",
	"widgets.highest_fee", "widgets.meetups_held", "widgets.last_meetup", "widgets.seats_reserved",
	"widgets.no_meetups_held", "widgets.no_meetups_held_description", "widgets.plan_meetup", "widgets.slots",
	"widgets.confirmed", "widgets.ends_at",
	"comments.approve", "comments.approve_tooltip", "comments.approve_heading", "comments.posted",
	"comments.approved", "comments.mark_as_spam", "comments.mark_as_spam_tooltip", "comments.marked_as_spam",
	"posts.publish", "posts.publish_description", "posts.publish_at", "posts.publish_at_help",
	"posts.published", "posts.notifications.published", "posts.notifications.yours",
	"posts.notifications.review", "posts.notifications.open", "posts.view", "posts.publish_selected",
	"posts.publish_selected_description", "posts.publish_now", "posts.feature", "posts.unfeature",
	"posts.feature_denied", "posts.featured", "posts.unfeatured", "posts.schedule_instead", "posts.publish_on",
	"posts.publish_on_help", "posts.schedule_heading", "posts.schedule", "posts.scheduled",
	"posts.submit_for_review", "posts.submit_for_review_description", "posts.sent_for_review",
	"posts.change_author", "posts.new_author", "posts.change_author_heading", "posts.change_author_description",
	"posts.author_changed", "posts.copy_category", "posts.copy_category_description",
	"posts.copy_category_submit", "posts.category_copied", "posts.category_copied_skipping",
	"assistant.review", "assistant.review_done", "assistant.publish_ready", "assistant.publish_ready_done",
	"assistant.approve_comments", "assistant.approve_comments_done", "assistant.quarter",
	"assistant.quarter_done", "assistant.excerpt", "assistant.excerpt_done", "assistant.delete_spam",
	"assistant.delete_spam_done", "assistant.clear_queue", "assistant.clear_queue_done", "assistant.otherwise",
	"assistant.otherwise_none", "assistant.failed",
	"comments.post", "comments.author", "comments.author_name", "comments.author_email", "comments.body",
	"comments.status", "comments.ip_address", "comments.received", "comments.deleted", "comments.empty_heading",
	"comments.empty_description", "comments.comment", "comments.pending",
	"meetups.none_planned", "meetups.in_person", "meetups.online", "meetups.when", "meetups.where",
	"meetups.calendar_month",
	"places.open_map", "places.none",
	"posts.not_ready",
	"assistant.review_screen", "assistant.quarter_screen", "assistant.quarter_published",
	"assistant.quarter_by_section", "assistant.quarter_latest",
	"venues.address", "venues.street", "venues.postal_code_and_city", "venues.country", "venues.country_help",
	"venues.detail", "venues.value", "venues.door_code", "venues.details_help", "venues.location",
	"venues.no_phone", "venues.photo", "venues.no_photos", "venues.meetups_booked", "venues.meetups",
	"venues.no_meetups", "venues.starts", "venues.ends", "venues.open_end", "venues.entry", "venues.free",
	"venues.meetups_nearby", "venues.kind", "venues.reserved",
	"subscribers.language", "subscribers.editions", "subscribers.send_confirmation",
	"subscribers.send_confirmation_help", "subscribers.confirmation_sent", "subscribers.no_edition",
	"subscribers.subscribed_from", "subscribers.confirmed", "subscribers.not_yet", "subscribers.subscribed",
	"subscribers.rules", "subscribers.subscription", "subscribers.segment", "subscribers.segment_help",
	"subscribers.mask", "subscribers.mask_help", "subscribers.send_the_confirmation",
	"issues.compose", "issues.compose_help", "issues.editors_note", "issues.sections", "issues.sections_help",
	"issues.post", "issues.post_help", "issues.url", "issues.add_section", "issues.schedule",
	"issues.schedule_help", "issues.hanoi_time", "issues.hanoi_time_help", "issues.track_opens",
	"issues.send_at", "issues.no_preheader", "issues.sends", "issues.sent", "issues.preheader_untranslated",
	"staff.profile", "staff.time_zone", "staff.hanoi", "staff.time_zone_help", "staff.email_verified",
	"staff.not_verified", "staff.security", "staff.password", "staff.password_help", "staff.confirm_password",
	"staff.api_access", "staff.api_access_help", "staff.api_token", "staff.api_token_help", "staff.mfa",
	"staff.mfa_help", "staff.second_factor", "staff.beats", "staff.beats_help", "staff.posts", "staff.fees",
	"staff.fees_help", "staff.average_reading_time", "staff.reading_time_help", "staff.posts_this_quarter",
	"staff.fees_this_quarter", "staff.no_posts_this_quarter",
	"profile.account", "profile.current_password", "profile.current_password_hint", "profile.about_you",
	"profile.portrait", "profile.bio_help", "profile.language", "profile.saved",
	"publications.tagline_help", "publications.accent", "publications.accent_help", "publications.saved",
	"publications.register", "publications.profile", "publications.name", "publications.slug",
	"publications.tagline", "publications.logo", "publications.slug_reserved",
).Messages("en", resources.NewsroomEn).Messages("vi", resources.NewsroomVi)
