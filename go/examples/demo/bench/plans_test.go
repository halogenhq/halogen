//go:build bench

package bench

import (
	"cmp"
	"context"
	"fmt"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"go.laravel.com/db"
)

// A queryLog counts the application's queries, and keeps the reads of the
// request that a case explains: a transaction's begin and commit and a write
// have no plan to read.
type queryLog struct {
	ran atomic.Int64

	mu         sync.Mutex
	isKeeping  bool
	statements []statement
}

type statement struct {
	sql  string
	took time.Duration
}

func (l *queryLog) listen(_ context.Context, query db.ExecutedQuery) {
	l.ran.Add(1)
	l.mu.Lock()
	defer l.mu.Unlock()
	if l.isKeeping && (startsWith(query.SQL, "select") || startsWith(query.SQL, "with")) {
		l.statements = append(l.statements, statement{query.SQL, query.Duration})
	}
}

func startsWith(sql, verb string) bool {
	sql = strings.TrimSpace(sql)

	return len(sql) >= len(verb) && strings.EqualFold(sql[:len(verb)], verb)
}

func (l *queryLog) capture(send func()) []statement {
	l.keep(true)
	defer l.keep(false)
	send()
	l.mu.Lock()
	defer l.mu.Unlock()

	return l.statements
}

func (l *queryLog) keep(isKeeping bool) {
	l.mu.Lock()
	defer l.mu.Unlock()
	l.isKeeping, l.statements = isKeeping, nil
}

// A plan is a query of a case's request, as the database explains it without
// its values, which a query listener never sees.
type plan struct {
	SQL string `json:"sql"`
	// How long the query took in the request that the plan was taken from.
	MS float64 `json:"ms"`
	// A node per line.
	Lines []string `json:"lines"`
	Error string   `json:"error,omitzero"`
}

// explain returns the plans of statements on PostgreSQL and SQLite, the slowest
// first, each statement once.
func explain(ctx context.Context, conn *db.DB, statements []statement) []plan {
	var planned func(context.Context, *db.DB, string) ([]string, error)
	switch conn.Dialect() {
	case db.Postgres:
		planned = postgresPlan
	case db.SQLite:
		planned = sqlitePlan
	default:
		return nil
	}

	slices.SortStableFunc(statements, func(a, b statement) int { return cmp.Compare(b.took, a.took) })
	var plans []plan
	for _, s := range statements {
		if slices.ContainsFunc(plans, func(p plan) bool { return p.SQL == s.sql }) {
			continue
		}
		lines, err := planned(ctx, conn, s.sql)
		explained := plan{SQL: s.sql, MS: milliseconds(s.took), Lines: lines}
		if err != nil {
			explained.Error = err.Error()
		}
		plans = append(plans, explained)
	}

	return plans
}

var (
	placeholder = regexp.MustCompile(`\$(\d+)`)
	prepared    atomic.Int64
)

// The generic plan of the statement prepared with its placeholders, which a
// cached statement may settle on after its first five runs.
func postgresPlan(ctx context.Context, conn *db.DB, sql string) ([]string, error) {
	tx, err := conn.Begin(ctx)
	if err != nil {
		return nil, err
	}
	defer func() { _ = tx.Rollback(ctx) }()

	arguments := 0
	for _, found := range placeholder.FindAllStringSubmatch(sql, -1) {
		number, err := strconv.Atoi(found[1])
		if err != nil {
			return nil, err
		}
		arguments = max(arguments, number)
	}
	// A prepared statement outlives its transaction, so each has a name of its own.
	name := fmt.Sprintf("bench_plan_%d", prepared.Add(1))
	execute := name
	if arguments > 0 {
		execute += "(" + strings.Join(slices.Repeat([]string{"null"}, arguments), ", ") + ")"
	}
	for _, command := range []string{"set local plan_cache_mode = force_generic_plan", "prepare " + name + " as " + sql} {
		if _, err := tx.ExecContext(ctx, command); err != nil {
			return nil, err
		}
	}
	rows, err := tx.QueryContext(ctx, "explain (costs off) execute "+execute)
	if err != nil {
		return nil, err
	}
	defer func() { _ = rows.Close() }()
	var lines []string
	for rows.Next() {
		var line string
		if err := rows.Scan(&line); err != nil {
			return nil, err
		}
		lines = append(lines, line)
	}

	return lines, rows.Err()
}

// EXPLAIN QUERY PLAN with each placeholder bound to NULL, each node indented
// under its parent, as the shell prints it.
func sqlitePlan(ctx context.Context, conn *db.DB, sql string) ([]string, error) {
	rows, err := conn.QueryContext(ctx, "explain query plan "+sql, make([]any, strings.Count(sql, "?"))...)
	if err != nil {
		return nil, err
	}
	defer func() { _ = rows.Close() }()
	var lines []string
	depths := map[int64]int{}
	for rows.Next() {
		var id, parent, unused int64
		var detail string
		if err := rows.Scan(&id, &parent, &unused, &detail); err != nil {
			return nil, err
		}
		if above, ok := depths[parent]; ok {
			depths[id] = above + 1
		} else {
			depths[id] = 0
		}
		lines = append(lines, strings.Repeat("  ", depths[id])+detail)
	}

	return lines, rows.Err()
}

// server returns the engine's version, and the settings that decide what it
// keeps in memory.
func server(b *testing.B, ctx context.Context, conn *db.DB) map[string]string {
	settings := map[string]string{"version": "select version()"}
	switch conn.Dialect() {
	case db.Postgres:
		settings["version"] = "select current_setting('server_version')"
		for _, name := range []string{"effective_cache_size", "shared_buffers", "work_mem"} {
			settings[name] = "select current_setting('" + name + "')"
		}
	case db.SQLite:
		settings["version"] = "select sqlite_version()"
	}
	for name, query := range settings {
		value, err := conn.SelectOne[string](ctx, query)
		if err != nil {
			b.Fatal(err)
		}
		settings[name] = value
	}

	return settings
}
