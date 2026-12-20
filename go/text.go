package tags

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// text is a key of what the plugin says, in lang/en.json, which ui copies
// into both languages' packages.
type text string

const (
	textTag                 text = "tag"
	textTags                text = "tags"
	textTypeTag             text = "type_tag"
	textTypeTags            text = "type_tags"
	textNameColumn          text = "columns.name"
	textRecordsColumn       text = "columns.records"
	textRemove              text = "field.remove"
	textCreate              text = "field.create"
	textEmpty               text = "field.empty"
	textUnknownTag          text = "field.unknown"
	textUnnamedTag          text = "field.unnamed"
	textExistingTags        text = "field.existing"
	textRename              text = "rename.label"
	textRenameHeading       text = "rename.heading"
	textRenameDescription   text = "rename.description"
	textNames               text = "rename.names"
	textLanguage            text = "rename.language"
	textLanguagePlaceholder text = "rename.language_placeholder"
	textName                text = "rename.name"
	textNotALanguage        text = "rename.not_a_language"
	textNameTaken           text = "rename.taken"
	textRenamed             text = "rename.renamed"
	textCantManage          text = "denied.manage"
	textCantWrite           text = "denied.write"
)

//go:embed lang/en.json
var english []byte

//go:embed lang/vi.json
var vietnamese []byte

// Catalog is what the plugin says, in English. An application gives it the
// messages of its panel's other locales with the panel's CatalogTranslations.
var Catalog = i18n.NewCatalog("tags",
	textTag, textTags, textTypeTag, textTypeTags, textNameColumn, textRecordsColumn, textRemove, textCreate,
	textEmpty, textUnknownTag, textUnnamedTag, textExistingTags, textRename, textRenameHeading,
	textRenameDescription, textNames, textLanguage, textLanguagePlaceholder, textName, textNotALanguage,
	textNameTaken, textRenamed, textCantManage, textCantWrite,
).Messages("en", english).Messages("vi", vietnamese)
