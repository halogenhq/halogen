// Package newsroom holds the staff panel's own words where its Vietnamese
// staff read them beside Halogen's messages: the desks of the sidebar, the
// names of the newsroom's records, the dashboards' filters, widgets and
// action, the global search's details, the posts' lists, forms and pages,
// the posts' and the comments' tabs, titles and actions, the lists and forms
// of the tags, the sections and the images, the calendar's title, the queued
// tools' labels and the scripted assistant's words.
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
	"posts.publishing", "posts.search_engines", "posts.dates_words_comments", "posts.heading_tools", "posts.freelance",
	"posts.reads_at_least", "posts.reads_at_most", "categories.generate_slug",
	"assistant.review_screen", "assistant.quarter_screen", "assistant.quarter_published",
	"assistant.quarter_by_section", "assistant.quarter_latest",
	"posts.title", "posts.stage", "posts.author", "posts.category", "posts.subcategory", "posts.reviewer",
	"posts.tags", "posts.excerpt", "posts.excerpt_help", "posts.content", "posts.content_locked", "posts.cover",
	"posts.cover_licensed", "posts.cover_licensed_help", "posts.reading_time", "posts.minutes",
	"posts.minutes_after", "posts.fee", "posts.fee_help", "posts.created", "posts.updated", "posts.words",
	"posts.words_tooltip", "posts.publishing_description", "posts.is_published", "posts.published_at",
	"posts.expires_on", "posts.expires_on_help", "posts.visibility", "posts.comments", "posts.is_featured",
	"posts.featured_help", "posts.seo_title", "posts.seo_title_help", "posts.canonical_url",
	"posts.canonical_url_tooltip", "posts.no_tags", "posts.no_excerpt", "posts.article", "posts.not_written",
	"posts.no_cover", "posts.seo_title_placeholder", "posts.slug", "posts.written_here",
	"posts.fee_description", "posts.no_fee", "posts.not_published", "posts.never", "posts.not_timed",
	"posts.comment_written", "posts.submitted", "posts.comments_open", "posts.with_or_without_cover",
	"posts.with_cover", "posts.without_cover", "posts.any_stage", "posts.mine", "posts.submitted_for_review",
	"posts.has_comments", "posts.section", "posts.original_url", "posts.editorial", "posts.open_original",
	"posts.preview", "posts.add_comment", "posts.seo_preview", "posts.seo_description",
	"tags.model", "tags.plural", "tags.navigation", "tags.name", "tags.handle", "tags.posts",
	"categories.name", "categories.slug", "categories.slug_hint", "categories.name_taken", "categories.parent", "categories.color",
	"categories.color_help", "categories.accent", "categories.posts",
	"media.file_name", "media.file_name_help", "media.size", "media.uploaded",
).Messages("en", resources.NewsroomEn).Messages("vi", resources.NewsroomVi)
