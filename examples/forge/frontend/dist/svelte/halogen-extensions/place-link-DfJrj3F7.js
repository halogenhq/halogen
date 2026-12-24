import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { t } from "./map-link-BEiOT2lF.js";
// resources/svelte/components/place-link.svelte
var n = e.from_html("<span class=\"text-muted-foreground\"> </span>");
function r(r, i) {
	e.push(i, !0);
	var a = e.comment(), o = e.first_child(a), s = (n) => {
		t(n, {
			get location() {
				return i.location;
			},
			get zoom() {
				return i.zoom;
			},
			children: (t, n) => {
				e.next();
				var r = e.text();
				e.template_effect((t) => e.set_text(r, t), [() => i.openMap.replace(":place", `${i.location.lat.toFixed(4)}, ${i.location.lng.toFixed(4)}`)]), e.append(t, r);
			},
			$$slots: { default: !0 }
		});
	}, c = (t) => {
		var r = n(), a = e.only_child(r, !0);
		e.template_effect(() => e.set_text(a, i.noLocation)), e.append(t, r);
	};
	e.if(o, (e) => {
		i.location ? e(s) : e(c, -1);
	}), e.append(r, a), e.pop();
}
export { r as t };
