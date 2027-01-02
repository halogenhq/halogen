import { t } from "./draw.js";
// src/barcodes-image.js
var e = class extends HTMLElement {
	static observedAttributes = [
		"value",
		"format",
		"without-text"
	];
	#e;
	#t;
	#n = "";
	set props(t) {
		this.#e = t, this.#r();
	}
	set value(t) {
		this.#t = t, this.#r();
	}
	connectedCallback() {
		this.#r();
	}
	attributeChangedCallback() {
		this.#r();
	}
	#r() {
		if (!this.isConnected) return;
		let e = String(this.#t ?? this.getAttribute("value") ?? ""), n = this.#e?.format ?? this.getAttribute("format") ?? "code_128", r = this.#e?.hasText ?? !this.hasAttribute("without-text"), i = this.column ? 1 : 2, a = JSON.stringify([
			e,
			n,
			r,
			i
		]);
		if (a !== this.#n && (this.#n = a, this.textContent = "", e !== "")) try {
			let { svg: a, width: o, height: s } = t({
				code: e,
				format: n,
				hasText: r
			});
			this.innerHTML = a;
			let c = this.firstElementChild;
			c.setAttribute("width", String(o * i)), c.setAttribute("height", String(s * i)), c.setAttribute("role", "img"), c.setAttribute("aria-label", e);
		} catch {
			this.textContent = e;
		}
	}
};
customElements.define("barcodes-image", e);
