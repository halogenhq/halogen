package action

import (
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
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
// no relationship entry and no count, aggregate or trend of related records.
func (d *Definition[M, I]) Content[C InfolistSchema](build func(p *M) C) *Definition[M, I] {
	d.content = func(probe *bind.Probe, p *M) (bind.Infolist, error) { return build(p).BindInfolist(probe) }

	return d
}

// InfolistSchema is what a modal's Content shows, an *entries.Infolist.
type InfolistSchema interface {
	infolistBinder
}

// Its own name keeps the binder's type out of the documentation.
type infolistBinder = bind.InfolistBinder

func (d *Definition[M, I]) bindContent(action *bind.Action) error {
	if d.content == nil {
		return nil
	}
	name := action.Schema.Name
	probe, p := bind.NewProbe[M]()
	content, err := bind.Declared(func() (bind.Infolist, error) { return d.content(probe, p) })
	if err != nil {
		return callsite.Within("the "+name+" action's content", err)
	}
	if err := content.ConditionProblem("the " + name + " action's content"); err != nil {
		return err
	}
	for _, entry := range content.Entries {
		if entry.Lazy != "" {
			return fmt.Errorf("the %s action's modal shows its content at once, so its %s entry is in no lazy section: remove the section's Lazy", name, entry.Name)
		}
		if entry.OpensFiles {
			return fmt.Errorf("the %s action's modal opens the files of its %s entry: open them on the View page", name, entry.Name)
		}
		if len(entry.Relations) > 0 {
			return fmt.Errorf("the %s action's content shows the record alone, but its %s entry reads the %s relationship: show a column of the record", name, entry.Name, entry.Relations[0].Name)
		}
		if entry.Aggregate != nil || entry.Trend != nil {
			return fmt.Errorf("the %s action's content shows the record alone, but its %s entry computes a value of related records: show a column of the record", name, entry.Name)
		}
	}
	action.Content = &content
	action.Schema.ModalContent = &content.Schema
	action.Schema.RecordModal = new(true)

	return nil
}
