use halogen_webhooks::{Delivery, DeliveryAttempt, DeliveryStatus, Endpoint, WebhookEvent};
use laravel::db::{self, Json, values};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde_json::{Value, json};

use super::at;
use super::publications::title;
use crate::events::{PostPublished, PostWithdrawn};
use crate::models::{Post, Publication, Subscriber, SubscriberStatus, Visibility};

/// The Forge's two syndication partners and The Anvil's one: Dev Digest heard of the last post, and Code Weekly went
/// off with the post before it, after its site had been down for two days. The newsletter's provider says that the mail
/// of two readers came back, and the queue was down for the second, so the magazine still writes to that address.
pub async fn webhooks() -> laravel::Result<()> {
    let (forge, anvil) = (title("forge").await?, title("anvil").await?);
    let out = Post::query()
        .filter(Post::publication_id.eq(forge.id))
        .filter(Post::published.eq(true))
        .filter(Post::visibility.eq(Visibility::Public))
        .order_by(Post::published_at.desc())
        .limit(2)
        .get()
        .await?;
    let [last, earlier] =
        <[Post; 2]>::try_from(out).map_err(|_| laravel::Error::msg("the seed has two public posts"))?;

    let digest = partner(&forge, "Dev Digest", "https://hooks.devdigest.example/the-forge").await?;
    let sent = last.published_at.unwrap_or(last.created_at);
    let answered = sent + 1.seconds();
    let delivery = deliver(
        &digest,
        "019b2f6a-5e10-7c3a-9a41-6f2d0c8e2a01",
        last,
        sent,
        DeliveryStatus::Delivered,
        200,
        answered,
    )
    .await?;
    attempt(&delivery, 1, 200, "{\"received\":true}", answered).await?;

    let mut weekly = partner(&forge, "Code Weekly", "https://codeweekly.example/webhooks/the-forge").await?;
    let sent = earlier.published_at.unwrap_or(earlier.created_at);
    // The waits before each try but the first.
    let tries = [0, 10, 110, 1_110, 11_110].map(|seconds: i64| sent + seconds.seconds());
    let given_up = tries[4];
    let delivery = deliver(
        &weekly,
        "019b2f6a-5e10-7c3a-9a41-6f2d0c8e2a02",
        earlier,
        sent,
        DeliveryStatus::Failed,
        503,
        given_up,
    )
    .await?;
    for (number, tried) in (1..).zip(tries) {
        attempt(&delivery, number, 503, "Service Unavailable", tried).await?;
    }
    weekly
        .update()
        .is_active(false)
        .failures(10)
        .failing_since(sent - 48.hours())
        .disabled_at(given_up)
        .await?;

    partner(&anvil, "Solder Weekly", "https://solderweekly.example/hooks").await?;
    bounces(&forge).await
}

async fn partner(publication: &Publication, name: &str, url: &str) -> laravel::Result<Endpoint> {
    create!(Endpoint {
        tenant: format!("Publication:{}", publication.id),
        name,
        url,
        events: vec![PostPublished::NAME.to_owned(), PostWithdrawn::NAME.to_owned()],
        secret: "a-secret-of-the-seed",
        created_at: at(-60, 3, 0)?,
    })
    .await
}

async fn deliver(
    endpoint: &Endpoint,
    id: &str,
    post: Post,
    sent: Timestamp,
    status: DeliveryStatus,
    answer: i32,
    finished: Timestamp,
) -> laravel::Result<Delivery> {
    let body = json!({
        "type": PostPublished::NAME,
        "timestamp": sent.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "data": PostPublished(post).payload().await?,
    });
    create!(Delivery {
        id: id.parse::<Uuid>()?,
        endpoint_id: endpoint.id,
        event: PostPublished::NAME,
        payload: body.to_string(),
        status,
        attempts: if status == DeliveryStatus::Failed { 5 } else { 1 },
        response_status: Some(answer),
        created_at: sent,
        finished_at: Some(finished),
    })
    .await
}

async fn attempt(delivery: &Delivery, number: i64, answer: i32, body: &str, tried: Timestamp) -> laravel::Result<()> {
    create!(DeliveryAttempt {
        delivery_id: delivery.id,
        number,
        response_status: Some(answer),
        response_body: Some(body.to_owned()),
        error: (answer != 200).then(|| format!("webhook returned HTTP {answer}")),
        duration_ms: 180,
        created_at: tried,
    })
    .await?;
    Ok(())
}

async fn bounces(forge: &Publication) -> laravel::Result<()> {
    for (status, failure, minute) in [
        (SubscriberStatus::Bounced, None, 10),
        (
            SubscriberStatus::Subscribed,
            Some(json!({ "message": "the queue doesn't answer" })),
            25,
        ),
    ] {
        let reader = Subscriber::query()
            .filter(Subscriber::publication_id.eq(forge.id))
            .filter(Subscriber::status.eq(status))
            .order_by(Subscriber::id.asc())
            .first_or_fail()
            .await?;
        let received = at(-1, 6, minute)?.strftime("%Y-%m-%d %H:%M:%S%.6f").to_string();
        let payload = json!({ "type": "bounce", "email": reader.email, "reason": "550 No such mailbox" });
        call(payload, failure, received).await?;
    }
    Ok(())
}

// A row of Spatie's table, as its client writes it.
async fn call(payload: Value, failure: Option<Value>, received: String) -> laravel::Result<()> {
    db::table("webhook_calls")
        .insert(values! {
            name: "newsletter",
            url: "https://theforge.example/webhooks/newsletter",
            headers: Json(json!({})),
            payload: Json(payload),
            exception: failure.map(Json),
            created_at: received.clone(),
            updated_at: received,
        })
        .await?;
    Ok(())
}
