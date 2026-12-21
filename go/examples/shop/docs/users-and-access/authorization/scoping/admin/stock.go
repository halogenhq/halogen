package admin

//#region users-and-access/authorization/scoping-2
import "context"

// RunningOut counts the products that the user on ctx sees that are running
// out.
func RunningOut(ctx context.Context) (int, error) {
	query, err := Products().ScopedQuery(ctx)
	if err != nil {
		return 0, err
	}

	return query.Where("stock", "<", 10).Count(ctx)
}

//#endregion users-and-access/authorization/scoping-2
