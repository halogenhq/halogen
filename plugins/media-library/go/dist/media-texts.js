import { HALOGEN_CHANGE as e } from "@halogenhq/core";
import { _ as t, g as a, i, n, o, r, y as s } from "./words.js";
// src/media-texts.js
var c = class extends a {
	static properties = {
		props: { attribute: !1 },
		value: { attribute: !1 },
		controlId: { attribute: !1 },
		describedBy: { attribute: !1 },
		error: { attribute: !1 },
		disabled: { attribute: !1 }
	};
	constructor() {
		super(), this.props = void 0, this.value = null, this.controlId = "", this.describedBy = void 0, this.error = void 0, this.disabled = !1;
	}
	createRenderRoot() {
		return this;
	}
	render() {
		let { props: e, value: a } = this;
		if (!e) return t;
		let c = r(e.properties, a ?? {}, !!a?.mimeType?.startsWith("image/"));
		return s`
            <div class="flex flex-col gap-4">
                ${i({
			id: this.controlId || "media-texts",
			controlId: this.controlId,
			describedBy: this.describedBy ?? void 0,
			isInvalid: !!this.error,
			fields: c,
			texts: o(c, a ?? {}),
			languages: e.languages,
			t: n(e.labels),
			disabled: this.disabled,
			onChange: (e) => this.#e(e(o(c, this.value ?? {})))
		})}
            </div>
        `;
	}
	#e(t) {
		this.value = {
			...this.value,
			...t
		}, this.dispatchEvent(new CustomEvent(e, {
			detail: this.value,
			bubbles: !0
		}));
	}
};
customElements.define("media-library-texts", c);
export { c as MediaTexts };
