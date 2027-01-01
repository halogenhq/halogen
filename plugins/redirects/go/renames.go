package redirects

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/db"
	"go.laravel.com/model"
)

// HasLink is a model whose records have a page on the website. Name it to
// the plugin with Owner, which then keeps the old address of each renamed
// record:
//
//	func (Post) LinkColumn() string { return "slug" }
//
//	func (Post) Link(_ context.Context, slug string) (string, error) {
//		return "/blog/" + slug, nil
//	}
type HasLink interface {
	// LinkColumn returns the column that the address follows, such as slug.
	LinkColumn() string
	// Link returns the path of the record's page while that column holds
	// value, such as /blog/rust-in-2026. A whole URL counts from its path on.
	// It is empty for a record without a page, such as a draft, which keeps
	// no old address.
	Link(ctx context.Context, value string) (string, error)
}

// Keeps the old address of a renamed record, in the transaction that renames
// it.
func keepOldLink[M HasLink](ctx context.Context, event model.Updated[M]) error {
	change, ok := event.Changed(event.Model.LinkColumn())
	if !ok {
		return nil
	}
	old, err := event.Model.Link(ctx, textOf(change.Old))
	if err != nil || old == "" {
		return err
	}
	link, err := event.Model.Link(ctx, textOf(change.New))
	if err != nil || link == "" {
		return err
	}
	old, link = relative(old), relative(link)
	from := PathOf(old)
	if from == PathOf(link) || !fits(from) {
		return nil
	}
	kind, key := ownerOf(event.Model)

	return keep(ctx, old, Redirect{OwnerType: &kind, OwnerID: &key, FromPath: from, ToPath: link, Status: StatusPermanent})
}

// Forgets the old addresses of a deleted record, which lead to a page that
// the website lost.
func forgetOldLinks[M HasLink](ctx context.Context, event model.Deleted[M]) error {
	kind, key := ownerOf(event.Model)
	_, err := model.Query[Redirect]().WhereEq("owner_type", kind).WhereEq("owner_id", key).Delete(ctx)

	return err
}

func ownerOf[M any](record M) (kind, key string) {
	return model.MorphName[M](), fmt.Sprint(model.Keys([]M{record})[0])
}

// What a column of any string type holds, empty for null.
func textOf(value any) string {
	if v := reflect.Indirect(reflect.ValueOf(value)); v.IsValid() && v.Kind() == reflect.String {
		return v.String()
	}

	return ""
}

// Writes kept, whose old address the model spells old. The addresses that led
// there lead straight to the record too, and the record's page leads nowhere
// else. A redirect of the old address that somebody added stays as they set
// it.
func keep(ctx context.Context, old string, kept Redirect) error {
	if _, err := model.Query[Redirect]().WhereEq("from_path", PathOf(kept.ToPath)).
		WhereGroup(func(q *model.Builder[Redirect]) *model.Builder[Redirect] {
			return q.WhereNotNull("owner_type").OrWhereEq("to_path", kept.FromPath).OrWhereEq("to_path", old)
		}).Delete(ctx); err != nil {
		return err
	}
	// An earlier rename wrote the link as the model spells it, and somebody by hand perhaps the path.
	if _, err := model.Query[Redirect]().WhereIn("to_path", []string{kept.FromPath, old}).Update(ctx, db.Values{"to_path": kept.ToPath}); err != nil {
		return err
	}

	there, err := model.Query[Redirect]().WhereEq("from_path", kept.FromPath).First(ctx)
	switch {
	case db.IsNotFound(err):
		err = model.Create(ctx, &kept)
	case err == nil && there.OwnerType == nil:
		return nil
	case err == nil:
		err = model.Update(ctx, &there, db.Values{"owner_type": kept.OwnerType, "owner_id": kept.OwnerID, "to_path": kept.ToPath, "status": kept.Status})
	}
	if err != nil {
		return err
	}

	return forgetMissing(ctx, kept.FromPath)
}
