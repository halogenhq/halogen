package posts

// A post's article, which its writer and its editor write together during
// review: their edits meet in a draft that changes no post until one of
// them saves, only those who may edit the post join it, a long feature's
// draft keeps its whole history on every engine, an image that one of them
// attaches is the other's to save too and settles in the draft once saved, a
// ready post's frozen article has no draft to join, and a draft that nobody
// touched for a month goes with the schedule's halogen:prune.

import (
	"context"
	"encoding/base64"
	"fmt"
	"net/url"
	"reflect"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/reearth/ygo/crdt"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/db"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// draftCount returns how many collaborative drafts the database holds.
func draftCount(t *testing.T, ctx context.Context) int {
	t.Helper()
	count, err := db.Table("halogen_collaboration_drafts").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return count
}

// started returns the document as the first browser starts it from text,
// and that update.
func started(text string) (*crdt.Doc, []byte) {
	doc := crdt.New()
	doc.Transact(func(txn *crdt.Transaction) { txn.GetText("default").Insert(txn, 0, text, nil) })

	return doc, crdt.EncodeStateAsUpdateV1(doc, nil)
}

// loaded returns the draft of post's article as a browser of user that joins
// it loads it.
func loaded(t *testing.T, browser *webtest.Client, post models.Post) *crdt.Doc {
	t.Helper()
	state := halogentest.ReadDraft(t, halogentest.CollaborationDraft(browser, pageOf(post), "content"))
	if state == nil {
		t.Fatal("the article has no draft")
	}
	doc := crdt.New()
	if err := crdt.ApplyUpdateV1(doc, state, nil); err != nil {
		t.Fatal(err)
	}

	return doc
}

// illustrated returns the article as the editor writes it, with an image
// whose id is image, shown from this browser's preview: that update.
func illustrated(image string) []byte {
	doc := crdt.New()
	doc.Transact(func(txn *crdt.Transaction) {
		article := txn.GetXmlFragment("default")
		paragraph := crdt.NewYXmlElement("paragraph")
		article.InsertElement(txn, 0, paragraph)
		text := crdt.NewYXmlText()
		paragraph.InsertText(txn, 0, text)
		text.Insert(txn, 0, "Begin small.", nil)
		figure := crdt.NewYXmlElement("image")
		article.InsertElement(txn, 1, figure)
		figure.SetAttribute(txn, "id", image)
		figure.SetAttribute(txn, "alt", "The pipeline")
	})

	return crdt.EncodeStateAsUpdateV1(doc, nil)
}

// featureParagraphs is how many paragraphs the long feature has: about
// 6,200 words.
const featureParagraphs = 56

// featureParagraph returns the long feature's paragraph index, of about 110
// words, as Bao drafts it, or once Minh has revised it.
func featureParagraph(index int, revised bool) string {
	subjects := []string{"Rust 1.92", "Laravel for Rust", "PostgreSQL 18", "TypeScript 6", "WebAssembly components", "zero-downtime deploys"}
	lead := "In practice"
	if revised {
		lead = "In our newsroom's experience"
	}

	return fmt.Sprintf("%s, %s rewards the team that measures before it changes anything. Part %d of this feature "+
		"follows one service from its first benchmark to its last deploy, with the numbers that decided each step and "+
		"the mistakes that cost the most time. Read it beside your own dashboards: every claim here names the query, "+
		"the trace or the log line that backs it, so that you can check it against what your system does today rather "+
		"than take it on trust. Where a step went wrong, the paragraph says what we tried first, why it failed under "+
		"load, and what the second attempt changed, down to the configuration line.", lead, subjects[index%len(subjects)], index)
}

// typeWords types paragraph at the end of text, a word to each
// transaction, as a writer's keystrokes reach the document.
func typeWords(doc *crdt.Doc, text *crdt.YXmlText, paragraph string) {
	for _, word := range strings.SplitAfter(paragraph, " ") {
		doc.Transact(func(txn *crdt.Transaction) { text.Insert(txn, text.Len(), word, nil) })
	}
}

// paragraphTexts returns the text of each paragraph of doc's article.
func paragraphTexts(doc *crdt.Doc) []string {
	var texts []string
	for _, node := range doc.GetXmlFragment("default").Children() {
		if paragraph, ok := node.(*crdt.YXmlElement); ok {
			for _, child := range paragraph.Children() {
				if text, ok := child.(*crdt.YXmlText); ok {
					texts = append(texts, text.ToString())
				}
			}
		}
	}

	return texts
}

// imagesIn returns the id and src of each image of doc's article.
func imagesIn(doc *crdt.Doc) [][2]string {
	var found [][2]string
	for _, node := range doc.GetXmlFragment("default").Children() {
		if image, ok := node.(*crdt.YXmlElement); ok && image.NodeName == "image" {
			id, _ := image.GetAttribute("id")
			src, _ := image.GetAttribute("src")
			found = append(found, [2]string{id, src})
		}
	}

	return found
}

// attach uploads an image for post's article as the browser of its edit
// page.
func attach(browser *webtest.Client, post models.Post) *webtest.Response {
	return browser.WithHeader("Accept", "application/json").Upload("/admin/forge/uploads",
		url.Values{"resource": {"posts"}, "field": {"content"}, "record": {strconv.FormatInt(post.ID, 10)}},
		webtest.FakeImage("file", "pipeline.png", 64, 48))
}

func TestTheWriterAndTheEditorMeetInADraftThatChangesNoPost(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	writer, editor, post := inReview(t, ctx)
	bao, minh := tests.AsUser(client, &writer), tests.AsUser(client, &editor)
	broadcasts := broadcasttest.New(client)

	doc, first := started("Begin small.")
	halogentest.StartDraft(bao, pageOf(post), "content", first).AssertOK().AssertJSONPath("accepted", true)
	// A second browser that opens the form meanwhile finds the draft
	// started, and loads it instead.
	halogentest.StartDraft(minh, pageOf(post), "content", first).AssertOK().AssertJSONPath("accepted", false)

	before := doc.StateVector()
	doc.Transact(func(txn *crdt.Transaction) { txn.GetText("default").Insert(txn, 12, " Measure first.", nil) })
	halogentest.SyncDraft(minh, pageOf(post), "content", crdt.EncodeStateAsUpdateV1(doc, before)).AssertOK().AssertJSONPath("accepted", true)

	halogentest.AssertDraftSynced(t, broadcasts, "posts", post.ID, "content")
	if text := loaded(t, bao, post).GetText("default").ToString(); text != "Begin small. Measure first." {
		t.Errorf("the draft reads %q", text)
	}
	stored := postWithID(t, ctx, post.ID)
	if stored.Content == nil || *stored.Content != "<p>Begin small.</p>" || stored.LockVersion != post.LockVersion {
		t.Errorf("syncing saved the post: %+v", stored)
	}
}

func TestOnlyThoseWhoMayEditThePostJoinItsDocument(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)
	viewer := *tests.Staff(t, ctx, models.RoleViewer)
	colleague := tests.Hire(t, client.Context(), models.RoleContributor, "colleague@example.com")
	broadcasts := broadcasttest.New(client)
	_, first := started("Begin small.")

	// The board reads the post but edits none, and another writer doesn't
	// reach it at all.
	for reader, refused := range map[*models.User]int{&viewer: 403, colleague: 404} {
		halogentest.CollaborationDraft(tests.AsUser(client, reader), pageOf(post), "content").AssertStatus(refused)
		halogentest.StartDraft(tests.AsUser(client, reader), pageOf(post), "content", first).AssertStatus(refused)
	}
	halogentest.AssertDraftNotSynced(t, broadcasts, "posts", post.ID, "content")
	if count := draftCount(t, ctx); count != 0 {
		t.Errorf("%d drafts were started", count)
	}

	channel := "private-halogen-collaboration.admin.forge.posts." + strconv.FormatInt(post.ID, 10) + ".content"
	subscribe(tests.AsUser(client, &viewer), "/admin/forge/broadcasting/auth", channel).AssertForbidden()
	subscribe(tests.AsUser(client, &writer), "/admin/forge/broadcasting/auth", channel).AssertOK()
}

func TestALongFeaturesDraftKeepsItsWholeHistory(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	writer, editor, post := inReview(t, ctx)
	bao, minh := tests.AsUser(client, &writer), tests.AsUser(client, &editor)
	broadcasttest.New(client)

	// Bao drafts the feature a paragraph at a time, and his browser sends
	// each paragraph's keystrokes as one update.
	doc := crdt.New()
	for index := range featureParagraphs {
		before := doc.StateVector()
		var text *crdt.YXmlText
		doc.Transact(func(txn *crdt.Transaction) {
			article := txn.GetXmlFragment("default")
			paragraph := crdt.NewYXmlElement("paragraph")
			article.InsertElement(txn, article.Len(), paragraph)
			text = crdt.NewYXmlText()
			paragraph.InsertText(txn, 0, text)
		})
		typeWords(doc, text, featureParagraph(index, false))
		update := crdt.EncodeStateAsUpdateV1(doc, before)
		send := halogentest.SyncDraft
		if index == 0 {
			send = halogentest.StartDraft
		}
		send(bao, pageOf(post), "content", update).AssertOK().AssertJSONPath("accepted", true)
	}

	// Minh opens the draft and rewrites each paragraph. The draft keeps the
	// text that each rewrite replaced, as the merged updates of a document's
	// history do, so the feature's state outgrows the 64 KB that a MySQL or
	// MariaDB blob holds.
	revising := loaded(t, minh, post)
	for index := range featureParagraphs {
		before := revising.StateVector()
		var text *crdt.YXmlText
		revising.Transact(func(txn *crdt.Transaction) {
			paragraph := txn.GetXmlFragment("default").Children()[index].(*crdt.YXmlElement)
			text = paragraph.Children()[0].(*crdt.YXmlText)
			text.Delete(txn, 0, text.Len())
		})
		typeWords(revising, text, featureParagraph(index, true))
		halogentest.SyncDraft(minh, pageOf(post), "content", crdt.EncodeStateAsUpdateV1(revising, before)).AssertOK().AssertJSONPath("accepted", true)
	}

	states, err := db.Table("halogen_collaboration_drafts").Pluck[[]byte](ctx, "state")
	if err != nil {
		t.Fatal(err)
	}
	if len(states) != 1 || len(states[0]) <= 64*1024 {
		t.Errorf("the drafts hold %d states, the first of %d bytes", len(states), len(states[0]))
	}
	revised := make([]string, featureParagraphs)
	for index := range revised {
		revised[index] = featureParagraph(index, true)
	}
	if got := paragraphTexts(loaded(t, bao, post)); !reflect.DeepEqual(got, revised) {
		t.Errorf("the draft holds %d paragraphs, which differ from the revision", len(got))
	}
}

func TestHalogenPruneDeletesADraftLeftIdleForAMonth(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)
	_, first := started("Begin small.")
	halogentest.StartDraft(tests.AsUser(client, &writer), pageOf(post), "content", first).AssertOK().AssertJSONPath("accepted", true)

	client.Travel(29 * 24 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	if count := draftCount(t, ctx); count != 1 {
		t.Errorf("the prune left %d drafts after 29 days", count)
	}

	client.Travel(2 * 24 * time.Hour)
	client.Command("halogen:prune").AssertSuccessful()
	if count := draftCount(t, ctx); count != 0 {
		t.Errorf("the prune left %d drafts after 31 days", count)
	}
}

func TestADraftTakesItsFirstStateOnceAndAReplaceOfAStaleVersionWritesNothing(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	document := collaboration.Document{Panel: "/admin", Resource: "posts", Key: "42", Field: "content"}
	_, first := started("Begin small.")

	if created, err := admin.Drafts.Create(ctx, document, first); err != nil || !created {
		t.Fatalf("the first draft is created: %v, %v", created, err)
	}
	if created, err := admin.Drafts.Create(ctx, document, first); err != nil || created {
		t.Fatalf("a second draft of the document is created: %v, %v", created, err)
	}
	draft, err := admin.Drafts.Find(ctx, document)
	if err != nil || draft == nil || draft.Version != 1 || string(draft.State) != string(first) {
		t.Fatalf("the draft reads %+v, %v", draft, err)
	}
	if replaced, err := admin.Drafts.Replace(ctx, document, 1, []byte("next")); err != nil || !replaced {
		t.Fatalf("the draft's version 1 is replaced: %v, %v", replaced, err)
	}
	if replaced, err := admin.Drafts.Replace(ctx, document, 1, []byte("stale")); err != nil || replaced {
		t.Fatalf("a stale version is replaced: %v, %v", replaced, err)
	}
	if draft, _ := admin.Drafts.Find(ctx, document); draft == nil || draft.Version != 2 || string(draft.State) != "next" {
		t.Errorf("the draft reads %+v", draft)
	}
}

func TestAnImageThatTheWriterAttachesIsTheEditorsToSaveAndSettlesInTheDraft(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	writer, editor, post := inReview(t, ctx)
	bao, minh := tests.AsUser(client, &writer), tests.AsUser(client, &editor)
	broadcasts := broadcasttest.New(client)

	// Bao attaches a diagram to the article they write together, which
	// reaches Minh's form through the draft.
	token := attach(bao, post).AssertOK().JSON[map[string]string]()["token"]
	halogentest.StartDraft(bao, pageOf(post), "content", illustrated(token)).AssertOK().AssertJSONPath("accepted", true)

	// Minh saves the article from his own session, the diagram's token in
	// it.
	save := func(browser *webtest.Client, image string) {
		browser.WithoutRedirects().PatchJSON(pageOf(post), map[string]any{
			"title":   post.Title,
			"content": `<p>Begin small.</p><img alt="The pipeline" data-id="` + image + `">`,
		}).AssertRedirectContains(pageOf(post))
	}
	save(minh, token)
	content := postWithID(t, ctx, post.ID).Content
	ids := attached(*content)
	if len(ids) != 1 || !strings.HasPrefix(ids[0], "posts/") || !strings.HasSuffix(ids[0], ".png") {
		t.Fatalf("the article holds the images %v: %s", ids, *content)
	}
	path := ids[0]
	client.Disk("local").AssertExists(path)

	// The draft holds the stored diagram in place of the spent token, shown
	// from a signed URL, and each open editor hears of it, Minh's too.
	halogentest.AssertAttachmentsSettled(t, broadcasts, "posts", post.ID, "content")
	images := imagesIn(loaded(t, bao, post))
	if len(images) != 1 || images[0][0] != path || !strings.Contains(images[0][1], "signature=") {
		t.Fatalf("the draft's images are %q", images)
	}

	// So Bao's next save sends the stored path, which the post keeps.
	save(bao, path)
	client.Disk("local").AssertExists(path)
}

func TestAReadyPostsFrozenArticleHasNoDraftToJoin(t *testing.T) {
	client := tests.New(t, reverb)
	ctx := client.Context()
	writer, editor, post := inReview(t, ctx)
	setStage := func(stage models.Stage) {
		if _, err := db.Table("posts").WhereEq("id", post.ID).Update(ctx, db.Values{"stage": stage}); err != nil {
			t.Fatal(err)
		}
	}
	setStage(models.StageReady)

	// Minh may still edit the post, but its form opens with the article
	// disabled, so neither he nor Bao joins its draft or attaches an image to
	// it.
	for _, user := range []*models.User{&editor, &writer} {
		halogentest.CollaborationDraft(tests.AsUser(client, user), pageOf(post), "content").AssertForbidden()
		attach(tests.AsUser(client, user), post).AssertForbidden()
	}

	// Taken back to review, the article opens again.
	setStage(models.StageInReview)
	halogentest.CollaborationDraft(tests.AsUser(client, &editor), pageOf(post), "content").AssertOK()
}

func TestASyncAnswersNothingBeyondTheBrowsersStateAndRefusesGarbage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	writer, _, post := inReview(t, ctx)
	bao := tests.AsUser(client, &writer)
	if state := halogentest.ReadDraft(t, halogentest.CollaborationDraft(bao, pageOf(post), "content")); state != nil {
		t.Fatalf("a document without a draft answers %v", state)
	}
	doc, first := started("Begin small.")
	halogentest.StartDraft(bao, pageOf(post), "content", first).AssertOK()

	vector := crdt.EncodeStateVectorV1(doc)
	diff := halogentest.ReadDraft(t, bao.GetJSON(pageOf(post)+"/fields/content/collaboration?"+url.Values{"state_vector": {encodeBase64(vector)}}.Encode()))
	caughtUp := crdt.New()
	if err := crdt.ApplyUpdateV1(caughtUp, first, nil); err != nil {
		t.Fatal(err)
	}
	if err := crdt.ApplyUpdateV1(caughtUp, diff, nil); err != nil {
		t.Fatalf("the diff isn't an update: %v", err)
	}
	if text := caughtUp.GetText("default").ToString(); text != "Begin small." {
		t.Errorf("a browser that holds the draft reads %q after the diff", text)
	}
	bao.PostJSON(pageOf(post)+"/fields/content/collaboration", map[string]any{"update": "not base64!"}).AssertUnprocessable()
	bao.PostJSON(pageOf(post)+"/fields/content/collaboration", map[string]any{"update": encodeBase64([]byte("not an update"))}).AssertUnprocessable()
	bao.GetJSON(pageOf(post) + "/fields/title/collaboration").AssertNotFound()
}

// encodeBase64 returns bytes in base64, as a browser sends an update.
func encodeBase64(bytes []byte) string {
	return base64.StdEncoding.EncodeToString(bytes)
}
