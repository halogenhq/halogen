import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
// resources/svelte/components/map-link.svelte
var t = e.from_html("<a target=\"_blank\" rel=\"noreferrer\" class=\"relative hit-area underline underline-offset-4\"><!></a>");
function n(n, r) {
	e.push(r, !0);
	var i = t(), a = e.child(i);
	e.snippet(a, () => r.children), e.reset(i), e.template_effect(() => e.set_attribute(i, "href", `https://www.openstreetmap.org/?mlat=${r.location.lat ?? ""}&mlon=${r.location.lng ?? ""}#map=${r.zoom ?? ""}/${r.location.lat ?? ""}/${r.location.lng ?? ""}`)), e.append(n, i), e.pop();
}
export { n as t };
