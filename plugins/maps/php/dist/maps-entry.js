import { n, t } from "./place-map.js";
// src/maps-entry.js
var e = class extends HTMLElement {
	#e = document.createElement("div");
	#t;
	#n = null;
	#r;
	constructor() {
		super(), this.#e.className = "halogen-maps-canvas", this.#e.setAttribute("role", "region");
	}
	set props(n) {
		JSON.stringify(n) !== JSON.stringify(this.#t) && (this.#t = n, this.#a());
	}
	set value(n) {
		JSON.stringify(n) !== JSON.stringify(this.#n) && (this.#n = n, this.#a());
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
		let e = n(this.#n?.lat, this.#n?.lng);
		if (!e) {
			let n = document.createElement("span");
			n.className = "text-muted-foreground", n.textContent = this.#t.none, this.replaceChildren(n);
			return;
		}
		let r = document.createElement("a");
		r.className = "relative hit-area w-fit underline underline-offset-4", r.href = this.#t.link.replaceAll("{lat}", e.lat).replaceAll("{lng}", e.lng), r.target = "_blank", r.rel = "noreferrer", r.dir = "ltr", r.textContent = `${e.lat}, ${e.lng}`, this.#e.setAttribute("aria-label", this.#t.map.labels.map), this.replaceChildren(this.#e, r), this.#r = new t(this.#e, this.#t.map, e);
	}
};
customElements.define("maps-entry", e);
