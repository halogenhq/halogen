package medialibrary

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// text is a key of the plugin's catalog: a word of the MediaUpload element,
// under the key of its labels prop, or of the Media page and the field's
// errors.
type text string

const (
	textDrop                  text = "drop"
	textDropOne               text = "dropOne"
	textMaxSize               text = "maxSize"
	textRename                text = "rename"
	textUploading             text = "uploading"
	textRemove                text = "remove"
	textMoveUp                text = "moveUp"
	textMoveDown              text = "moveDown"
	textCrop                  text = "crop"
	textCropped               text = "cropped"
	textCropHelp              text = "cropHelp"
	textCropLeft              text = "cropLeft"
	textCropTop               text = "cropTop"
	textCropWidth             text = "cropWidth"
	textCropHeight            text = "cropHeight"
	textCropApply             text = "cropApply"
	textCropRemove            text = "cropRemove"
	textCropCancel            text = "cropCancel"
	textCropLoading           text = "cropLoading"
	textCropFailed            text = "cropFailed"
	textTooLarge              text = "tooLarge"
	textWrongType             text = "wrongType"
	textTooMany               text = "tooMany"
	textFailed                text = "failed"
	textUploaded              text = "uploaded"
	textRemoved               text = "removed"
	textMoved                 text = "moved"
	textModelLabel            text = "modelLabel"
	textPluralModelLabel      text = "pluralModelLabel"
	textNavigationLabel       text = "navigationLabel"
	textName                  text = "name"
	textOwner                 text = "owner"
	textCollection            text = "collection"
	textType                  text = "type"
	textSize                  text = "size"
	textConversions           text = "conversions"
	textAdded                 text = "added"
	textNoConversions         text = "noConversions"
	textKilobytes             text = "kilobytes"
	textEmptyHeading          text = "emptyHeading"
	textEmptyDescription      text = "emptyDescription"
	textKindImage             text = "kindImage"
	textKindVideo             text = "kindVideo"
	textKindAudio             text = "kindAudio"
	textKindDocument          text = "kindDocument"
	textKindOther             text = "kindOther"
	textDownload              text = "download"
	textRenameMedia           text = "renameMedia"
	textRenamed               text = "renamed"
	textRegenerate            text = "regenerate"
	textRegenerateDescription text = "regenerateDescription"
	textRegenerating          text = "regenerating"
	textCantView              text = "cantView"
	textCantManage            text = "cantManage"
	textNotThisRecords        text = "notThisRecords"
	textNoUpload              text = "noUpload"
	textHoldsAtMostOne        text = "holdsAtMostOne"
	textHoldsAtMost           text = "holdsAtMost"
	textNameMissing           text = "nameMissing"
	textNameTooLong           text = "nameTooLong"
	textCropEmpty             text = "cropEmpty"
	textInvalidName           text = "invalidName"
	textTooLargeForLibrary    text = "tooLargeForLibrary"
)

//go:embed lang/en.json
var english []byte

//go:embed lang/vi.json
var vietnamese []byte

// Catalog is the plugin's catalog, in English and Vietnamese, which Register
// adds to the panel. An application rewords it, or gives it another locale,
// with the panel's CatalogTranslations(Catalog, locale, json).
var Catalog = i18n.NewCatalog("media-library",
	textDrop, textDropOne, textMaxSize, textRename, textUploading, textRemove, textMoveUp, textMoveDown,
	textCrop, textCropped, textCropHelp, textCropLeft, textCropTop, textCropWidth, textCropHeight,
	textCropApply, textCropRemove, textCropCancel, textCropLoading, textCropFailed, textTooLarge, textWrongType,
	textTooMany, textFailed, textUploaded, textRemoved, textMoved, textModelLabel, textPluralModelLabel,
	textNavigationLabel, textName, textOwner, textCollection, textType, textSize, textConversions, textAdded,
	textNoConversions, textKilobytes, textEmptyHeading, textEmptyDescription, textKindImage, textKindVideo,
	textKindAudio, textKindDocument, textKindOther, textDownload, textRenameMedia, textRenamed, textRegenerate,
	textRegenerateDescription, textRegenerating, textCantView, textCantManage, textNotThisRecords, textNoUpload,
	textHoldsAtMostOne, textHoldsAtMost, textNameMissing, textNameTooLong, textCropEmpty, textInvalidName,
	textTooLargeForLibrary,
).Messages("en", english).Messages("vi", vietnamese)
