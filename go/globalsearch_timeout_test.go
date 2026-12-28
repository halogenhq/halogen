package halogen

import (
	"context"
	"reflect"
	"testing"
	"testing/synctest"
	"time"
)

func TestASearchThatPassesTwoSecondsLeavesTheOthers(t *testing.T) {
	finds := func(name string) func(context.Context) ([]string, error) {
		return func(context.Context) ([]string, error) { return []string{name}, nil }
	}
	synctest.Test(t, func(t *testing.T) {
		start := time.Now()
		found, err := searchAll(t.Context(), []search[[]string]{
			{"resource", "posts", finds("posts")},
			{"provider", "slow", func(ctx context.Context) ([]string, error) {
				<-ctx.Done()
				return []string{"late"}, ctx.Err()
			}},
			{"provider", "broken", func(ctx context.Context) ([]string, error) {
				<-ctx.Done()
				panic("no answer to read")
			}},
			{"provider", "docs", finds("docs")},
		})

		if err != nil || !reflect.DeepEqual(found, [][]string{{"posts"}, nil, nil, {"docs"}}) {
			t.Errorf("the searches found %v: %v", found, err)
		}
		if took := time.Since(start); took != 2*time.Second {
			t.Errorf("the searches took %s together", took)
		}
	})
}
