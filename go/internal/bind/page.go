package bind

import (
	"context"
	"math"

	"go.laravel.com/task"
)

// Window is the part of a list that a page reads: the records after the
// first Offset of its order, or of the reversed order when FromEnd is set,
// whose last pages are then as fast as the first.
type Window struct {
	Offset, Limit int
	FromEnd       bool
}

// NumberedPage reads a page of a list that counts its records. The count is
// exact, or with a CountLimit, reads that many records and one more (D42),
// and runs beside the first page's read.
type NumberedPage struct {
	// Number is the page asked for, whose last page a higher one reads, and
	// Size is how many records a page holds.
	Number, Size int
	// Total, unless it is nil, is the total that the list counted before,
	// which another of its pages carries so that the list doesn't count
	// again. The list counts all the same when the page doesn't hold the
	// records that the total promises, and before it reads a page from the
	// end, which a total that changed would shift.
	Total *int64
	// CountLimit, unless it is 0, is the most records that the list counts.
	CountLimit int
	// Reverses is whether the list's order also reads from its end.
	Reverses bool
	// Count returns how many records the list holds, or limit of them at
	// most unless it is 0.
	Count func(ctx context.Context, limit int) (int, error)
	// Read reads the window's records in the list's order, keeps them for
	// the caller and returns how many it read.
	Read func(ctx context.Context, window Window) (int, error)
}

// Get reads the page, and returns its number and the list's total. Past the
// CountLimit, the total is the records known to exist: the page's, and one
// more when another page follows, for which Read is asked one record more
// than the page holds.
func (p NumberedPage) Get(ctx context.Context) (number, total int, err error) {
	// As a paginator reads a page's number, so that no offset overflows.
	p.Number = min(max(p.Number, 1), math.MaxUint32)
	if p.CountLimit > 0 {
		return p.limited(ctx)
	}
	switch {
	case p.Total != nil && !p.readsFromEnd(int(*p.Total)):
		total = int(*p.Total)
	case p.Number == 1:
		total, _, err = p.counted(ctx, 0, Window{Limit: p.Size})
		return 1, total, err
	default:
		if total, err = p.Count(ctx, 0); err != nil {
			return 0, 0, err
		}
	}
	number, read, err := p.window(ctx, total)
	if err != nil || p.holds(total, number, read) {
		return number, total, err
	}
	// The records changed since the list counted them.
	if total, err = p.Count(ctx, 0); err != nil {
		return 0, 0, err
	}
	number, _, err = p.window(ctx, total)

	return number, total, err
}

func (p NumberedPage) limited(ctx context.Context) (number, total int, err error) {
	window := Window{Offset: (p.Number - 1) * p.Size, Limit: p.Size + 1}
	read := 0
	if p.Total != nil && p.Number > 1 {
		total = min(int(*p.Total), p.CountLimit+1)
		read, err = p.Read(ctx, window)
	} else {
		total, read, err = p.counted(ctx, p.CountLimit+1, window)
	}
	if err != nil {
		return 0, 0, err
	}
	if read == 0 && p.Number > 1 {
		if total, err = p.Count(ctx, p.CountLimit+1); err != nil {
			return 0, 0, err
		}
		if total <= p.CountLimit {
			number = p.last(total)
			_, err = p.Read(ctx, Window{Offset: (number - 1) * p.Size, Limit: p.Size})
			return number, total, err
		}
	}
	if total > p.CountLimit {
		total = max(p.CountLimit+1, window.Offset+read)
	}

	return p.Number, total, nil
}

// The count and the read each take a connection of their own, or their turns on a transaction's.
func (p NumberedPage) counted(ctx context.Context, limit int, window Window) (total, read int, err error) {
	err = task.Run(ctx,
		func(ctx context.Context) (err error) {
			total, err = p.Count(ctx, limit)
			return err
		},
		func(ctx context.Context) (err error) {
			read, err = p.Read(ctx, window)
			return err
		},
	)

	return total, read, err
}

func (p NumberedPage) window(ctx context.Context, total int) (number, read int, err error) {
	number = min(p.Number, p.last(total))
	offset := (number - 1) * p.Size
	window := Window{Offset: offset, Limit: p.Size}
	if p.readsFromEnd(total) {
		window.Limit = min(p.Size, total-offset)
		window.Offset, window.FromEnd = total-offset-window.Limit, true
	}
	read, err = p.Read(ctx, window)

	return number, read, err
}

func (p NumberedPage) readsFromEnd(total int) bool {
	offset := (min(p.Number, p.last(total)) - 1) * p.Size

	return p.Reverses && offset < total && offset >= total-total/2
}

func (p NumberedPage) last(total int) int {
	return max((total-1)/p.Size+1, 1)
}

func (p NumberedPage) holds(total, number, read int) bool {
	expected := min(max(total-(number-1)*p.Size, 0), p.Size)

	return read == expected && (expected > 0 || total == 0)
}
