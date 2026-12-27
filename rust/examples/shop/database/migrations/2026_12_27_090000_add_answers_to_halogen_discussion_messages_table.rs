//#region upgrade/0-9/discussion-answers
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("halogen_discussion_messages", |table| {
            table.ulid("answers_id").nullable();
            table.string("answer_status").length(16).nullable();
            table.json("answer_read").nullable();
        })
        .await
}
//#endregion upgrade/0-9/discussion-answers
