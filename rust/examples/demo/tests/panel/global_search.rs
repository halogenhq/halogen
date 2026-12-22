//! The palette's global search: posts first with their author and category, then the meetups, the
//! slots of their programmes under each meetup, the venues, the subscribers and the staff, each
//! under the policy that guards its list and its records, at most sixty searches a minute.

use app::admin::resources::{
    AgendaItemResource, MeetupResource, PostResource, StaffResource, SubscriberResource, VenueResource,
};
use app::models::{AgendaItem, Category, Meetup, Post, Role, Subscriber, User, Venue};
use halogen::ResourcePage;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{Masthead, Queries, forge, names, staff};

#[laravel::test]
async fn an_editor_finds_the_magazine_s_records_posts_first(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ann = staff(Role::Author).await?;
    let news = create!(Category::factory() { name: "News" }).recycle(&forge).await?;
    let post = create!(Post::factory() {
        user: &ann,
        category: &news,
        title: "Zig 0.15 lands",
        excerpt: "What the release changes for the build system",
    })
    .recycle(&forge)
    .await?;
    let loft = create!(Venue::factory() { name: "Release Loft", city: "Hanoi" }).await?;
    let meetup = create!(Meetup::factory() { title: "Release party", venue: &loft }).await?;

    let search = app
        .halogen::<User>()
        .tenant(&forge)
        .global_search("release")
        .acting_as_past_challenge(&editor)
        .await
        .assert_global_search();
    assert_eq!(search.resources(), ["posts", "meetups", "venues"]);
    // Each group is headed as the sidebar names its resource.
    let headings: Vec<&str> = search.groups().iter().map(|group| group.label.as_str()).collect();
    assert_eq!(headings, ["Posts", "Meetups", "Venues"]);
    // The excerpt matched: the post is found whatever its title says.
    search
        .assert_global_search_result_url::<PostResource, _>(post.id, ResourcePage::View(&post.id))
        .assert_global_search_result_url::<VenueResource, _>(loft.id, ResourcePage::View(&loft.id))
        // Meetups have no View page, so the result opens the meetup to edit.
        .assert_global_search_result_url::<MeetupResource, _>(meetup.id, ResourcePage::Edit(&meetup.id));
    let details = |slug: &str| -> Vec<(String, String)> {
        let group = search
            .groups()
            .iter()
            .find(|group| group.resource.as_deref() == Some(slug))
            .unwrap();
        group.results[0]
            .details
            .iter()
            .map(|detail| (detail.label.clone(), detail.value.clone()))
            .collect()
    };
    assert_eq!(
        details("posts"),
        [
            ("Author".to_owned(), ann.name.clone()),
            ("Category".to_owned(), "News".to_owned())
        ]
    );
    let meetup_details = details("meetups");
    assert_eq!(meetup_details[0], ("Venue".to_owned(), "Release Loft".to_owned()));
    assert_eq!(meetup_details[1].0, "Date");
    Ok(())
}

#[laravel::test]
async fn a_writer_finds_only_their_own_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = staff(Role::Author).await?;
    let bao = staff(Role::Author).await?;
    let mine = create!(Post::factory() { user: &ann, title: "Release notes, the draft" })
        .recycle(&forge)
        .await?;
    let theirs = create!(Post::factory() { user: &bao, title: "Release notes, the other draft" })
        .recycle(&forge)
        .await?;

    app.halogen::<User>()
        .tenant(&forge)
        .global_search("release notes")
        .acting_as_past_challenge(&ann)
        .await
        .assert_global_search()
        .assert_global_search_result_url::<PostResource, _>(mine.id, ResourcePage::View(&mine.id))
        .assert_global_search_result_missing::<PostResource>(theirs.id);
    Ok(())
}

#[laravel::test]
async fn a_vietnamese_editor_reads_the_details_in_vietnamese(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).editor() { locale: "vi" }).await?;
    create!(Post::factory() { user: &minh, title: "Release notes in Vietnamese" })
        .recycle(&forge)
        .await?;

    let search = app
        .halogen::<User>()
        .tenant(&forge)
        .global_search("release notes")
        .acting_as_past_challenge(&minh)
        .await
        .assert_global_search();
    let group = search
        .groups()
        .iter()
        .find(|group| group.resource.as_deref() == Some("posts"))
        .unwrap();
    let details: Vec<(&str, &str)> = group.results[0]
        .details
        .iter()
        .map(|detail| (detail.label.as_str(), detail.value.as_str()))
        .collect();
    assert_eq!(
        details,
        [("Tác giả", minh.name.as_str()), ("Chuyên mục", "Chưa phân loại")]
    );
    Ok(())
}

#[laravel::test]
async fn a_contributor_s_post_opens_to_edit_as_their_policy_denies_its_view(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let cam = staff(Role::Contributor).await?;
    let post = create!(Post::factory() { user: &cam, title: "Release engineering at a small magazine" })
        .recycle(&forge)
        .await?;

    app.halogen::<User>()
        .tenant(&forge)
        .global_search("release")
        .acting_as_past_challenge(&cam)
        .await
        .assert_global_search()
        .assert_global_search_result_url::<PostResource, _>(post.id, ResourcePage::Edit(&post.id));
    Ok(())
}

#[laravel::test]
async fn subscribers_are_searched_only_for_the_community_team(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let reader = create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;

    let queries = Queries::matching(|sql| names(sql, "subscribers"));
    app.halogen::<User>()
        .tenant(&forge)
        .global_search("ann")
        .acting_as_past_challenge(&masthead.viewer)
        .await
        .assert_global_search()
        .assert_global_search_group_missing::<SubscriberResource>();
    assert_eq!(queries.count(), 0, "a viewer's search queried the subscribers");

    app.halogen::<User>()
        .tenant(&forge)
        .global_search("ann")
        .acting_as_past_challenge(&masthead.moderator)
        .await
        .assert_global_search()
        .assert_global_search_result_url::<SubscriberResource, _>(reader.id, ResourcePage::View(&reader.id))
        // Moderators have no staff list.
        .assert_global_search_group_missing::<StaffResource>();
    Ok(())
}

#[laravel::test]
async fn an_editor_finds_a_slot_of_a_programme_under_its_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi #12" }).await?;
    let slot = create!(AgendaItem::factory() { meetup: &meetup, title: "Async traits in practice" }).await?;

    let search = app
        .halogen::<User>()
        .tenant(&forge)
        .global_search("async traits")
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_global_search();
    // A slot has no View page, so the result opens it to edit, under its meetup's path.
    search.assert_global_search_result_url::<AgendaItemResource, _>(slot.id, ResourcePage::Edit(&slot.id));
    let group = search
        .groups()
        .iter()
        .find(|group| group.resource.as_deref() == Some("agenda-items"))
        .unwrap();
    let result = &group.results[0];
    let path = format!("/meetups/{}/agenda-items/{}/edit", meetup.id, slot.id);
    assert!(
        result.url.ends_with(&path),
        "expected {path}, the slot links to {}",
        result.url
    );
    let details: Vec<(&str, &str)> = result
        .details
        .iter()
        .map(|detail| (detail.label.as_str(), detail.value.as_str()))
        .collect();
    assert_eq!(details, [("Meetup", "Rust Hanoi #12")]);

    // The programme is the editors': the moderator who runs the meetup finds none of its slots.
    app.halogen::<User>()
        .tenant(&forge)
        .global_search("async traits")
        .acting_as_past_challenge(&masthead.moderator)
        .await
        .assert_global_search()
        .assert_global_search_group_missing::<AgendaItemResource>();
    Ok(())
}

#[laravel::test]
async fn staff_are_found_by_name_or_email(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let dana =
        create!(User::factory().has(User::publications, &forge) { name: "Dana Pham", email: "dana@theforge.example", role: Role::Editor }).await?;

    for search in ["pham", "dana@theforge"] {
        app.halogen::<User>()
            .tenant(&forge)
            .global_search(search)
            .acting_as_past_challenge(&admin)
            .await
            .assert_global_search()
            .assert_global_search_result_url::<StaffResource, _>(dana.id, ResourcePage::View(&dana.id));
    }
    Ok(())
}

#[laravel::test]
async fn an_empty_search_finds_nothing_without_a_query(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Post::factory() { user: &editor, title: "Anything" })
        .recycle(&forge)
        .await?;

    let queries = Queries::matching(|sql| names(sql, "posts"));
    let search = app
        .halogen::<User>()
        .tenant(&forge)
        .global_search("   ")
        .acting_as_past_challenge(&editor)
        .await
        .assert_global_search();
    assert!(search.groups().is_empty());
    assert_eq!(queries.count(), 0);
    Ok(())
}

#[laravel::test]
async fn the_sixty_first_search_in_a_minute_is_throttled(app: Application) -> laravel::Result<()> {
    // The minute stays still, however long a loaded machine takes for the sixty searches.
    app.freeze_time();
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for _ in 0..60 {
        app.halogen::<User>()
            .tenant(&forge)
            .global_search("")
            .acting_as_past_challenge(&editor)
            .await
            .assert_ok();
    }
    app.halogen::<User>()
        .tenant(&forge)
        .global_search("")
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(429);

    // Each staff member has their own minute.
    let colleague = staff(Role::Editor).await?;
    app.halogen::<User>()
        .tenant(&forge)
        .global_search("")
        .acting_as_past_challenge(&colleague)
        .await
        .assert_ok();
    Ok(())
}

fn searching_for_phrases() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().without_split_global_search_terms());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = searching_for_phrases)]
async fn a_panel_may_search_for_the_whole_phrase(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Venue::factory() { name: "Release Loft", city: "Hanoi" }).await?;

    for (typed, found) in [("release loft", 1), ("loft release", 0)] {
        let search = app
            .halogen::<User>()
            .tenant(&forge)
            .global_search(typed)
            .acting_as_past_challenge(&editor)
            .await
            .assert_global_search();
        assert_eq!(search.resources().len(), found, "{typed}");
    }
    Ok(())
}
