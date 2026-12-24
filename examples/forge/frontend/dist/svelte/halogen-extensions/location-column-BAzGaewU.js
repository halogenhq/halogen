import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { t } from "./map-link-BEiOT2lF.js";
// resources/svelte/components/location-column.svelte
var n = e.from_html("<span class=\"text-muted-foreground\">—</span>");
function r(r, i) {
	e.push(i, !0);
	var a = e.comment(), o = e.first_child(a), s = (n) => {
		t(n, {
			get location() {
				return i.value;
			},
			get zoom() {
				return i.column.props.zoom;
			},
			children: (t, n) => {
				e.next();
				var r = e.text();
				e.template_effect((t, n) => e.set_text(r, `${t ?? ""}, ${n ?? ""}`), [() => i.value.lat.toFixed(4), () => i.value.lng.toFixed(4)]), e.append(t, r);
			},
			$$slots: { default: !0 }
		});
	}, c = (t) => {
		var r = n();
		e.append(t, r);
	};
	e.if(o, (e) => {
		i.value ? e(s) : e(c, -1);
	}), e.append(r, a), e.pop();
}
export { r as default };
