package export

import "testing"

func TestACellThatASpreadsheetWouldRunStartsWithAQuote(t *testing.T) {
	for _, cell := range []string{`=HYPERLINK("http://evil.example","x")`, "+cmd", "-2+3", "@SUM(A1)", "\tx", "\rx", "-inf", "+NaN", "-"} {
		if got := Protect(cell); got != "'"+cell {
			t.Errorf("Protect(%q) = %q, want it after a quote", cell, got)
		}
	}
}

func TestTextAndNumbersStayAsTheyAre(t *testing.T) {
	for _, cell := range []string{"", "Hello", "a=b", "-5", "+42", "-4.2", "+.5", "-1e3", "-2E-7", "42", " =x"} {
		if got := Protect(cell); got != cell {
			t.Errorf("Protect(%q) = %q, want it as it is", cell, got)
		}
	}
}

func TestALineQuotesTheCellsThatNeedIt(t *testing.T) {
	got := Line([]string{"plain", "a, b", `say "hi"`, "two\nlines", ""}, nil)
	if want := "plain,\"a, b\",\"say \"\"hi\"\"\",\"two\nlines\",\r\n"; got != want {
		t.Errorf("Line = %q, want %q", got, want)
	}
}

func TestEachColumnSaysWhetherItIsProtected(t *testing.T) {
	if got, want := Line([]string{"=1+1", "=1+1"}, []bool{true, false}), "'=1+1,=1+1\r\n"; got != want {
		t.Errorf("Line = %q, want %q", got, want)
	}
}
