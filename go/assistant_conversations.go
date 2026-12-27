package halogen

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/providers"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// The conversations of a page of GET assistant/conversations.
const conversationsPerPage = 20

// assistantServes refuses with a 404 a user whom the assistant doesn't serve:
// one that its VisibleFor refuses, one whom an admin acts as, so that nobody
// reads a colleague's conversations, and every user of a panel that no
// provider serves.
func (p *panel) assistantServes(r *web.Request) error {
	settings := p.ai.assistant
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	if settings == nil || p.ai.conversations == nil || settings.Provider == nil && p.ai.provider == nil && providers.Fake(r) == nil {
		return notFound
	}
	if accountflows.IsImpersonated(r) {
		return notFound
	}
	if settings.VisibleFor != nil {
		if err := settings.VisibleFor.Check(r); err != nil {
			if web.StatusOf(err) >= 500 {
				r.Report(err)
			}
			return notFound
		}
	}

	return nil
}

// conversationPlace is where the request's conversations and screens are:
// the panel's path after its domain, since two panels on two hosts may share
// a path, and the tenant's key under tenants.
func (p *panel) conversationPlace(r *web.Request) string {
	return viewScope(r, p.channelPath())
}

func (p *panel) indexConversations(r *web.Request) *web.Response {
	if err := p.assistantServes(r); err != nil {
		return web.Fail(err)
	}
	found, next, err := p.ai.conversations.List(r, auth.ID(r), p.conversationPlace(r), r.URL.Query().Get("cursor"), conversationsPerPage)
	if err != nil {
		return web.Fail(err)
	}
	page := schema.ConversationPage{Data: make([]schema.Conversation, len(found))}
	for i, conversation := range found {
		page.Data[i] = conversationOf(conversation)
	}
	if next != "" {
		page.NextCursor = &next
	}

	return web.JSON(page)
}

// ownConversation is the conversation that the request names, the user's in
// the request's place, or a 404.
func (p *panel) ownConversation(r *web.Request) (assistant.Conversation, error) {
	if err := p.assistantServes(r); err != nil {
		return assistant.Conversation{}, err
	}
	conversation, found, err := p.ai.conversations.Find(r, auth.ID(r), p.conversationPlace(r), r.PathValue("conversation"))
	if err == nil && !found {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}

	return conversation, err
}

func (p *panel) showConversation(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	stored, err := p.ai.conversations.Messages(r, conversation.ID, shownMessages)
	if err != nil {
		return web.Fail(err)
	}
	shown := schema.ConversationMessages{Conversation: conversationOf(conversation), Messages: make([]schema.ConversationMessage, len(stored))}
	var undone map[string]schema.UndoneRun
	for i, message := range stored {
		if shown.Messages[i], err = messageOf(conversation.ID, message); err != nil {
			return web.Fail(err)
		}
		if message.Role == string(schema.MessageRoleUser) {
			asked, err := stepsOf(message)
			if err != nil {
				return web.Fail(err)
			}
			undone = asked.Undone
			continue
		}
		settleUndos(shown.Messages[i].Parts, undone, date.Now(r))
	}

	return web.JSON(shown)
}

type renamedConversation struct {
	Title string `json:"title"`
}

func (p *panel) updateConversation(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	var input renamedConversation
	if err := r.ValidateInto(&input, validate.Worded(rule.Field(&input.Title, rule.Required, rule.Max(255)))...); err != nil {
		return web.Fail(err)
	}
	// Required refuses a title of spaces alone.
	title := strings.TrimSpace(input.Title)
	if _, err := p.ai.conversations.Rename(r, auth.ID(r), p.conversationPlace(r), conversation.ID, title); err != nil {
		return web.Fail(err)
	}
	conversation.Title = title

	return web.JSON(conversationOf(conversation))
}

func (p *panel) destroyConversation(r *web.Request) *web.Response {
	conversation, err := p.ownConversation(r)
	if err != nil {
		return web.Fail(err)
	}
	if _, err := p.ai.conversations.Delete(r, auth.ID(r), p.conversationPlace(r), conversation.ID); err != nil {
		return web.Fail(err)
	}

	return web.NoContent()
}

func conversationOf(conversation assistant.Conversation) schema.Conversation {
	return schema.Conversation{
		ID: conversation.ID, Title: conversation.Title, Status: schema.MessageStatus(conversation.Status),
		LastMessageAt: conversation.LastMessageAt.UTC().Format(time.RFC3339),
	}
}

func messageOf(conversation string, stored assistant.StoredMessage) (schema.ConversationMessage, error) {
	message := schema.ConversationMessage{
		ID: stored.ID, Role: schema.MessageRole(stored.Role), Parts: []schema.ConversationPart{},
		Metadata: schema.ConversationMessageMetadata{ConversationID: conversation, CreatedAt: stored.CreatedAt.UTC().Format(time.RFC3339)},
	}
	if stored.Role == string(schema.MessageRoleAssistant) {
		message.Metadata.Status = schema.MessageStatus(stored.Status)
	} else {
		steps, err := stepsOf(stored)
		if err != nil {
			return message, err
		}
		message.Metadata.Shared = steps.Labels
	}
	if len(stored.Parts) > 0 {
		if err := json.Unmarshal(stored.Parts, &message.Parts); err != nil {
			return message, err
		}
	}

	return message, nil
}

// pruneConversations deletes the conversations past the assistant's
// retention.
func (p *panel) pruneConversations(ctx context.Context) error {
	if p.ai.assistant == nil || p.ai.conversations == nil {
		return nil
	}
	if _, err := p.ai.conversations.Prune(ctx, p.channelPath(), p.tenancy != nil, p.nestedPlaces(ctx), date.Now(ctx).Add(-p.ai.assistant.Retention)); err != nil {
		return err
	}

	// A day's budget reads a day at most, in any time zone.
	return p.ai.conversations.PruneSpent(ctx, date.Now(ctx).Add(-48*time.Hour))
}

// nestedPlaces are the places of the application's panels at a path under the panel's, as /admin/desk is under
// /admin, which keep their users' rows apart from its tenants'.
func (p *panel) nestedPlaces(ctx context.Context) []string {
	under := p.channelPath() + "/"
	var nested []string
	for _, other := range registry.From(ctx).All() {
		if registered, ok := other.(*panel); ok && strings.HasPrefix(registered.channelPath(), under) {
			nested = append(nested, registered.channelPath())
		}
	}

	return nested
}
