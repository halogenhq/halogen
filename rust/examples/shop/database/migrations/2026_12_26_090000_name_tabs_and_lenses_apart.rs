//#region upgrade/0-8/tab-or-lens
use laravel::crypt::{self, Encrypted};
use laravel::db::{self, Transaction, col, values};
use laravel::stream::TryStreamExt;
use serde_json::Value;

// The names of your lenses. Any other name is a tab's.
const LENSES: [&str; 1] = ["low-stock"];

#[derive(db::FromRow)]
struct Screen {
    id: String,
    screen: Encrypted<Value>,
}

#[derive(db::FromRow)]
struct Message {
    id: String,
    steps: Encrypted<Value>,
}

pub async fn migrate(_: &mut Transaction<'_>) -> laravel::Result<()> {
    let mut screens = db::table("halogen_screens").chunk_by_id::<Screen>(100, "id");
    while let Some(page) = screens.try_next().await? {
        for row in page {
            let mut screen = row.screen.into_inner();
            name_apart(&mut screen);
            db::table("halogen_screens")
                .filter(col("id").eq(&row.id))
                .update(values! { screen: crypt::encrypt(&screen)? })
                .await?;
        }
    }
    let mut messages =
        db::table("halogen_conversation_messages").chunk_by_id::<Message>(100, "id");
    while let Some(page) = messages.try_next().await? {
        for row in page {
            let mut steps = row.steps.into_inner();
            name_apart(&mut steps);
            db::table("halogen_conversation_messages")
                .filter(col("id").eq(&row.id))
                .update(values! { steps: crypt::encrypt(&steps)? })
                .await?;
        }
    }
    Ok(())
}

fn name_apart(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(name_apart),
        Value::Object(object) => {
            object.values_mut().for_each(name_apart);
            if !object.contains_key("resource") {
                return;
            }
            if let Some(Value::String(name)) = object.remove("read") {
                let member = if LENSES.contains(&name.as_str()) {
                    "lens"
                } else {
                    "tab"
                };
                object.insert(member.to_owned(), Value::String(name));
            }
        }
        _ => {}
    }
}
//#endregion upgrade/0-8/tab-or-lens
