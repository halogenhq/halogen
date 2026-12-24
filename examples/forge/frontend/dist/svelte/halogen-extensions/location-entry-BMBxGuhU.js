import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { t } from "./place-link-DfJrj3F7.js";
// resources/svelte/components/location-entry.svelte
function n(n, r) {
	e.push(r, !0), t(n, {
		get location() {
			return r.value;
		},
		get zoom() {
			return r.component.props.zoom;
		},
		get openMap() {
			return r.component.props.openMap;
		},
		get noLocation() {
			return r.component.props.noLocation;
		}
	}), e.pop();
}
export { n as default };
