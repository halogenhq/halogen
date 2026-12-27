package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/queue"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/schema"
)

const (
	answerTokens = 1_500
	// Within the 90 seconds after which a queue of Laravel's hands a job out again.
	answerTimeout = 85 * time.Second
	// Before the job's own, so that it still says that the answer failed.
	answerStepTimeout = 80 * time.Second
)

func (p *panel) mayAsk(r *web.Request, discussed *discussionContext) bool {
	return discussed.canPost && discussed.reads(r, p) != nil && p.assistantServes(r) == nil
}

// admitQuestion refuses a question that has to wait, for another's answer or by the user's limits. One that waits for a
// running answer takes nothing of the limits.
func (p *panel) admitQuestion(r *web.Request, discussed *discussionContext) (*web.Response, error) {
	if err := p.refuseWhileAnswering(r, discussed); err != nil {
		return nil, err
	}
	over, err := p.countQuestion(r)
	if err != nil || over == nil {
		return nil, err
	}

	return over.on(web.JSON(map[string]string{"message": p.trans(r, over.words, nil)}).WithStatus(http.StatusTooManyRequests)), nil
}

func (p *panel) refuseWhileAnswering(ctx context.Context, discussed *discussionContext) error {
	answering, err := p.discussions.store.IsAnswering(ctx, discussed.ref(p.rowsPath()))
	if err == nil && answering {
		err = web.Errorf(http.StatusConflict, "%s", p.trans(ctx, "discussions.assistant.busy", nil))
	}

	return err
}

// asking holds the record while write starts an answer, so that two questions at once start one.
func (p *panel) asking(ctx context.Context, discussed *discussionContext, write func(ctx context.Context) error) error {
	return db.Transaction(ctx, func(ctx context.Context) error {
		resource := discussed.resource
		if _, err := resource.scoped(ctx).LockForUpdate().FromRouteBy(ctx, discussed.key, resource.resolved.keyColumn); err != nil {
			return err
		}
		if err := p.refuseWhileAnswering(ctx, discussed); err != nil {
			return err
		}

		return write(ctx)
	})
}

func (p *panel) postQuestion(ctx context.Context, discussed *discussionContext, message discussions.Message) (id, answer string, err error) {
	store := p.discussions.store
	err = p.asking(ctx, discussed, func(ctx context.Context) error {
		if id, err = store.Post(ctx, message); err != nil {
			return err
		}
		thread := message.Parent
		if thread == "" {
			thread = id
		}
		answer, err = store.StartAnswer(ctx, discussions.Answer{Asker: message.Author, Context: message.Context, Question: id, Thread: thread})

		return err
	})

	return id, answer, err
}

// askAgain has the assistant answer again a question of the user's that it failed to answer.
func (p *panel) askAgain(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	if !p.mayAsk(r, discussed) {
		return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
	}
	user := p.users.Current(r)
	asker, id := user.AuthIdentifier(), r.PathValue("message")
	if _, err := p.failedAnswer(r, discussed, id, asker); err != nil {
		return web.Fail(err)
	}
	if err := p.throttleDiscussion(r, user, discussed); err != nil {
		return web.Fail(err)
	}
	if refused, err := p.admitQuestion(r, discussed); err != nil {
		return web.Fail(err)
	} else if refused != nil {
		return refused
	}
	store, ref := p.discussions.store, discussed.ref(p.rowsPath())
	answer := ""
	err = p.asking(r, discussed, func(ctx context.Context) error {
		failed, err := p.failedAnswer(ctx, discussed, id, asker)
		if err != nil {
			return err
		}
		question, err := store.find(ctx, ref, failed.answer.question)
		if err != nil {
			return err
		}
		if question == nil || question.deletedAt != nil {
			return web.Errorf(http.StatusUnprocessableEntity, "%s", p.trans(ctx, "discussions.reply_gone", nil))
		}
		if err := store.ForgetMessage(ctx, id); err != nil {
			return err
		}
		thread := question.parent
		if thread == "" {
			thread = question.id
		}
		answer, err = store.StartAnswer(ctx, discussions.Answer{Asker: asker, Context: ref, Question: question.id, Thread: thread})

		return err
	})
	if err != nil {
		return web.Fail(err)
	}
	p.announceMessage(r, discussed, answer)
	if err := p.dispatchAnswer(r, discussed, answer); err != nil {
		return web.Fail(err)
	}
	posted, err := p.posted(r, discussed, answer, asker, nil, nil)
	if err != nil {
		return web.Fail(err)
	}

	return noStore(web.Created(posted))
}

// failedAnswer is the answer id, which failed and which its asker alone has.
func (p *panel) failedAnswer(ctx context.Context, discussed *discussionContext, id, asker string) (*storedMessage, error) {
	stored, err := p.discussions.store.find(ctx, discussed.ref(p.rowsPath()), id)
	if err != nil {
		return nil, err
	}
	if stored == nil || stored.answer == nil || stored.answer.status != schema.DiscussionAnswerStatusFailed || !isAuthor(stored, asker) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return stored, nil
}

func (p *panel) dispatchAnswer(ctx context.Context, discussed *discussionContext, answer string) error {
	_, err := queue.Dispatch(ctx, p.jobs.answerDiscussion(auth.ID(ctx), askedQuestion{
		Panel: p.id, ContextType: discussed.contextType, ContextKey: discussed.key, Tenant: discussed.tenant, Channel: discussed.channel, Answer: answer,
		Locale: i18n.Locale(ctx), Timezone: i18n.Timezone(ctx).String(), FormattingLocale: i18n.FormattingLocale(ctx),
	}))

	return err
}

// askedQuestion is what the queue keeps of a question, whose job reads the rest again under the access that the asker
// has then.
type askedQuestion struct {
	Panel            string `json:"panel"`
	ContextType      string `json:"contextType"`
	ContextKey       string `json:"contextKey"`
	Tenant           string `json:"tenant,omitzero"`
	Channel          string `json:"channel,omitzero"`
	Answer           string `json:"answer"`
	Locale           string `json:"locale"`
	Timezone         string `json:"timezone"`
	FormattingLocale string `json:"formattingLocale"`
}

// AnswerDiscussion is the job that has the assistant answer a question in a
// discussion, for as long as the user who asked may still ask there. It runs
// once, since a second try would pay the provider again.
type AnswerDiscussion[U auth.Authenticatable] struct {
	// User is the key of the user who asked.
	User     string
	question askedQuestion
}

type queuedAnswer struct {
	User     string        `json:"user"`
	Question askedQuestion `json:"question"`
}

// Record returns the slug of the resource and the key of the record that the
// discussion is of.
func (j AnswerDiscussion[U]) Record() (resource, key string) {
	return j.question.ContextType, j.question.ContextKey
}

// MarshalJSON writes the job as the queue keeps it.
func (j AnswerDiscussion[U]) MarshalJSON() ([]byte, error) {
	return json.Marshal(queuedAnswer{User: j.User, Question: j.question})
}

// UnmarshalJSON reads the job as the queue kept it.
func (j *AnswerDiscussion[U]) UnmarshalJSON(data []byte) error {
	var queued queuedAnswer
	if err := json.Unmarshal(data, &queued); err != nil {
		return err
	}
	j.User, j.question = queued.User, queued.Question

	return nil
}

// JobName names the job by the panel's user type.
func (AnswerDiscussion[U]) JobName() string {
	return jobName[U]("halogen.discussions.answer")
}

// JobOptions gives the job one try of 85 seconds.
func (AnswerDiscussion[U]) JobOptions() queue.Options {
	return queue.Options{Tries: 1, Timeout: answerTimeout}
}

// Handle has the assistant answer.
func (j AnswerDiscussion[U]) Handle(ctx context.Context) error {
	p, err := panelFor(ctx, j.question.Panel, reflect.TypeFor[U]())
	if err != nil {
		return err
	}
	if p.discussions.store == nil {
		return fmt.Errorf("halogen: the %s panel has no discussions to answer in: add Discussions to the panel", p.id)
	}
	if err := p.answerQuestion(ctx, j.User, j.question); err != nil {
		// A provider's error has a status of its own.
		if _, ok := errors.AsType[*providerFailure](err); ok || !isPermanent(err) {
			laravel.Report(ctx, err)
		}

		return p.failQuestion(context.WithoutCancel(ctx), j.question)
	}

	return nil
}

// Failed marks the answer failed where the worker ended the job, which had
// no chance to.
func (j AnswerDiscussion[U]) Failed(ctx context.Context, _ error) error {
	p, err := panelFor(ctx, j.question.Panel, reflect.TypeFor[U]())
	if err != nil || p.discussions.store == nil {
		return err
	}

	return p.failQuestion(ctx, j.question)
}

func (p *panel) failQuestion(ctx context.Context, question askedQuestion) error {
	failed, err := p.discussions.store.FailAnswer(ctx, question.Answer)
	if err == nil && failed {
		p.announceOn(ctx, question.Channel, question.Answer)
	}

	return err
}

func (p *panel) answerQuestion(ctx context.Context, asker string, question askedQuestion) error {
	r, user, discussed, err := p.asAsker(ctx, asker, question)
	if err != nil {
		return err
	}
	text, read, err := p.askModel(r, user, discussed, question)
	if err != nil || text == "" {
		return err
	}
	// The asker may have lost their access while the model wrote.
	if r, user, discussed, err = p.asAsker(ctx, asker, question); err != nil {
		return err
	}
	completed, err := p.discussions.store.CompleteAnswer(r, question.Answer, text, read)
	if err != nil || !completed {
		return err
	}
	p.announceOn(r, question.Channel, question.Answer)
	// The answer stands whatever comes of its notification.
	if err := p.queueDiscussionNotice(r, p.trans(r, "assistant.title", nil), discussed, []auth.Authenticatable{user}, DiscussionReasonReply, text); err != nil {
		laravel.Report(r, err)
	}

	return nil
}

// asAsker is the discussion as the user who asked reaches it, on a request of theirs in their language and tenant, or a
// denial.
func (p *panel) asAsker(ctx context.Context, asker string, question askedQuestion) (*web.Request, auth.Authenticatable, *discussionContext, error) {
	denied := auth.DenyAsNotFound()
	users, err := p.discussions.store.users(ctx, []string{asker})
	if err != nil {
		return nil, nil, nil, err
	}
	if len(users) == 0 {
		return nil, nil, nil, denied
	}
	_, r, err := restoreRequest(ctx, origin{Panel: p.id, Locale: question.Locale, Timezone: question.Timezone, FormattingLocale: question.FormattingLocale}, users[0])
	if err != nil {
		return nil, nil, nil, err
	}
	entered, discussed, err := p.enterDiscussion(r, users[0], question.ContextType, question.ContextKey, question.Tenant)
	if err != nil {
		return nil, nil, nil, err
	}
	r = r.WithContext(entered)
	if discussed == nil || !p.mayAsk(r, discussed) {
		return nil, nil, nil, denied
	}

	return r, users[0], discussed, nil
}

// askModel returns no words where nobody waits for the answer any more.
func (p *panel) askModel(r *web.Request, asker auth.Authenticatable, discussed *discussionContext, question askedQuestion) (string, schema.DiscussionAnswerRead, error) {
	var nothing schema.DiscussionAnswerRead
	store, ref := p.discussions.store, discussed.ref(p.rowsPath())
	answer, err := store.find(r, ref, question.Answer)
	if err != nil {
		return "", nothing, err
	}
	if answer == nil || answer.answer == nil || answer.answer.status != schema.DiscussionAnswerStatusRunning {
		return "", nothing, nil
	}
	asked, err := store.find(r, ref, answer.answer.question)
	if err != nil {
		return "", nothing, err
	}
	if asked == nil || asked.deletedAt != nil {
		if err := store.ForgetMessage(r, answer.id); err != nil {
			return "", nothing, err
		}
		p.announceOn(r, question.Channel, answer.id)

		return "", nothing, nil
	}
	if err := p.withinBudget(r); err != nil {
		return "", nothing, err
	}
	prompt, err := p.discussionPrompt(r, asker, discussed, answer, asked)
	if err != nil {
		return "", nothing, err
	}
	text, err := prompt.Text()
	if err != nil {
		return "", nothing, err
	}
	said, err := p.answerStep(r, assistant.StepRequest{
		Instructions: discussion.Instructions(p.ai.assistant.Instructions),
		Messages:     []assistant.Message{{Role: assistant.RoleUser, Content: []assistant.ContentPart{assistant.TextPart{Text: text}}}},
		MaxTokens:    answerTokens,
	})
	if err != nil {
		return "", nothing, err
	}
	words := strings.TrimSpace(said.Text)
	if words == "" {
		return "", nothing, errors.New("halogen: the AI provider answered a discussion with no words")
	}
	if said.FinishReason == assistant.FinishReasonLength {
		words += "…"
	}
	fields := make([]string, len(prompt.Fields))
	for i, field := range prompt.Fields {
		fields[i] = field.Label
	}

	// With the question.
	return words, schema.DiscussionAnswerRead{Fields: fields, Messages: int64(prompt.Read()) + 1}, nil
}

func (p *panel) discussionPrompt(ctx context.Context, asker auth.Authenticatable, discussed *discussionContext, answer, asked *storedMessage) (discussion.Prompt, error) {
	name, err := p.discussionUser(ctx, asker)
	if err != nil {
		return discussion.Prompt{}, err
	}
	fields, err := discussed.resource.discussionValues(ctx, p, discussed.record)
	if err != nil {
		return discussion.Prompt{}, err
	}
	prompt := discussion.Prompt{Question: asked.body, Asker: name.Name, Locale: i18n.Locale(ctx), Today: date.Now(ctx).UTC().Format(time.DateOnly), Fields: fields}
	before := answer.id
	for len(prompt.Messages) <= discussion.PromptMessages {
		page, err := p.discussions.store.page(ctx, discussed.ref(p.rowsPath()), before, discussion.PromptMessages+2)
		if err != nil || len(page) == 0 {
			return prompt, err
		}
		before = page[len(page)-1].id
		for i := range page {
			if page[i].id == asked.id || page[i].deletedAt != nil || page[i].isUnfinished() {
				continue
			}
			said := discussion.Said{Text: page[i].body}
			switch {
			case page[i].answer != nil:
				said.Author = new("Assistant")
			case page[i].author != nil:
				author, err := p.discussionUser(ctx, page[i].author)
				if err != nil {
					return prompt, err
				}
				said.Author = &author.Name
			}
			prompt.Messages = append(prompt.Messages, said)
		}
	}
	prompt.Messages = slices.Clip(prompt.Messages[:discussion.PromptMessages+1])

	return prompt, nil
}

// answerStep calls the model once, and counts what it took of the asker's day, cut or whole.
func (p *panel) answerStep(r *web.Request, request assistant.StepRequest) (response assistant.StepResponse, err error) {
	provider, err := p.providerFor(r)
	if err != nil {
		return response, err
	}
	ctx, cancel := context.WithTimeout(r, answerStepTimeout)
	defer cancel()
	reached, finished, written := false, false, int64(0)
	var used assistant.Usage
	defer func() {
		if reached && !finished {
			used = usageOfCut(request, written, used)
		}
		if tokens := used.InputTokens + used.OutputTokens; tokens > 0 {
			err = errors.Join(err, p.ai.conversations.Spend(context.WithoutCancel(ctx), auth.ID(r), tokens))
		}
	}()
	for event, err := range provider.StreamStep(ctx, request) {
		if err != nil {
			return response, &providerFailure{err}
		}
		_, waits := event.(assistant.Wait)
		reached = reached || !waits
		switch event := event.(type) {
		case assistant.TextDelta:
			written += int64(len(event.Delta))
		case assistant.Usage:
			used = event
		case assistant.StepResponse:
			response, used, finished = event, event.Usage, true
		}
	}
	if !finished {
		return response, errors.New("halogen: the AI provider ended an answer in a discussion before its end")
	}

	return response, nil
}
