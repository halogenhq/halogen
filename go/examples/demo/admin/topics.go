package admin

import (
	tags "github.com/halogenhq/halogen-tags/go"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// topics are a meetup's topics, Spatie's tags of the type topic, which the
// editors name in English and Vietnamese, since the meetups serve both titles
// and both communities, and among which the community team chooses.
func topics() *tags.Tags[models.Meetup] {
	return tags.OfType[models.Meetup]("topic").CreatesTagsFor(policies.CreateTopics)
}

// topicsPlugin is the Topics page at the Events desk, after the calendar,
// over one set of topics that both titles share, as they share the meetups.
// A deleted meetup's topics come off it.
func topicsPlugin() *tags.Plugin[models.User] {
	return tags.New[models.User]().
		Page(tags.NewPage("topic").
			Slug("topics").
			ModelLabel(newsroom.Words.Label("topics.model")).
			PluralModelLabel(newsroom.Words.Label("topics.plural")).
			NavigationGroup(deskEvents).
			NavigationSort(4)).
		SharedType("topic").
		Owner[models.Meetup]()
}
