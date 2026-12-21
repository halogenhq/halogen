//go:build bench

package bench

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
)

const (
	// How much a payload grows before the comparison lists it.
	sizeTolerance = 0.05
	// How much slower than the baseline's a median is listed, above the noise.
	slowerBy   = 0.3
	slowerByMS = 5
	// The plans of a case that the summary shows, of its slowest queries.
	plansShown = 3
)

// The JSON of the Rust bench's report, whose names the two implementations share.
type report struct {
	Language string            `json:"language"`
	Engine   string            `json:"engine"`
	Server   map[string]string `json:"server"`
	Scales   []*scale          `json:"scales"`
}

type scale struct {
	// Of the subscribers, the posts and the comments, each.
	Rows        int          `json:"rows"`
	SeedSeconds float64      `json:"seed_seconds"`
	Cases       []*benchCase `json:"cases"`
	Failed      []failed     `json:"failed"`
	// The cases whose plans read without an index that they count on.
	Unindexed []unindexed `json:"unindexed,omitzero"`
}

type benchCase struct {
	Name    string  `json:"name"`
	Samples int     `json:"samples"`
	P50     float64 `json:"p50_ms"`
	P99     float64 `json:"p99_ms"`
	// The median request's.
	CPU     float64 `json:"cpu_ms"`
	Queries int64   `json:"queries"`
	// How often the median request asked the panel's policies, which an earlier report may lack.
	PolicyCalls *int64 `json:"policy_calls"`
	Bytes       int    `json:"bytes"`
	GzipBytes   int    `json:"gzip_bytes"`
	// The median request's, and the bytes that they asked for.
	Allocations uint64 `json:"allocations"`
	AllocatedKB uint64 `json:"allocated_kb"`
	// What each row of a longer page allocates.
	AllocationsPerRow uint64 `json:"allocations_per_row,omitzero"`
	// The rows an export wrote.
	Rows int `json:"rows,omitzero"`
	// The slowest first.
	Plans []plan `json:"plans"`

	body string
}

type failed struct {
	Name  string `json:"name"`
	Error string `json:"error"`
}

type unindexed struct {
	Name string `json:"name"`
	Plan string `json:"plan"`
}

func (r *report) publish(b *testing.B) {
	text := r.markdown()
	if file := os.Getenv("BENCH_BASELINE"); file != "" {
		var baseline report
		read, err := os.ReadFile(file)
		if err == nil {
			err = json.Unmarshal(read, &baseline)
		}
		if err != nil {
			b.Fatal(err)
		}
		text += list("Costlier than the baseline", r.compare(&baseline))
	}
	fmt.Println(text)
	if file := os.Getenv("GITHUB_STEP_SUMMARY"); file != "" {
		summary, err := os.OpenFile(file, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
		if err != nil {
			b.Fatal(err)
		}
		defer func() { _ = summary.Close() }()
		if _, err := summary.WriteString(text); err != nil {
			b.Fatal(err)
		}
	}
	if file := os.Getenv("BENCH_OUT"); file != "" {
		written, err := json.Marshal(r, jsontext.WithIndent("  "), json.Deterministic(true))
		if err != nil {
			b.Fatal(err)
		}
		if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
			b.Fatal(err)
		}
		if err := os.WriteFile(file, written, 0o644); err != nil {
			b.Fatal(err)
		}
	}
}

// compare returns where this run costs more than baseline on the same engine,
// in queries, policy calls, bytes or its median's time.
func (r *report) compare(baseline *report) []string {
	if baseline.Engine != r.Engine {
		return nil
	}
	var changes []string
	for _, scale := range r.Scales {
		for _, before := range baseline.Scales {
			if before.Rows != scale.Rows {
				continue
			}
			for _, c := range scale.Cases {
				found := slices.IndexFunc(before.Cases, func(was *benchCase) bool { return was.Name == c.Name })
				if found < 0 {
					continue
				}
				was := before.Cases[found]
				at := fmt.Sprintf("%s rows, %s", thousands(scale.Rows), c.Name)
				if c.Queries > was.Queries {
					changes = append(changes, fmt.Sprintf("%s: %d queries, up from %d", at, c.Queries, was.Queries))
				}
				if was.PolicyCalls != nil && *c.PolicyCalls > *was.PolicyCalls {
					changes = append(changes, fmt.Sprintf("%s: %d policy calls, up from %d", at, *c.PolicyCalls, *was.PolicyCalls))
				}
				if float64(c.Bytes) > float64(was.Bytes)*(1+sizeTolerance) {
					changes = append(changes, fmt.Sprintf("%s: %d bytes, up from %d", at, c.Bytes, was.Bytes))
				}
				if c.P50 > was.P50+slowerByMS && c.P50 > was.P50*(1+slowerBy) {
					changes = append(changes, fmt.Sprintf("%s: p50 %.1f ms, up from %.1f", at, c.P50, was.P50))
				}
			}
		}
	}

	return changes
}

func list(title string, items []string) string {
	if len(items) == 0 {
		return ""
	}

	return "\n### " + title + "\n\n- " + strings.Join(items, "\n- ") + "\n"
}

func (r *report) markdown() string {
	var settings []string
	for _, name := range slices.Sorted(maps.Keys(r.Server)) {
		settings = append(settings, name+" "+r.Server[name])
	}
	var text strings.Builder
	for _, scale := range r.Scales {
		rows := thousands(scale.Rows)
		fmt.Fprintf(&text, "### Go on %s at %s rows\n\nSubscribers, posts and comments, %s each, seeded in %.0f s. Server: %s.\n\n",
			r.Engine, rows, rows, scale.SeedSeconds, strings.Join(settings, ", "))
		text.WriteString("| Case | Samples | p50 | p99 | CPU | Queries | Policy calls | Payload | gzip | Allocations | Slowest query |\n")
		text.WriteString("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|\n")
		for _, c := range scale.Cases {
			name := c.Name
			if c.Rows > 0 {
				name += " (" + thousands(c.Rows) + " rows)"
			}
			allocated := kilobytes(int(c.AllocatedKB) * 1024)
			allocations := fmt.Sprintf("%s (%s)", thousands(int(c.Allocations)), allocated)
			if c.AllocationsPerRow > 0 {
				allocations += ", " + thousands(int(c.AllocationsPerRow)) + " a row"
			}
			fmt.Fprintf(&text, "| %s | %d | %.1f ms | %.1f ms | %.1f ms | %d | %d | %s | %s | %s | %s |\n",
				name, c.Samples, c.P50, c.P99, c.CPU, c.Queries, *c.PolicyCalls, kilobytes(c.Bytes), kilobytes(c.GzipBytes),
				allocations, c.slowest())
		}
		for _, f := range scale.Failed {
			fmt.Fprintf(&text, "\nFailed: %s, which %s.\n", f.Name, f.Error)
		}
		for _, u := range scale.Unindexed {
			fmt.Fprintf(&text, "\nWithout its index: %s, which %s.\n", u.Name, u.Plan)
		}
		text.WriteString("\n")
		scale.writePlans(&text)
	}

	return text.String()
}

// Folded: the JSON report keeps every query's.
func (s *scale) writePlans(text *strings.Builder) {
	if !slices.ContainsFunc(s.Cases, func(c *benchCase) bool { return len(c.Plans) > 0 }) {
		return
	}
	fmt.Fprintf(text, "<details><summary>The plans of each case's %d slowest queries at %s rows</summary>\n\n", plansShown, thousands(s.Rows))
	for _, c := range s.Cases {
		fmt.Fprintf(text, "#### %s\n\n", c.Name)
		for _, p := range c.Plans[:min(len(c.Plans), plansShown)] {
			fmt.Fprintf(text, "%.1f ms\n\n```sql\n%s\n```\n\n", p.MS, p.SQL)
			if p.Error != "" {
				fmt.Fprintf(text, "No plan: %s\n\n", p.Error)
			} else {
				fmt.Fprintf(text, "```text\n%s\n```\n\n", strings.Join(p.Lines, "\n"))
			}
		}
	}
	text.WriteString("</details>\n\n")
}

// slowest is the slowest query's time, and how its plan reads its first two
// tables or indexes.
func (c *benchCase) slowest() string {
	if len(c.Plans) == 0 {
		return ""
	}
	var reads []string
	for _, line := range c.Plans[0].Lines {
		node := strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(line), "->"))
		isRead := strings.Contains(node, " on ") || strings.HasPrefix(node, "SCAN ") || strings.HasPrefix(node, "SEARCH ")
		if isRead && !strings.Contains(node, ": ") && !slices.Contains(reads, node) {
			reads = append(reads, node)
		}
	}
	text := fmt.Sprintf("%.1f ms %s", c.Plans[0].MS, strings.Join(reads[:min(len(reads), 2)], ", "))

	return strings.ReplaceAll(strings.TrimSpace(text), "|", `\|`)
}

func kilobytes(bytes int) string {
	return fmt.Sprintf("%.1f KB", float64(bytes)/1024)
}

func thousands(number int) string {
	digits := strconv.Itoa(number)
	for at := len(digits) - 3; at > 0; at -= 3 {
		digits = digits[:at] + "," + digits[at:]
	}

	return digits
}
