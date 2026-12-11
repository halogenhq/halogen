use halogen::widgets::WidgetName;

pub struct PostsOverview;

fn name<W: WidgetName>() -> &'static str {
    W::NAME
}

fn main() {
    let _ = name::<PostsOverview>();
}
