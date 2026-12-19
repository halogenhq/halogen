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
	"menu.style_guide", "menu.contributor_portal", "menu.profile", "menu.clear_my_drafts",
	"menu.clear_my_drafts_description", "menu.drafts_cleared",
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
	"assistant.otherwise_none", "assistant.failed", "assistant.declined", "assistant.declined_some",
	"comments.post", "comments.author", "comments.author_name", "comments.author_email", "comments.body",
	"comments.status", "comments.ip_address", "comments.received", "comments.deleted", "comments.empty_heading",
	"comments.empty_description", "comments.comment", "comments.pending",
	"meetups.none_planned", "meetups.in_person", "meetups.online", "meetups.when", "meetups.where",
	"meetups.calendar_month",
	"places.open_map", "places.none",
	"posts.not_ready",
	"assistant.review_screen", "assistant.quarter_screen", "assistant.quarter_published",
	"assistant.quarter_by_section", "assistant.quarter_latest",
	"meetups.title", "meetups.kind", "meetups.level", "meetups.starts_at", "meetups.ends_at",
	"meetups.registration_closes_at", "meetups.registration_closes_help", "meetups.recorded",
	"meetups.recorded_description", "meetups.stream_url", "meetups.stream_address", "meetups.stream_key",
	"meetups.capacity", "meetups.unlimited", "meetups.reserved_seats", "meetups.sponsors_hold_all",
	"meetups.sponsors_hold_all_description", "meetups.paid", "meetups.price", "meetups.topics", "meetups.keywords",
	"meetups.keywords_help", "meetups.languages", "meetups.audiences", "meetups.description", "meetups.slides",
	"meetups.slides_help", "meetups.speakers", "meetups.speaker_name", "meetups.speaker_topic", "meetups.minutes",
	"meetups.github_account", "meetups.keynote", "meetups.headshot", "meetups.copy_email", "meetups.add_speaker",
	"meetups.agenda", "meetups.add_slot", "meetups.starts", "meetups.ends", "meetups.open_end",
	"meetups.online_only", "meetups.streamed", "meetups.in_the_room_only", "meetups.no_topics",
	"meetups.no_keywords", "meetups.no_speakers", "meetups.minutes_suffix", "meetups.talk", "meetups.speaker",
	"meetups.slot", "meetups.free", "meetups.upcoming", "meetups.near", "meetups.within", "meetups.within_help",
	"meetups.duplicate_next_month", "meetups.duplicate_next_month_description",
	"agenda.model", "agenda.plural", "agenda.confirmed", "agenda.confirmed_help",
	"settings.title", "settings.publication_description", "settings.site_name", "settings.tagline",
	"settings.contact_email", "settings.contact_email_help", "settings.comments_enabled",
	"settings.search_engines_description", "settings.structured_data", "settings.tools", "settings.send_test_email",
	"settings.purge_cache", "settings.purge_cache_description", "settings.invite_staff",
	"staff.access", "staff.access_label", "staff.ability", "staff.their_role", "staff.allowed", "staff.denied",
	"staff.depends_on_the_record", "staff.contact_details", "staff.top_writers",
	"meetups.add_speakers", "meetups.upload_slides",
	"meetups.hashtags", "meetups.no_hashtags", "meetups.photos",
).Messages("en", resources.NewsroomEn).Messages("vi", resources.NewsroomVi)
