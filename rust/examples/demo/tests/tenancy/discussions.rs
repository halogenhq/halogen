//! The assistant in a discussion of The Anvil's: the queue's worker has no request, so the job finds the title, the
//! language of the asker and the provider of the panel by itself.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::discussions::AnswerDiscussion;
use halogen::schema::DiscussionThread;
use halogen::testing::MessageInput;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn the_assistant_answers_under_the_title_and_in_the_language_of_its_question(
    app: Application,
) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let mut editor = staff(Role::Editor).await?;
    editor.update().locale("vi").await?;
    anvil.users().attach(&editor).await?;
    let post = create!(Post::factory() { publication: &anvil, title: "Shoeing horses in the rain" }).await?;
    let queue = queue::fake().only::<AnswerDiscussion>();
    let notifications = notification::fake();
    let question = MessageInput::new("@Trợ lý Ở đây còn gì chưa xong?").asks_assistant();
    app.halogen::<User>()
        .tenant(&forge)
        .post_message::<PostResource>(post.id, question.clone())
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    app.halogen::<User>()
        .tenant(&anvil)
        .post_message::<PostResource>(post.id, question)
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(201);
    queue.assert_assistant_asked::<PostResource, _>(post.id, &editor);

    // The words of the demo's script, which stands in for a provider here.
    let job = queue.pushed::<AnswerDiscussion>()[0].job().clone();
    app.job(job).await.assert_succeeded();

    let thread = app
        .halogen::<User>()
        .tenant(&anvil)
        .discussion::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await;
    let thread: DiscussionThread = serde_json::from_value(thread.json())?;
    let answer = &thread.messages[1];
    assert_eq!(answer.body.as_deref(), Some("Không có tin nhắn nào ở đây đang hỏi."));
    let read = answer.answer.as_ref().and_then(|answer| answer.read.as_ref()).unwrap();
    assert!(read.fields.contains(&"Tiêu đề".to_owned()), "{:?}", read.fields);
    notifications.assert_discussion_notified_where(&editor, |notification| {
        notification.title.contains("Trợ lý")
            && notification.actions.iter().any(|action| {
                action
                    .url
                    .as_deref()
                    .is_some_and(|url| url.ends_with(&format!("/admin/anvil/posts/{}", post.id)))
            })
    });
    Ok(())
}
