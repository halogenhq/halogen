//! A post's article, which its writer and its editor write together during review: their edits
//! meet in a draft that changes no post until one of them saves, only those who may edit the post
//! join it, a long feature's draft keeps its whole history on every engine, an image that one of
//! them attaches is the other's to save too and settles in the draft once saved, or stays for the
//! next save while the draft can't settle, a ready post's frozen article has no draft to join, and a
//! draft that nobody touched for a month goes with the schedule's `halogen:prune`.

use app::admin::resources::PostResource;
use app::models::{CollaborationDraft, Post, Role, Stage, User};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use halogen::schema::CollaborationSync;
use halogen::testing::prelude::*;
use laravel::Application;
use laravel::broadcast;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use yrs::updates::decoder::Decode;
use yrs::{
    Any, Doc, GetString, Out, ReadTxn, StateVector, Text, Transact, Update, Xml, XmlElementPrelim, XmlFragment, XmlOut,
    XmlTextPrelim, XmlTextRef,
};

use crate::support::{forge, staff};

/// The application as it runs with Reverb, which relays the draft's updates.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .create()
}

/// A contributor's post in review, with the editor who reviews it.
async fn in_review() -> laravel::Result<(User, User, Post)> {
    let forge = forge().await?;
    let (writer, editor) = (staff(Role::Contributor).await?, staff(Role::Editor).await?);
    let post = create!(Post::factory() { user: &writer, reviewer_id: Some(editor.id), content: "<p>Begin small.</p>" })
        .recycle(&forge)
        .await?;
    Ok((writer, editor, post))
}

/// The document as the first browser starts it, and that update.
fn started(text: &str) -> (Doc, Vec<u8>) {
    let doc = Doc::new();
    doc.get_or_insert_text("default")
        .insert(&mut doc.transact_mut(), 0, text);
    let update = doc.transact().encode_state_as_update_v1(&StateVector::default());
    (doc, update)
}

/// The draft's state, as a browser that joins loads it.
async fn draft(app: &Application, user: &User, post: &Post) -> laravel::Result<Update> {
    let forge = forge().await?;
    let response = app
        .halogen()
        .tenant(&forge)
        .collaboration_draft::<PostResource>(post.id, Post::content)
        .acting_as_past_challenge(user)
        .await;
    response.assert_ok();
    let sync: CollaborationSync = serde_json::from_value(response.json())?;
    let update = STANDARD.decode(sync.update.expect("the document has a draft"))?;
    Ok(Update::decode_v1(&update)?)
}

/// The draft's text, as a browser that joins reads it.
async fn draft_text(app: &Application, user: &User, post: &Post) -> laravel::Result<String> {
    let doc = Doc::new();
    let text = doc.get_or_insert_text("default");
    let mut txn = doc.transact_mut();
    txn.apply_update(draft(app, user, post).await?)?;
    Ok(text.get_string(&txn))
}

/// The article as the editor writes it, with an image whose `id` is `image`, shown from this
/// browser's preview: that update.
fn illustrated(image: &str) -> Vec<u8> {
    let doc = Doc::new();
    let article = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    article
        .push_back(&mut txn, XmlElementPrelim::empty("paragraph"))
        .push_back(&mut txn, XmlTextPrelim::new("Begin small."));
    let figure = article.push_back(&mut txn, XmlElementPrelim::empty("image"));
    figure.insert_attribute(&mut txn, "id", image);
    figure.insert_attribute(&mut txn, "alt", "The pipeline");
    txn.encode_state_as_update_v1(&StateVector::default())
}

/// The `id` and `src` of each image of the draft, as a browser that joins reads them.
async fn draft_images(app: &Application, user: &User, post: &Post) -> laravel::Result<Vec<[Option<String>; 2]>> {
    let doc = Doc::new();
    let article = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    txn.apply_update(draft(app, user, post).await?)?;
    let attribute = |image: &yrs::XmlElementRef, name: &str| match image.get_attribute(&txn, name) {
        Some(Out::Any(Any::String(value))) => Some(value.to_string()),
        _ => None,
    };
    Ok(article
        .successors(&txn)
        .filter_map(|node| match node {
            XmlOut::Element(image) if image.tag().as_ref() == "image" => Some(image),
            _ => None,
        })
        .map(|image| [attribute(&image, "id"), attribute(&image, "src")])
        .collect())
}

/// How many paragraphs the long feature has: about 6,200 words.
const FEATURE_PARAGRAPHS: u32 = 56;

/// The long feature's paragraph `index`, of about 110 words, as Bao drafts it, or once Minh has revised it.
fn feature_paragraph(index: u32, is_revised: bool) -> String {
    const SUBJECTS: [&str; 6] = [
        "Rust 1.92",
        "Laravel for Rust",
        "PostgreSQL 18",
        "TypeScript 6",
        "WebAssembly components",
        "zero-downtime deploys",
    ];
    let subject = SUBJECTS[index as usize % SUBJECTS.len()];
    let lead = if is_revised {
        "In our newsroom's experience"
    } else {
        "In practice"
    };
    format!(
        "{lead}, {subject} rewards the team that measures before it changes anything. Part {index} of this feature \
         follows one service from its first benchmark to its last deploy, with the numbers that decided each step and \
         the mistakes that cost the most time. Read it beside your own dashboards: every claim here names the query, \
         the trace or the log line that backs it, so that you can check it against what your system does today rather \
         than take it on trust. Where a step went wrong, the paragraph says what we tried first, why it failed under \
         load, and what the second attempt changed, down to the configuration line."
    )
}

/// Types `paragraph` at the end of `text`, a word to each transaction, as a writer's keystrokes reach the document.
fn type_words(doc: &Doc, text: &XmlTextRef, paragraph: &str) {
    for word in paragraph.split_inclusive(' ') {
        text.push(&mut doc.transact_mut(), word);
    }
}

/// The text of each paragraph of the draft, as a browser that joins reads it.
async fn draft_paragraphs(app: &Application, user: &User, post: &Post) -> laravel::Result<Vec<String>> {
    let doc = Doc::new();
    let article = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    txn.apply_update(draft(app, user, post).await?)?;
    Ok(article
        .successors(&txn)
        .filter_map(|node| match node {
            XmlOut::Text(text) => Some(text.get_string(&txn)),
            _ => None,
        })
        .collect())
}

/// Uploads an image for the post's article as `user`, on its edit page, in a session of their own.
async fn attach(app: &Application, user: &User, post: &Post) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .edit_upload::<PostResource>(post.id, Post::content, Attachment::fake_image("pipeline.png", 64, 48))
        .acting_as_past_challenge(user)
        .await
}

#[laravel::test(app = with_reverb)]
async fn the_writer_and_the_editor_meet_in_a_draft_that_changes_no_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, editor, post) = in_review().await?;
    let broadcasts = broadcast::fake();

    let (doc, first) = started("Begin small.");
    app.halogen()
        .tenant(&forge)
        .start_draft::<PostResource>(post.id, Post::content, &first)
        .acting_as_past_challenge(&writer)
        .await
        .assert_json_path("accepted", true);
    // A second browser that opens the form meanwhile finds the draft started, and loads it instead.
    app.halogen()
        .tenant(&forge)
        .start_draft::<PostResource>(post.id, Post::content, &first)
        .acting_as_past_challenge(&editor)
        .await
        .assert_json_path("accepted", false);

    let before = doc.transact().state_vector();
    doc.get_or_insert_text("default")
        .insert(&mut doc.transact_mut(), 12, " Measure first.");
    let edit = doc.transact().encode_state_as_update_v1(&before);
    app.halogen()
        .tenant(&forge)
        .sync_draft::<PostResource>(post.id, Post::content, &edit)
        .acting_as_past_challenge(&editor)
        .await
        .assert_json_path("accepted", true);

    broadcasts.assert_draft_synced::<PostResource, User>(post.id, Post::content);
    assert_eq!(draft_text(&app, &writer, &post).await?, "Begin small. Measure first.");
    let stored = Post::find(post.id).await?.expect("the post exists");
    assert_eq!(
        stored.content.as_deref(),
        Some("<p>Begin small.</p>"),
        "syncing saves nothing"
    );
    assert_eq!(stored.lock_version, post.lock_version);
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn only_those_who_may_edit_the_post_join_its_document(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, _, post) = in_review().await?;
    let (viewer, colleague) = (staff(Role::Viewer).await?, staff(Role::Contributor).await?);
    let broadcasts = broadcast::fake();
    let (_, first) = started("Begin small.");

    // The board reads the post but edits none, and another writer doesn't reach it at all.
    for (reader, refused) in [(&viewer, 403), (&colleague, 404)] {
        app.halogen()
            .tenant(&forge)
            .collaboration_draft::<PostResource>(post.id, Post::content)
            .acting_as_past_challenge(reader)
            .await
            .assert_status(refused);
        app.halogen()
            .tenant(&forge)
            .start_draft::<PostResource>(post.id, Post::content, &first)
            .acting_as_past_challenge(reader)
            .await
            .assert_status(refused);
    }
    broadcasts.assert_draft_not_synced::<PostResource, User>(post.id, Post::content);
    assert_eq!(CollaborationDraft::query().count().await?, 0);

    let channel = format!("private-halogen-collaboration.admin.forge.posts.{}.content", post.id);
    let subscribe = |user: &User| {
        app.post("/admin/forge/broadcasting/auth")
            .json(json!({ "socket_id": "1234.5678", "channel_name": channel }))
            .acting_as_past_challenge(user)
    };
    subscribe(&viewer).await.assert_forbidden();
    subscribe(&writer).await.assert_ok();
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_long_features_draft_keeps_its_whole_history(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, editor, post) = in_review().await?;
    let _broadcasts = broadcast::fake();

    // Bao drafts the feature a paragraph at a time, and his browser sends each paragraph's keystrokes as one update.
    let doc = Doc::new();
    let article = doc.get_or_insert_xml_fragment("default");
    for index in 0..FEATURE_PARAGRAPHS {
        let before = doc.transact().state_vector();
        let text = {
            let mut txn = doc.transact_mut();
            article
                .push_back(&mut txn, XmlElementPrelim::empty("paragraph"))
                .push_back(&mut txn, XmlTextPrelim::new(""))
        };
        type_words(&doc, &text, &feature_paragraph(index, false));
        let update = doc.transact().encode_state_as_update_v1(&before);
        let panel = app.halogen().tenant(&forge);
        let sent = match index {
            0 => panel.start_draft::<PostResource>(post.id, Post::content, &update),
            _ => panel.sync_draft::<PostResource>(post.id, Post::content, &update),
        };
        sent.acting_as_past_challenge(&writer)
            .await
            .assert_json_path("accepted", true);
    }

    // Minh opens the draft and rewrites each paragraph. The draft keeps the text that each rewrite replaced, as the
    // merged updates of a document's history do, so the feature's state outgrows the 64 KB that a MySQL or MariaDB
    // blob holds.
    let doc = Doc::new();
    let article = doc.get_or_insert_xml_fragment("default");
    doc.transact_mut().apply_update(draft(&app, &editor, &post).await?)?;
    for index in 0..FEATURE_PARAGRAPHS {
        let before = doc.transact().state_vector();
        let text = {
            let mut txn = doc.transact_mut();
            let Some(XmlOut::Element(paragraph)) = article.get(&txn, index) else {
                panic!("the draft holds paragraph {index}");
            };
            let Some(XmlOut::Text(text)) = paragraph.get(&txn, 0) else {
                panic!("paragraph {index} holds its text");
            };
            let length = text.len(&txn);
            text.remove_range(&mut txn, 0, length);
            text
        };
        type_words(&doc, &text, &feature_paragraph(index, true));
        let update = doc.transact().encode_state_as_update_v1(&before);
        app.halogen()
            .tenant(&forge)
            .sync_draft::<PostResource>(post.id, Post::content, &update)
            .acting_as_past_challenge(&editor)
            .await
            .assert_json_path("accepted", true);
    }

    let stored = CollaborationDraft::query().first_or_fail().await?;
    assert!(
        stored.state.len() > 64 * 1024,
        "the draft holds {} bytes",
        stored.state.len()
    );
    let revised: Vec<String> = (0..FEATURE_PARAGRAPHS)
        .map(|index| feature_paragraph(index, true))
        .collect();
    assert_eq!(draft_paragraphs(&app, &writer, &post).await?, revised);
    Ok(())
}

#[laravel::test]
async fn halogen_prune_deletes_a_draft_left_idle_for_a_month(app: Application) -> laravel::Result<()> {
    // The prune also empties the panel's files disk of what a month leaves stale, which would be every file that the
    // tests beside this one write there: a fake keeps it to this test's.
    let _local = storage::fake("local")?;
    let forge = forge().await?;
    let (writer, _, post) = in_review().await?;
    let (_, first) = started("Begin small.");
    app.halogen()
        .tenant(&forge)
        .start_draft::<PostResource>(post.id, Post::content, &first)
        .acting_as_past_challenge(&writer)
        .await
        .assert_json_path("accepted", true);

    app.travel(29.days());
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 0 collaborative drafts");
    assert_eq!(CollaborationDraft::query().count().await?, 1);

    app.travel(2.days());
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 collaborative drafts");
    assert_eq!(CollaborationDraft::query().count().await?, 0);
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn an_image_that_the_writer_attaches_is_the_editors_to_save_and_settles_in_the_draft(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let (writer, editor, post) = in_review().await?;
    let broadcasts = broadcast::fake();

    // Bao attaches a diagram to the article they write together, which reaches Minh's form through the draft.
    let attached = attach(&app, &writer, &post).await;
    attached.assert_ok();
    let token = attached.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();
    app.halogen()
        .tenant(&forge)
        .start_draft::<PostResource>(post.id, Post::content, &illustrated(&token))
        .acting_as_past_challenge(&writer)
        .await
        .assert_json_path("accepted", true);

    // Minh saves the article from his own session, the diagram's token in it.
    let saved = |user: &User, image: &str| {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(
                post.id,
                json!({
                    "title": post.title,
                    "content": format!(r#"<p>Begin small.</p><img alt="The pipeline" data-id="{image}">"#),
                }),
            )
            .acting_as_past_challenge(user)
    };
    saved(&editor, &token)
        .await
        .assert_redirect_contains(&format!("/admin/forge/posts/{}", post.id));
    let content = Post::find_or_fail(post.id).await?.content.expect("the article");
    let path = content
        .split("data-id=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the stored diagram")
        .to_owned();
    assert!(path.starts_with("posts/") && path.ends_with(".png"), "{path}");
    local.assert_exists(&path).await;

    // The draft holds the stored diagram in place of the spent token, shown from a signed URL, and each
    // open editor hears of it, Minh's too.
    broadcasts.assert_attachments_settled::<PostResource, User>(post.id, Post::content);
    let [[id, src]] = &draft_images(&app, &writer, &post).await?[..] else {
        panic!("the draft holds one image");
    };
    assert_eq!(id.as_deref(), Some(path.as_str()));
    assert!(src.as_deref().is_some_and(|src| src.contains("signature=")), "{src:?}");

    // So Bao's next save sends the stored path, which the post keeps.
    saved(&writer, &path)
        .await
        .assert_redirect_contains(&format!("/admin/forge/posts/{}", post.id));
    local.assert_exists(&path).await;
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_ready_posts_frozen_article_has_no_draft_to_join(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let _local = storage::fake("local")?;
    let (writer, editor, post) = in_review().await?;
    let mut ready = post.clone();
    update!(ready { stage: Stage::Ready }).await?;

    // Minh may still edit the post, but its form opens with the article disabled, so neither he nor Bao
    // joins its draft or attaches an image to it.
    for user in [&editor, &writer] {
        app.halogen()
            .tenant(&forge)
            .collaboration_draft::<PostResource>(post.id, Post::content)
            .acting_as_past_challenge(user)
            .await
            .assert_forbidden();
        attach(&app, user, &post).await.assert_forbidden();
    }

    // Taken back to review, the article opens again.
    update!(ready { stage: Stage::InReview }).await?;
    app.halogen()
        .tenant(&forge)
        .collaboration_draft::<PostResource>(post.id, Post::content)
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok();
    Ok(())
}

/// `levels` elements, each the child of the one before, of which only the first is deleted.
fn nested(levels: u32) -> Vec<u8> {
    let doc = Doc::with_client_id(7);
    let article = doc.get_or_insert_xml_fragment("default");
    let mut txn = doc.transact_mut();
    let mut element = article.push_back(&mut txn, XmlElementPrelim::empty("blockquote"));
    for _ in 1..levels {
        element = element.push_back(&mut txn, XmlElementPrelim::empty("blockquote"));
    }
    let mut update = txn.encode_state_as_update_v1(&StateVector::default());
    update.pop();
    update.extend([1, 7, 1, 0, 1]);
    update
}

#[laravel::test(app = with_reverb)]
async fn a_draft_takes_no_update_that_nests_deeper_than_an_article(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (writer, _, post) = in_review().await?;
    let _broadcasts = broadcast::fake();
    let panel = app.halogen().tenant(&forge);

    // One value of 100,000 lists, each the only item of the one before.
    let mut value = [&[1, 1, 7, 0, 8, 1, 7][..], b"default", &[1]].concat();
    value.extend([117, 1].repeat(100_000));
    value.extend([126, 0]);
    for update in [&value, &nested(20_000)] {
        panel
            .start_draft::<PostResource>(post.id, Post::content, update)
            .acting_as_past_challenge(&writer)
            .await
            .assert_status(422);
    }
    assert_eq!(CollaborationDraft::query().count().await?, 0);

    panel
        .start_draft::<PostResource>(post.id, Post::content, &nested(100))
        .acting_as_past_challenge(&writer)
        .await
        .assert_json_path("accepted", true);
    panel
        .sync_draft::<PostResource>(post.id, Post::content, &value)
        .acting_as_past_challenge(&writer)
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn a_save_leaves_a_stored_draft_that_nests_too_deep(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let _local = storage::fake("local")?;
    let (writer, _, post) = in_review().await?;
    let _broadcasts = broadcast::fake();
    let token = attach(&app, &writer, &post).await.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();
    app.halogen()
        .tenant(&forge)
        .start_draft::<PostResource>(post.id, Post::content, &illustrated(&token))
        .acting_as_past_challenge(&writer)
        .await
        .assert_json_path("accepted", true);
    let mut draft = CollaborationDraft::query().first_or_fail().await?;
    update!(draft { state: nested(50_000) }).await?;

    app.halogen()
        .tenant(&forge)
        .update_raw::<PostResource>(
            post.id,
            json!({ "title": post.title, "content": format!(r#"<img alt="The pipeline" data-id="{token}">"#) }),
        )
        .acting_as_past_challenge(&writer)
        .await
        .assert_redirect_contains(&format!("/admin/forge/posts/{}", post.id));
    let content = Post::find_or_fail(post.id).await?.content.expect("the article");
    assert!(content.contains("posts/"), "{content}");
    Ok(())
}

#[laravel::test(app = with_reverb)]
async fn an_image_whose_draft_cant_settle_is_still_the_editors_to_save(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = storage::fake("local")?;
    let (writer, editor, post) = in_review().await?;
    let _broadcasts = broadcast::fake();
    let token = attach(&app, &writer, &post).await.json()["token"]
        .as_str()
        .expect("the upload's token")
        .to_owned();
    let article = illustrated(&token);
    app.halogen()
        .tenant(&forge)
        .start_draft::<PostResource>(post.id, Post::content, &article)
        .acting_as_past_challenge(&writer)
        .await
        .assert_json_path("accepted", true);
    let save = |user: &User| {
        app.halogen()
            .tenant(&forge)
            .update_raw::<PostResource>(
                post.id,
                json!({ "title": post.title, "content": format!(r#"<img alt="The pipeline" data-id="{token}">"#) }),
            )
            .acting_as_past_challenge(user)
    };
    let edit_page = format!("/admin/forge/posts/{}", post.id);

    // A draft that can't be read stays as it is, and so does the upload that its image names.
    let mut draft = CollaborationDraft::query().first_or_fail().await?;
    update!(draft { state: nested(50_000) }).await?;
    save(&writer).await.assert_redirect_contains(&edit_page);
    let waiting: Vec<String> = local.all_files("halogen-tmp").try_collect().await?;
    assert_eq!(waiting.len(), 1, "{waiting:?}");

    // Minh's form still holds the token, which his save stores and settles.
    update!(draft { state: article }).await?;
    save(&editor).await.assert_redirect_contains(&edit_page);
    let [[Some(path), _]] = &draft_images(&app, &editor, &post).await?[..] else {
        panic!("the draft holds one image");
    };
    assert!(path.starts_with("posts/"), "{path}");
    local.assert_exists(path).await;
    let waiting: Vec<String> = local.all_files("halogen-tmp").try_collect().await?;
    assert!(waiting.is_empty(), "{waiting:?}");
    Ok(())
}
