package documents

import (
	"bytes"
	"fmt"
	"strings"
	"testing"

	"github.com/pdfcpu/pdfcpu/pkg/api"
	"github.com/pdfcpu/pdfcpu/pkg/pdfcpu/model"
	"github.com/pdfcpu/pdfcpu/pkg/pdfcpu/types"
)

// statement is a file of pages pages on a paper of width points, with a link on
// the first to the anchor total on the last.
func statement(pages, width int) []byte {
	const first = 4
	kids := make([]string, pages)
	for i := range kids {
		kids[i] = fmt.Sprintf("%d 0 R", first+i)
	}
	objects := []string{
		fmt.Sprintf("<< /Type /Catalog /Pages 2 0 R /Dests << /total [%s /Fit] >> >>", kids[pages-1]),
		fmt.Sprintf("<< /Type /Pages /Kids [%s] /Count %d /MediaBox [0 0 %d 842] >>", strings.Join(kids, " "), pages, width),
		"<< /Type /Annot /Subtype /Link /Rect [0 0 100 20] /Dest /total >>",
	}
	for i := range pages {
		annotations := ""
		if i == 0 {
			annotations = " /Annots [3 0 R]"
		}
		objects = append(objects, "<< /Type /Page /Parent 2 0 R /Resources << >>"+annotations+" >>")
	}
	var file bytes.Buffer
	file.WriteString("%PDF-1.7\n")
	offsets := make([]int, len(objects))
	for i, object := range objects {
		offsets[i] = file.Len()
		fmt.Fprintf(&file, "%d 0 obj\n%s\nendobj\n", i+1, object)
	}
	at := file.Len()
	fmt.Fprintf(&file, "xref\n0 %d\n0000000000 65535 f \n", len(objects)+1)
	for _, offset := range offsets {
		fmt.Fprintf(&file, "%010d 00000 n \n", offset)
	}
	fmt.Fprintf(&file, "trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n", len(objects)+1, at)

	return file.Bytes()
}

func TestAMergedFileHasEveryPageInOrderAndEachLinkLeadsToItsOwnFile(t *testing.T) {
	ctx := t.Context()
	merged, err := merge(ctx, [][]byte{statement(2, 595), statement(1, 420)})
	if err != nil {
		t.Fatal(err)
	}
	file, err := api.ReadAndValidate(ctx, bytes.NewReader(merged), model.NewStatelessConfiguration())
	if err != nil {
		t.Fatal(err)
	}
	if file.PageCount != 3 {
		t.Fatalf("the file has %d pages", file.PageCount)
	}
	// The first file's link leads to its second page, and the second file's to its only one.
	targets := map[int]int{1: 2, 3: 3}
	for number, width := range []float64{595, 595, 420} {
		number++
		page, _, inherited, err := file.PageDict(ctx, number, false)
		if err != nil {
			t.Fatal(err)
		}
		if got := inherited.MediaBox.Width(); got != width {
			t.Errorf("page %d is %v wide, not %v", number, got, width)
		}
		target, linked := targets[number]
		if !linked {
			continue
		}
		annotations, err := file.DereferenceArray(page["Annots"])
		if err != nil || len(annotations) != 1 {
			t.Fatalf("page %d has the annotations %v: %v", number, annotations, err)
		}
		link, err := file.DereferenceDict(annotations[0])
		if err != nil {
			t.Fatal(err)
		}
		destination, err := file.DereferenceArray(link["Dest"])
		if err != nil || len(destination) == 0 {
			t.Fatalf("page %d links to %v: %v", number, link["Dest"], err)
		}
		_, want, _, err := file.PageDict(ctx, target, false)
		if err != nil {
			t.Fatal(err)
		}
		if got, ok := destination[0].(types.IndirectRef); !ok || got.ObjectNumber != want.ObjectNumber {
			t.Errorf("page %d links to %v, not to page %d at %v", number, destination[0], target, want)
		}
	}
}

func TestOneFileIsMergedAsItIs(t *testing.T) {
	alone := statement(1, 595)
	merged, err := merge(t.Context(), [][]byte{alone})
	if err != nil || !bytes.Equal(merged, alone) {
		t.Errorf("one file is merged into %d bytes: %v", len(merged), err)
	}
}

func TestAFilesNameKeepsItsWordsAndLosesWhatAPathReads(t *testing.T) {
	for name, want := range map[string]string{
		"Hóa đơn 12/2026":  "Hóa đơn 12-2026.pdf",
		"../../etc/passwd": "..-..-etc-passwd.pdf",
		"Invoice 7.pdf":    "Invoice 7.pdf",
		"Invoice\r\n7":     "Invoice  7.pdf",
	} {
		if got := fileName(name); got != want {
			t.Errorf("%q is named %q, not %q", name, got, want)
		}
	}
	if got := len(fileName(strings.Repeat("a", 400))); got != nameLength+4 {
		t.Errorf("a long name has %d bytes", got)
	}
}
