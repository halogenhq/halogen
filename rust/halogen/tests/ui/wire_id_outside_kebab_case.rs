use halogen::widgets::Widget;

#[derive(halogen::Action)]
#[action(id = "Publish_Now")]
pub struct PublishNow;

#[derive(halogen::Action)]
pub struct Café;

#[derive(Widget)]
#[widget(name = "Posts Overview")]
pub struct PostsOverview;

fn main() {}
