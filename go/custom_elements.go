package halogen

// CustomElements is the target of an asset module whose components are the
// platform's custom elements, which every renderer hosts: the module
// registers each with registerHalogenElement(name, tag, load) from
// @halogenhq/core/registry, and the panel loads it whatever renders its
// pages, but a plugin's on a renderer that the plugin has a module of.
//
//	halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "redirects", dist, "redirects.js").
//		Components("RedirectsNotice")
//
// A component keeps its Go side, a custom entry or a render hook, with its
// props: the module that registers it decides whether a renderer's
// component or a custom element draws it, so a component moves between the
// two with no change in Go.
type CustomElements struct{}

// ID returns "", since custom elements are no renderer's.
func (CustomElements) ID() string {
	return ""
}
