// Package grid lays out the columns of a form's or a filter form's grid.
package grid

import (
	"maps"

	"halogenhq.dev/halogen/schema"
)

// columnFloorRem is the narrowest a grid's column gets, in rem.
const columnFloorRem = 14

// sizes are the container sizes with their widths in rem, from the
// narrowest.
var sizes = []struct {
	size schema.ContainerSize
	rem  int
}{
	{"xs", 20}, {"sm", 24}, {"md", 28}, {"lg", 32}, {"xl", 36}, {"2xl", 42},
	{"3xl", 48}, {"4xl", 56}, {"5xl", 64}, {"6xl", 72}, {"7xl", 80},
}

// Columns returns the columns of a grid that shows as many of columns as
// fit its container, each at least 14rem wide, and all of them in the widest:
// 2 is one column below md and two from it.
func Columns(columns int) schema.Responsive[int] {
	columns = min(255, max(columns, 1))
	steps := schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{}}
	shown := 1
	for i, size := range sizes {
		fits := min(size.rem/columnFloorRem, columns)
		if i == len(sizes)-1 {
			fits = columns
		}
		if fits > shown {
			steps.At[size.size] = fits
			shown = fits
		}
	}

	return steps
}

// Counts limits each grid count to the range of a wire count.
func Counts(counts schema.Responsive[int]) schema.Responsive[int] {
	if counts.Default != nil {
		counts.Default = new(min(255, max(1, *counts.Default)))
	}
	counts.At = maps.Clone(counts.At)
	for size, count := range counts.At {
		counts.At[size] = min(255, max(1, count))
	}
	return counts
}
