import { n as e, t } from "./place-map.js";
// src/maps-entry.js
var n = class extends HTMLElement {
	#e = document.createElement("div");
	#t;
	#n = null;
	#r;
	constructor() {
		super(), this.#e.className = "halogen-maps-canvas", this.#e.setAttribute("role", "region");
	}
	set props(e) {
		JSON.stringify(e) !== JSON.stringify(this.#t) && (this.#t = e, this.#a());
	}
	set value(e) {
		JSON.stringify(e) !== JSON.stringify(this.#n) && (this.#n = e, this.#a());
	}
	connectedCallback() {
		this.#a();
	}
	disconnectedCallback() {
		this.#i();
	}
	#i() {
		this.#r?.remove(), this.#r = void 0, this.#e.replaceChildren();
	}
	#a() {
		if (!this.isConnected || !this.#t) return;
		this.#i();
		let n = e(this.#n?.lat, this.#n?.lng);
		if (!n) {
			let e = document.createElement("span");
			e.className = "text-muted-foreground", e.textContent = this.#t.none, this.replaceChildren(e);
			return;
		}
		let r = document.createElement("a");
		r.className = "relative hit-area w-fit underline underline-offset-4", r.href = this.#t.link.replaceAll("{lat}", n.lat).replaceAll("{lng}", n.lng), r.target = "_blank", r.rel = "noreferrer", r.dir = "ltr", r.textContent = `${n.lat}, ${n.lng}`, this.#e.setAttribute("aria-label", this.#t.map.labels.map), this.replaceChildren(this.#e, r), this.#r = new t(this.#e, this.#t.map, n);
	}
};
customElements.define("maps-entry", n);
