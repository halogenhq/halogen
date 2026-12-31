package csvfile

import "testing"

func TestALineQuotesTheCellsThatNeedIt(t *testing.T) {
	for _, line := range []struct {
		cells []string
		want  string
	}{
		{[]string{"plain", "a, b", `say "hi"`, ""}, "plain,\"a, b\",\"say \"\"hi\"\"\",\r\n"},
		{[]string{"two\nlines", "two\r\nlines", "lone\rreturn"}, "\"two\nlines\",\"two\r\nlines\",\"lone\rreturn\"\r\n"},
		{[]string{" leading", "\ttab", "trailing ", `\.`}, "\" leading\",\"\ttab\",trailing ,\"\\.\"\r\n"},
		{[]string{""}, "\r\n"},
	} {
		if got := Line(line.cells, nil); got != line.want {
			t.Errorf("Line(%q) = %q, want %q", line.cells, got, line.want)
		}
	}
}

func TestALineLeavesItsCellsAsTheyWere(t *testing.T) {
	cells := []string{"=1+1"}
	Line(cells, []bool{true})
	if cells[0] != "=1+1" {
		t.Errorf("the cell is %q after its line, want it as it was", cells[0])
	}
}

func TestEachColumnSaysWhetherItIsProtected(t *testing.T) {
	if got, want := Line([]string{"=1+1", "=1+1"}, []bool{true, false}), "'=1+1,=1+1\r\n"; got != want {
		t.Errorf("Line = %q, want %q", got, want)
	}
}
