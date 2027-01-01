package signature

import (
	"context"

	"halogenhq.dev/halogen/i18n"
)

// padProps is what the SignaturePad element receives as props, which
// resources/js/halogen/signature-pad.schema.json describes.
type padProps struct {
	Statement *i18n.Label `json:"statement"`
	reader
	Labels padLabels `json:"labels"`
}

// entryProps is what the SignatureEntry element receives as props, which
// resources/js/halogen/signature-entry.schema.json describes.
type entryProps struct {
	reader
	Labels entryLabels `json:"labels"`
}

// reader is how the panel writes dates for whoever reads it.
type reader struct {
	Locale   string `json:"locale"`
	TimeZone string `json:"timeZone"`
}

func readerOf(ctx context.Context) reader {
	return reader{Locale: i18n.FormattingLocale(ctx), TimeZone: i18n.Timezone(ctx).String()}
}

// entryLabels are words that encode in each request's language. The element
// fills :name and :date.
type entryLabels struct {
	None        i18n.Label `json:"none"`
	Picture     i18n.Label `json:"picture"`
	Signed      i18n.Label `json:"signed"`
	SignedTyped i18n.Label `json:"signedTyped"`
}

type padLabels struct {
	entryLabels
	Signer        i18n.Label `json:"signer"`
	Canvas        i18n.Label `json:"canvas"`
	Undo          i18n.Label `json:"undo"`
	Clear         i18n.Label `json:"clear"`
	UseName       i18n.Label `json:"useName"`
	Accept        i18n.Label `json:"accept"`
	Accepted      i18n.Label `json:"accepted"`
	SignAgain     i18n.Label `json:"signAgain"`
	Remove        i18n.Label `json:"remove"`
	Removed       i18n.Label `json:"removed"`
	Keep          i18n.Label `json:"keep"`
	NeedName      i18n.Label `json:"needName"`
	NeedSignature i18n.Label `json:"needSignature"`
	NameUsed      i18n.Label `json:"nameUsed"`
	Undone        i18n.Label `json:"undone"`
	Cleared       i18n.Label `json:"cleared"`
	Uploading     i18n.Label `json:"uploading"`
	Failed        i18n.Label `json:"failed"`
}

func shownLabels() entryLabels {
	return entryLabels{
		None:        i18n.LabelOf("Not signed"),
		Picture:     i18n.LabelOf("Signature of :name"),
		Signed:      i18n.LabelOf("Signed on :date"),
		SignedTyped: i18n.LabelOf("Signed with a typed name on :date"),
	}
}

func writtenLabels() padLabels {
	return padLabels{
		entryLabels:   shownLabels(),
		Signer:        i18n.LabelOf("Signer's name"),
		Canvas:        i18n.LabelOf("Sign here"),
		Undo:          i18n.LabelOf("Undo"),
		Clear:         i18n.LabelOf("Clear"),
		UseName:       i18n.LabelOf("Use the name as the signature"),
		Accept:        i18n.LabelOf("Accept"),
		Accepted:      i18n.LabelOf("Accepted. It's stored with the form."),
		SignAgain:     i18n.LabelOf("Sign again"),
		Remove:        i18n.LabelOf("Clear the signature"),
		Removed:       i18n.LabelOf("Saving the form clears the signature."),
		Keep:          i18n.LabelOf("Keep the signature"),
		NeedName:      i18n.LabelOf("Type the signer's name first."),
		NeedSignature: i18n.LabelOf("Sign in the box first, or use the name as the signature."),
		NameUsed:      i18n.LabelOf("The name is the signature."),
		Undone:        i18n.LabelOf("The last stroke is gone."),
		Cleared:       i18n.LabelOf("The box is empty."),
		Uploading:     i18n.LabelOf("Uploading the signature"),
		Failed:        i18n.LabelOf("The signature couldn't be uploaded."),
	}
}
