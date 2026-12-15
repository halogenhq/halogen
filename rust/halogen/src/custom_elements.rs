/// The target of an asset module whose components are custom elements, which the panel loads on
/// every renderer: `AssetModule::new::<CustomElements>(url)` or
/// `AssetModule::embedded::<CustomElements>(namespace, files, path)`.
#[derive(Debug, Clone, Copy)]
pub struct CustomElements;
