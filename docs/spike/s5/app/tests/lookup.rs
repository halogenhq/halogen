//! The builders find the related resource by the related model, and the relation's name through
//! the names the resource macro emits.

use std::any::TypeId;

use app::generated::relation_names;
use app::models::{Comment, Post, User};
use halogen_relations::{Panel, RelationManager, RelationName, SelectFilter, TextColumn};

fn panel() -> Panel {
    Panel::new([
        (TypeId::of::<User>(), "users"),
        (TypeId::of::<Post>(), "posts"),
        (TypeId::of::<Comment>(), "comments"),
    ])
}

#[test]
fn a_count_column_is_named_after_its_relation_and_finds_the_related_resource() {
    let column = TextColumn::<Post>::count(Post::comments);
    let relation = column.relation().expect("a count column has a relation");

    assert_eq!(relation.related, TypeId::of::<Comment>());
    assert_eq!(panel().related_resource(relation), Some("comments"));
    assert_eq!(column.attribute(&relation_names()).as_deref(), Some("comments_count"));
    assert_eq!(
        TextColumn::<Post>::new(Post::title).attribute(&[]).as_deref(),
        Some("title")
    );
}

#[test]
fn a_relationship_filter_finds_the_related_resource_by_model() {
    let filter = SelectFilter::<Post>::relationship(Post::user, User::name);

    assert_eq!(panel().related_resource(filter.relation), Some("users"));
    assert_eq!(RelationName::find(&relation_names(), filter.relation), Some("user"));
    assert_eq!(filter.title, "name");
}

#[test]
fn a_relation_manager_finds_the_related_resource_by_model() {
    let manager = RelationManager::<User, _>::new(User::posts);

    assert_eq!(panel().related_resource(manager.relation), Some("posts"));
    assert_eq!(RelationName::find(&relation_names(), manager.relation), Some("posts"));
}

#[test]
fn a_relation_the_resource_did_not_name_has_no_name() {
    let relation = TextColumn::<Comment>::count(Comment::post)
        .relation()
        .expect("a relation");

    assert_eq!(RelationName::find(&relation_names(), relation), None);
    assert_eq!(panel().related_resource(relation), Some("posts"));
}
