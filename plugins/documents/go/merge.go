package documents

import (
	"bytes"
	"context"
	"io"

	"github.com/pdfcpu/pdfcpu/pkg/api"
	"github.com/pdfcpu/pdfcpu/pkg/pdfcpu/model"
)

// merge joins files in their order. Each was made alone, so that no record's
// data reaches another's view.
func merge(ctx context.Context, files [][]byte) ([]byte, error) {
	if len(files) == 1 {
		return files[0], nil
	}
	readers := make([]io.ReadSeeker, len(files))
	for i, file := range files {
		resolved, err := resolveLinks(ctx, file)
		if err != nil {
			return nil, err
		}
		readers[i] = bytes.NewReader(resolved)
	}
	var merged bytes.Buffer
	if err := api.MergeRaw(ctx, readers, &merged, false, model.NewStatelessConfiguration()); err != nil {
		return nil, err
	}

	return merged.Bytes(), nil
}

// resolveLinks gives each link its target in place of the anchor's name, since
// two files may name the same anchor and the merged file keeps one of them.
func resolveLinks(ctx context.Context, file []byte) ([]byte, error) {
	source, err := api.ReadAndValidate(ctx, bytes.NewReader(file), model.NewStatelessConfiguration())
	if err != nil {
		return nil, err
	}
	catalog, err := source.Catalog()
	if err != nil {
		return nil, err
	}
	anchors, found := catalog.Find("Dests")
	if !found {
		return file, nil
	}
	targets, err := source.DereferenceDict(anchors)
	if err != nil {
		return nil, err
	}
	for number := 1; number <= source.PageCount; number++ {
		page, _, _, err := source.PageDict(ctx, number, false)
		if err != nil {
			return nil, err
		}
		annotations, err := source.DereferenceArray(page["Annots"])
		if err != nil {
			return nil, err
		}
		for _, annotation := range annotations {
			link, err := source.DereferenceDict(annotation)
			if err != nil {
				return nil, err
			}
			name := link.NameEntry("Dest")
			if name == nil {
				continue
			}
			if target, found := targets.Find(*name); found {
				link["Dest"] = target
			}
		}
	}
	catalog.Delete("Dests")
	var resolved bytes.Buffer
	if err := api.WriteContext(ctx, source, &resolved); err != nil {
		return nil, err
	}

	return resolved.Bytes(), nil
}
