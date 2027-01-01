package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createVenuesTable(ctx context.Context) error {
	return schema.Create(ctx, "venues", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("address")
		table.String("city")
		table.String("country_code").Length(2)
		table.String("postal_code").Nullable()
		table.String("phone").Nullable()
		table.String("website").Nullable()
		table.Integer("capacity")
		table.JSON("amenities").Default("[]")
		table.JSON("details").Default("[]")
		table.JSON("photos").Default("[]")
		table.Double("latitude").Nullable()
		table.Double("longitude").Nullable()
		table.Timestamps()

		// The Venues list's sorts.
		table.Index("name")
		table.Index("city")
		table.Index("capacity")
	})
}

func createMeetupsTable(ctx context.Context) error {
	return schema.Create(ctx, "meetups", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("venue_id").Nullable().References("venues").RestrictOnDelete()
		table.String("title")
		table.String("kind").Default("talk")
		table.String("level").Default("open")
		table.Timestamp("starts_at")
		table.Timestamp("ends_at").Nullable()
		table.Timestamp("registration_closes_at").Nullable()
		table.Boolean("online").Default(false)
		table.String("stream_url").Nullable()
		table.String("stream_key").Nullable()
		table.Integer("capacity").Nullable()
		table.Integer("reserved_seats").Default(0)
		table.Boolean("paid").Default(false)
		table.BigInteger("price").Nullable()
		table.JSON("hashtags").Default("[]")
		table.String("keywords").Nullable()
		table.JSON("languages").Default("[]")
		table.JSON("audiences").Default("[]")
		table.JSON("description").Nullable()
		table.JSON("slides").Default("[]")
		table.JSON("slide_names").Default("{}")
		table.JSON("speakers").Default("[]")
		table.Timestamp("cancelled_at").Nullable()
		table.Text("cancellation_reason").Nullable()
		table.Timestamps()

		// A venue's meetups, and the list's sorts and Upcoming filter.
		table.Index("venue_id")
		table.Index("title")
		table.Index("starts_at")
	})
}

func createAgendaItemsTable(ctx context.Context) error {
	return schema.Create(ctx, "agenda_items", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("meetup_id").Constrained().CascadeOnDelete()
		table.String("title")
		table.Time("starts_at")
		table.Integer("minutes").Nullable()
		table.Integer("position").Default(0)
		table.Boolean("confirmed").Default(false)
		table.Timestamps()

		// A meetup's programme, in its order.
		table.Index("meetup_id", "position")
	})
}

func createSignaturesTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_signatures", func(table *schema.Blueprint) {
		table.ID()
		table.Morphs("record")
		table.String("name")
		table.String("signer")
		table.String("method")
		table.Text("statement").Nullable()
		table.String("disk")
		table.String("path")
		table.String("collected_by").Nullable()
		table.Timestamp("signed_at")

		table.Unique("record_type", "record_id", "name")
	})
}
