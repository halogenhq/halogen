package migrations

//#region tables/search/11
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

func indexProductsFullText(ctx context.Context) error {
	switch db.From(ctx).Dialect() {
	case db.Postgres:
		return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
			table.FullText("name", "description").Language("english")
		})
	case db.MySQL, db.MariaDB:
		return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
			table.FullText("name", "description")
		})
	}
	for _, statement := range []string{
		`CREATE VIRTUAL TABLE products_fts USING fts5(name, description,
			content = 'products', content_rowid = 'id',
			tokenize = 'unicode61 remove_diacritics 2')`,
		`CREATE TRIGGER products_fts_insert AFTER INSERT ON products BEGIN
			INSERT INTO products_fts (rowid, name, description)
			VALUES (new.id, new.name, new.description); END`,
		`CREATE TRIGGER products_fts_delete AFTER DELETE ON products BEGIN
			INSERT INTO products_fts (products_fts, rowid, name, description)
			VALUES ('delete', old.id, old.name, old.description); END`,
		`CREATE TRIGGER products_fts_update AFTER UPDATE ON products BEGIN
			INSERT INTO products_fts (products_fts, rowid, name, description)
			VALUES ('delete', old.id, old.name, old.description);
			INSERT INTO products_fts (rowid, name, description)
			VALUES (new.id, new.name, new.description); END`,
		"INSERT INTO products_fts (products_fts) VALUES ('rebuild')",
	} {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}

//#endregion tables/search/11
