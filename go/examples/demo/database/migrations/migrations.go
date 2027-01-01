// Package migrations creates The Forge's tables, as the Rust Forge
// does and with the same names: the staff and their sessions, the publisher's
// titles, the framework's cache, queue and workflow tables, the newsroom, the
// events desk, the audience desk, the settings, the tables of Halogen's
// activity log, notifications, saved views, dashboard layouts, imports,
// collaborative drafts, discussions and their mutes, access tokens and OAuth
// server, the indexes that the lists' searches read, the schedule monitor's
// tables, the feature flags' values and the signatures.
package migrations

import (
	"go.laravel.com/cache"
	"go.laravel.com/db"
	"go.laravel.com/feature"
	"go.laravel.com/queue"
	"go.laravel.com/session"
	"go.laravel.com/workflow"
)

// All are The Forge's migrations, in order.
var All = []db.Migration{
	{Name: "0001_01_01_000000_create_publications_table", Run: createPublicationsTable},
	{Name: "0001_01_01_000000_create_users_table", Run: createUsersTable},
	{Name: "0001_01_01_000000_create_sessions_table", Run: session.CreateTable},
	{Name: "0001_01_01_000001_create_cache_table", Run: cache.CreateTables},
	{Name: "0001_01_01_000001_create_publication_user_table", Run: createPublicationUserTable},
	{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
	{Name: "0001_01_01_000003_create_categories_table", Run: createCategoriesTable},
	{Name: "0001_01_01_000004_create_category_user_table", Run: createCategoryUserTable},
	{Name: "0001_01_01_000005_create_post_tags_table", Run: createPostTagsTable},
	{Name: "0001_01_01_000006_create_posts_table", Run: createPostsTable},
	{Name: "0001_01_01_000007_create_post_tag_table", Run: createPostTagTable},
	{Name: "0001_01_01_000008_create_comments_table", Run: createCommentsTable},
	{Name: "0001_01_01_000009_create_venues_table", Run: createVenuesTable},
	{Name: "0001_01_01_000010_create_meetups_table", Run: createMeetupsTable},
	{Name: "0001_01_01_000011_create_agenda_items_table", Run: createAgendaItemsTable},
	{Name: "0001_01_01_000012_create_subscribers_table", Run: createSubscribersTable},
	{Name: "0001_01_01_000013_create_issues_table", Run: createIssuesTable},
	{Name: "0001_01_01_000015_create_activity_log_table", Run: createActivityLogTable},
	{Name: "0001_01_01_000016_create_notifications_table", Run: createNotificationsTable},
	{Name: "0001_01_01_000018_create_unaccent_extension", Run: createUnaccentExtension},
	{Name: "0001_01_01_000019_create_saved_views_table", Run: createSavedViewsTable},
	{Name: "0001_01_01_000020_create_search_indexes", Run: createSearchIndexes},
	{Name: "0001_01_01_000021_create_workflow_tables", Run: workflow.CreateTables},
	{Name: "0001_01_01_000022_create_imported_rows_table", Run: createImportedRowsTable},
	{Name: "2026_12_08_154823_create_halogen_collaboration_drafts_table", Run: createCollaborationDraftsTable},
	{Name: "2026_12_08_154823_create_halogen_discussion_messages_table", Run: createDiscussionMessagesTable},
	{Name: "2026_12_09_120000_create_halogen_oauth_tables", Run: createOAuthTables},
	{Name: "2026_12_09_160000_create_halogen_access_tokens_table", Run: createAccessTokensTable},
	{Name: "2026_12_17_120000_create_halogen_conversations_tables", Run: createConversationsTables},
	{Name: "2026_12_17_130000_create_halogen_screens_table", Run: createScreensTable},
	{Name: "2026_12_18_090000_create_schedule_monitor_tables", Run: createScheduleMonitorTables},
	{Name: "2026_12_20_090000_create_deliveries_table", Run: createDeliveriesTable},
	{Name: "2026_12_27_090000_create_dashboard_layouts_table", Run: createDashboardLayoutsTable},
	{Name: "2027_01_01_090000_create_halogen_discussion_mutes_table", Run: createDiscussionMutesTable},
	{Name: "2027_01_01_100000_create_features_table", Run: feature.CreateTable},
	{Name: "2027_01_01_110000_create_halogen_signatures_table", Run: createSignaturesTable},
}
