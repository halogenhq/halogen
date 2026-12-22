package xlsx

import (
	"archive/zip"
	"cmp"
	"encoding/xml"
	"errors"
	"io"
	"path"
	"strconv"
	"strings"

	"github.com/xuri/excelize/v2"
)

// cellFormat is a cell's type, as the sheet spells it, and its style.
type cellFormat struct {
	kind  string
	style int
}

// readFormats gives the rows' cells their formats. It streams the sheet, since excelize's own readers of a type and a
// style fill each row up to its last cell, which a blank one can put in column 16,384.
func readFormats(archive *zip.Reader, file *excelize.File, read []sheetRow) (err error) {
	name, err := firstSheetPath(archive, file)
	if err != nil {
		return err
	}
	part, err := openPart(archive, name)
	if err != nil {
		return err
	}
	defer func() { err = errors.Join(err, part.Close()) }()
	decoder := xml.NewDecoder(part)
	decoder.CharsetReader = file.CharsetReader
	rows := make(map[int]*sheetRow, len(read))
	widest := 0
	for i := range read {
		read[i].formats = make([]cellFormat, len(read[i].cells))
		rows[read[i].number] = &read[i]
		widest = max(widest, len(read[i].cells))
	}
	columnStyles := make([]int, widest)
	var row, column, rowStyle int
	for {
		token, err := decoder.Token()
		if errors.Is(err, io.EOF) {
			return nil
		}
		if err != nil {
			return err
		}
		if end, ok := token.(xml.EndElement); ok && end.Name.Local == "sheetData" {
			return nil
		}
		start, ok := token.(xml.StartElement)
		if !ok {
			continue
		}
		switch start.Name.Local {
		case "col":
			for at := max(number(start, "min"), 1); at <= min(number(start, "max"), widest); at++ {
				columnStyles[at-1] = cmp.Or(columnStyles[at-1], number(start, "style"))
			}
		case "row":
			row, column, rowStyle = row+1, 0, number(start, "s")
			if at := number(start, "r"); at != 0 {
				row = at
			}
		case "c":
			column++
			if at := attribute(start, "r"); at != "" {
				if column, _, err = excelize.CellNameToCoordinates(at); err != nil {
					return err
				}
			}
			kept := rows[row]
			if kept == nil || column > len(kept.cells) || kept.cells[column-1] == "" {
				continue
			}
			kept.formats[column-1] = cellFormat{
				kind:  attribute(start, "t"),
				style: cmp.Or(number(start, "s"), rowStyle, columnStyles[column-1]),
			}
		}
	}
}

func attribute(element xml.StartElement, name string) string {
	for _, attr := range element.Attr {
		if attr.Name.Local == name {
			return attr.Value
		}
	}

	return ""
}

func number(element xml.StartElement, name string) int {
	value, _ := strconv.Atoi(attribute(element, name))
	return value
}

type relationships struct {
	Relationships []struct {
		ID     string `xml:"Id,attr"`
		Type   string `xml:"Type,attr"`
		Target string `xml:"Target,attr"`
	} `xml:"Relationship"`
}

func firstSheetPath(archive *zip.Reader, file *excelize.File) (string, error) {
	var links relationships
	if err := readPart(archive, file, "_rels/.rels", &links); err != nil {
		return "", err
	}
	book := ""
	for _, link := range links.Relationships {
		if book == "" && strings.HasSuffix(link.Type, "/officeDocument") {
			book = partPath("", link.Target)
		}
	}
	var sheets relationships
	if err := readPart(archive, file, path.Join(path.Dir(book), "_rels", path.Base(book)+".rels"), &sheets); err != nil {
		return "", err
	}
	for _, link := range sheets.Relationships {
		if link.ID == file.WorkBook.Sheets.Sheet[0].ID {
			return partPath(path.Dir(book), link.Target), nil
		}
	}

	return "", errors.New("the workbook links to no first sheet")
}

func partPath(base, target string) string {
	target = strings.ReplaceAll(target, "\\", "/")
	if !strings.HasPrefix(target, "/") {
		target = path.Join("/", base, target)
	}

	return strings.TrimPrefix(path.Clean(target), "/")
}

func readPart(archive *zip.Reader, file *excelize.File, name string, into any) (err error) {
	part, err := openPart(archive, name)
	if err != nil {
		return err
	}
	defer func() { err = errors.Join(err, part.Close()) }()
	decoder := xml.NewDecoder(part)
	decoder.CharsetReader = file.CharsetReader

	return decoder.Decode(into)
}

func openPart(archive *zip.Reader, name string) (io.ReadCloser, error) {
	for _, file := range archive.File {
		if strings.ReplaceAll(file.Name, "\\", "/") == name {
			return file.Open()
		}
	}

	return nil, errors.New("the workbook has no part " + name)
}
