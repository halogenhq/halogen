package halogentest

import (
	"testing"
)

const bannerSchema = `{
	"$schema": "https://json-schema.org/draft/2020-12/schema",
	"type": "object",
	"properties": {"status": {"type": "string"}},
	"required": ["status"],
	"additionalProperties": false
}`

func TestTheCustomPropsMatchTheirSchemaWhereverThePageRendersThem(t *testing.T) {
	panel := map[string]any{"renderHooks": []any{
		map[string]any{"hook": "bodyEnd", "component": "Banner", "props": map[string]any{"status": "draft"}},
		// A hook whose props each visit computes has none to check.
		map[string]any{"hook": "bodyEnd", "component": "Banner", "props": nil, "propsKey": "1"},
	}}
	resource := map[string]any{"form": map[string]any{"components": []any{
		map[string]any{"component": "Banner", "custom": "field", "name": "status", "props": map[string]any{"status": "ready"}},
	}}}

	AssertCustomProps(t, "Banner", []byte(bannerSchema), resource, panel)
}
