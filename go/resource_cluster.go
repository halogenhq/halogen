package halogen

// Cluster puts the resource in c: its pages live under the cluster's path,
// as website/redirects, its item shows in the cluster's sub-navigation in
// place of the sidebar, and its pages' breadcrumbs start with the cluster's.
// A plugin's resource joins the host's cluster the same way, when the host
// hands the plugin its cluster. A nested resource, whose pages live under
// its parent record, can't join one.
func (r *Resource[M, U]) Cluster(c *Cluster) *Resource[M, U] {
	r.in = c

	return r
}

// cluster returns the cluster that the resource joins, or nil.
func (r *Resource[M, U]) cluster() *Cluster {
	return r.in
}
