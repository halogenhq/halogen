// Package drafts merges the updates of a panel's collaborative documents
// into their stored drafts, and settles in them the attachments that a save
// of their record stored.
package drafts

import (
	"context"
	"fmt"
	"net/http"

	"github.com/reearth/ygo/crdt"
	"go.laravel.com"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/internal/upload"
)

const (
	// mergeAttempts is how many times an update is merged again into a
	// draft that another update changed meanwhile.
	mergeAttempts = 5
	// fragment is the fragment of the Yjs document that the editor binds,
	// as TipTap's Collaboration names it.
	fragment = "default"
)

// Store is the drafts as a merge reads and replaces them, which the panel's
// CollaborationDraftStore is.
type Store interface {
	Find(ctx context.Context, document collaboration.Document) (*collaboration.Draft, error)
	Replace(ctx context.Context, document collaboration.Document, version int64, state []byte) (bool, error)
}

// Settle puts the attachments that a save of the record of the resource
// slug, in the panel at panel, stored in its collaborative fields' drafts,
// and deletes the uploads that the tokens stood for once their draft holds
// the paths. It returns the update of each draft that it settled, by its
// document. A draft that can't be settled is reported, and its uploads stay
// with it. Without a store, it only deletes the uploads.
func Settle(ctx context.Context, store Store, panel, slug string, attached *upload.Attached) map[collaboration.Document][]byte {
	unsettled := map[string]bool{}
	settled := map[collaboration.Document][]byte{}
	if store != nil && attached.Key != "" {
		for field, attachments := range attached.Documents {
			document := collaboration.Document{Panel: panel, Resource: slug, Key: attached.Key, Field: field}
			update, err := settle(ctx, store, document, attachments)
			switch {
			case err != nil:
				laravel.Report(ctx, err)
				for token := range attachments {
					unsettled[token] = true
				}
			case update != nil:
				settled[document] = update
			}
		}
	}
	for token, waiting := range attached.Waiting {
		if !unsettled[token] {
			upload.DeleteAll(ctx, []upload.File{waiting})
		}
	}

	return settled
}

// Merge merges update into the document's draft, again over a draft
// that another update changed since it was read, and reports whether the
// draft took it: not when it is gone, as a prune leaves it.
func Merge(ctx context.Context, store Store, document collaboration.Document, update []byte) (bool, error) {
	for range mergeAttempts {
		draft, err := store.Find(ctx, document)
		if err != nil || draft == nil {
			return false, err
		}
		merged, err := crdt.MergeUpdatesV1(draft.State, update)
		if err != nil {
			return false, InvalidUpdate()
		}
		replaced, err := store.Replace(ctx, document, draft.Version, merged)
		if err != nil || replaced {
			return replaced, err
		}
	}

	return false, changedMeanwhile(document)
}

// changedMeanwhile is the error of a draft that kept changing under its
// merges.
func changedMeanwhile(document collaboration.Document) error {
	return fmt.Errorf("halogen: the draft of %s of the record %s changed under %d merges in a row", document.Field, document.Key, mergeAttempts)
}

// InvalidUpdate is the error of bytes that aren't one of Yjs's updates.
func InvalidUpdate() error {
	return web.Errorf(http.StatusUnprocessableEntity, "The update isn't a Yjs update.")
}

// settle puts attachments in the document's draft, again over a draft
// that another update changed since it was read, and returns the update that
// did it: none when the draft is gone or holds none of their tokens.
func settle(ctx context.Context, store Store, document collaboration.Document, attachments map[string]upload.Attachment) ([]byte, error) {
	for range mergeAttempts {
		draft, err := store.Find(ctx, document)
		if err != nil || draft == nil {
			return nil, err
		}
		update, err := settledImages(draft.State, attachments)
		if err != nil || update == nil {
			return nil, err
		}
		merged, err := crdt.MergeUpdatesV1(draft.State, update)
		if err != nil {
			return nil, err
		}
		replaced, err := store.Replace(ctx, document, draft.Version, merged)
		if err != nil {
			return nil, err
		}
		if replaced {
			return update, nil
		}
	}

	return nil, changedMeanwhile(document)
}

// settledImages returns the update that makes each image of the document
// state whose id is the token of one of attachments hold the attachment's
// path in its id, and its URL in its src, or no src without one: none when
// no image holds one of the tokens.
func settledImages(state []byte, attachments map[string]upload.Attachment) ([]byte, error) {
	doc := crdt.New()
	if err := crdt.ApplyUpdateV1(doc, state, nil); err != nil {
		return nil, err
	}
	before := doc.StateVector()
	settled := false
	doc.Transact(func(txn *crdt.Transaction) {
		for _, image := range images(txn.GetXmlFragment(fragment)) {
			token, _ := image.GetAttributeValue("id")
			text, ok := token.(string)
			if !ok {
				continue
			}
			stored, ok := attachments[text]
			if !ok {
				continue
			}
			settled = true
			image.SetAttribute(txn, "id", stored.Path)
			if stored.URL != "" {
				image.SetAttribute(txn, "src", stored.URL)
			} else {
				image.DeleteAttribute(txn, "src")
			}
		}
	})
	if !settled {
		return nil, nil
	}

	return crdt.EncodeStateAsUpdateV1(doc, before), nil
}

// images returns the images of fragment at any depth, in document order.
func images(fragment *crdt.YXmlFragment) []*crdt.YXmlElement {
	var found []*crdt.YXmlElement
	for _, node := range fragment.Children() {
		element, ok := node.(*crdt.YXmlElement)
		if !ok {
			continue
		}
		if element.NodeName == "image" {
			found = append(found, element)
		}
		found = append(found, images(&element.YXmlFragment)...)
	}

	return found
}
