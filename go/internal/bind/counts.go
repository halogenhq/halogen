package bind

import (
	"context"
	"strconv"

	"go.laravel.com/db"
)

type branchCount struct {
	Branch int
	Total  int64
}

// Counts returns how many rows each of queries holds, in its order, or counts
// limit of them and one more at most unless limit is 0. One statement counts
// them all, a branch of a union for each, so that each reads the index of its
// own conditions.
func Counts(ctx context.Context, queries []*db.Query, limit int) ([]int64, error) {
	var counted *db.Query
	for i, query := range queries {
		if limit > 0 {
			query = query.Limit(limit + 1)
		}
		// A union's rows come in no order of their own, so each carries its branch.
		branch := db.TableSub(query, "counted").SelectRaw(strconv.Itoa(i) + " as branch, count(*) as total")
		if counted == nil {
			counted = branch
		} else {
			counted = counted.UnionAll(branch)
		}
	}
	counts := make([]int64, len(queries))
	if counted == nil {
		return counts, nil
	}
	rows, err := counted.Get[branchCount](ctx)
	if err != nil {
		return nil, err
	}
	for _, row := range rows {
		counts[row.Branch] = row.Total
	}

	return counts, nil
}
