package action

import (
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
)

// Content shows the entries that build declares over the model's probe in
// the modal, above its fields, read-only, as a View page shows its
// infolist: a comment to approve, or a post to hand over.
//
//	d.Content(func(c *models.Comment) *entries.Infolist {
//		return entries.New(entries.NewTextEntry(&c.Body).HiddenLabel())
//	})
//
// Only a record action shows a record's content. The modal shows it at
// once, so it has no lazy section, and it reads the record alone, so it has
// no relationship entry.
func (d *Definition[M, I]) Content[C infolist](build func(p *M) C) *Definition[M, I] {
	d.content = func(probe *bind.Probe, p *M) (bind.Infolist, error) { return build(p).BindInfolist(probe) }

	return d
}

// infolist is the entries of a modal's content, which entries.New builds.
type infolist interface {
	BindInfolist(probe *bind.Probe) (bind.Infolist, error)
}

// bindContent binds the modal's content over a probe of the model into
// action, which the page fills with the states of its entries on the
// record as the modal opens.
func (d *Definition[M, I]) bindContent(action *bind.Action) error {
	if d.content == nil {
		return nil
	}
	name := action.Schema.Name
	probe, p := bind.NewProbe[M]()
	content, err := d.content(probe, p)
	if err != nil {
		return fmt.Errorf("the %s action's content: %w", name, err)
	}
	for _, entry := range content.Entries {
		if entry.Lazy != "" {
			return fmt.Errorf("the %s action's modal shows its content at once, so its %s entry is in no lazy section: remove the section's Lazy", name, entry.Name)
		}
		if len(entry.Relations) > 0 {
			return fmt.Errorf("the %s action's content shows the record alone, but its %s entry reads the %s relationship: show a column of the record", name, entry.Name, entry.Relations[0].Name)
		}
	}
	action.Content = &content
	action.Schema.ModalContent = &content.Schema
	action.Schema.HasRecordModal = new(true)

	return nil
}
