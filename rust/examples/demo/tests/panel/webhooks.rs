//! The Webhooks plugin, the crate `halogen-webhooks`: the editors and the admins see the syndication partners' webhooks,
//! their deliveries and the calls of the newsletter's provider in the Operations cluster, and the rest of the staff see
//! none of it. The crate's own tests cover the lists, the tries and the actions.

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::admin::webhooks::webhooks;
use app::events::{PostPublished, PostWithdrawn};
use app::models::{Post, Publication, Role, Subscriber, SubscriberStatus, User, Visibility};
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_react::React;
use halogen_webhooks::{Delivery, DeliveryStatus, Endpoint, WebhookEvent, assert_webhook_sent};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;

use crate::support::{Masthead, anvil, draft, forge, staff};

const PAGES: [&str; 3] = ["webhooks", "webhook-deliveries", "received-webhooks"];

/// What the newsletter's provider sends of an address that refuses mail, and its signature under the tests' secret.
const BOUNCE: &str = r#"{"type":"bounce","email":"reader@example.net","reason":"550 No such mailbox"}"#;
const SIGNATURE: &str = "2dfb20760c486dc2d2b014d37e6f38fbea4b0535a91d74add068b0d18eb68d2c";

#[test]
fn the_webhooks_plugin_conforms() {
    assert_plugin_conforms::<User, React>(webhooks());
}

#[laravel::test]
async fn the_editors_and_the_admins_see_the_webhooks(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    for page in PAGES {
        let url = format!("/admin/forge/operations/{page}");
        for member in [&masthead.admin, &masthead.editor] {
            app.get(&url)
                .acting_as_past_challenge(member)
                .await
                .assert_ok()
                .assert_halogen();
        }
        for member in [&masthead.author, &masthead.moderator, &masthead.viewer] {
            app.get(&url).acting_as_past_challenge(member).await.assert_forbidden();
        }
    }
    Ok(())
}

async fn partner(publication: &Publication, url: &str) -> laravel::Result<Endpoint> {
    create!(Endpoint {
        tenant: format!("Publication:{}", publication.id),
        name: "Partner",
        url,
        events: vec![PostPublished::NAME.to_owned(), PostWithdrawn::NAME.to_owned()],
        secret: "a-secret-of-the-test",
    })
    .await
}

/// A post that an editor publishes goes to the partners of its title alone, with its address on the website.
#[laravel::test]
async fn a_published_post_reaches_the_titles_partners(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*.example/*", client::response().status(200));
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Borrowing without tears").await?;
    let partner_of_forge = partner(&forge, "https://digest.example/hooks").await?;
    partner(&anvil, "https://solder.example/hooks").await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&editor)
        .await;

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let data = request.data();
        request.url() == "https://digest.example/hooks"
            && data["type"] == "post.published"
            && data["data"]["id"] == post.id
            && data["data"]["url"]
                .as_str()
                .is_some_and(|url| url.ends_with(&format!("/read/forge/{}", post.slug)))
    });
    let delivery = Delivery::query().first_or_fail().await?;
    assert_eq!(delivery.endpoint_id, partner_of_forge.id);
    assert_eq!(delivery.status, DeliveryStatus::Delivered);
    Ok(())
}

/// The partners hear of a post that goes back to draft or behind the members' door, and nothing of one they never saw.
#[laravel::test]
async fn the_partners_hear_only_of_the_posts_that_everyone_reads(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let queue = queue::fake();
    let mut members = create!(Post::factory() { user: &editor, visibility: Visibility::Members })
        .recycle(&forge)
        .await?;
    update!(members { published: true }).await?;
    queue.assert_not_pushed::<halogen_webhooks::SendEvent>();

    let mut open = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    assert_webhook_sent::<PostPublished>(&queue);
    update!(open {
        title: "Another headline"
    })
    .await?;
    queue.assert_pushed_times::<halogen_webhooks::SendEvent>(1);
    update!(open {
        visibility: Visibility::Members
    })
    .await?;
    assert_webhook_sent::<PostWithdrawn>(&queue);
    Ok(())
}

async fn bounced() -> laravel::Result<u64> {
    Subscriber::query()
        .filter(Subscriber::status.eq(SubscriberStatus::Bounced))
        .count()
        .await
}

/// A bounce stops the newsletter to the address in each title, and a call without the provider's signature changes
/// nothing.
#[laravel::test]
async fn a_bounce_stops_the_newsletter_to_the_reader(app: Application) -> laravel::Result<()> {
    for title in [forge().await?, anvil().await?] {
        create!(Subscriber::factory() { email: "reader@example.net", status: SubscriberStatus::Subscribed })
            .recycle(&title)
            .await?;
    }
    let call = |signature: &str| {
        app.post("/webhooks/newsletter")
            .header("content-type", "application/json")
            .header("signature", signature)
            .body(BOUNCE)
    };

    call(&"0".repeat(64)).await.assert_status(400);
    assert_eq!(bounced().await?, 0);
    call(SIGNATURE).await.assert_ok();
    assert_eq!(bounced().await?, 2);

    let editor = staff(Role::Editor).await?;
    app.get("/admin/forge/operations/received-webhooks?search=reader@example.net")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("records.total", 1)
        .equals("records.data.0.sender", "Newsletter provider")
        .equals("records.data.0.event", "bounce");
    Ok(())
}
