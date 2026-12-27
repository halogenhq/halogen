import { n as e, t } from "./place-map.js";
// src/maps-picker.js
var n = 0, r = class extends HTMLElement {
	#e = this.attachShadow({ mode: "open" });
	#t = document.createElement("div");
	#n = document.createElement("p");
	#r;
	#i;
	#a;
	#o;
	#s;
	constructor() {
		super(), this.#t.className = "halogen-maps-canvas", this.#t.setAttribute("role", "region"), this.#n.id = `halogen-maps-keys-${++n}`, this.#n.hidden = !0;
		let e = this.#e.appendChild(document.createElement("div"));
		e.setAttribute("role", "group"), e.setAttribute("aria-labelledby", "label"), e.part = "group", e.innerHTML = "<div id=\"label\" part=\"label\"></div><slot></slot><div part=\"inputs\"></div>";
	}
	set props(e) {
		let t = JSON.stringify(e) !== JSON.stringify(this.#r);
		this.#r = e, t && this.#p();
	}
	set component(e) {
		let t = this.#u();
		this.#i = e, this.#u() !== t && this.#p();
	}
	set form(e) {
		e !== this.#a && (this.#a = e, this.#p());
	}
	set slotNames(e) {
		this.#e.querySelector("[part=inputs]").replaceChildren(...e.map((e) => Object.assign(document.createElement("slot"), { name: e })));
	}
	connectedCallback() {
		this.contains(this.#t) || this.append(this.#t, this.#n), this.#p();
	}
	disconnectedCallback() {
		this.#c();
	}
	#c() {
		this.#s?.(), this.#o?.remove(), this.#s = this.#o = void 0, this.#t.replaceChildren();
	}
	#l(e) {
		return this.#i?.children.find((t) => t.name === e);
	}
	#u() {
		let e = (e) => e && !e.disabled && !e.readOnly;
		return !!this.#a && this.#a.operation !== "view" && !!this.#r && e(this.#l(this.#r.latitude)) && e(this.#l(this.#r.longitude));
	}
	#d() {
		return e(this.#a?.get(this.#r.latitude), this.#a?.get(this.#r.longitude));
	}
	#f(e, t) {
		this.#a.set(e, this.#l(e).type === "number" ? t : String(t));
	}
	#p() {
		if (!this.isConnected || !this.#r) return;
		this.#c();
		let { label: e, latitude: n, longitude: r, map: i } = this.#r, a = this.#u();
		this.#e.querySelector("[part=label]").textContent = e, this.#t.setAttribute("aria-label", a ? i.labels.pick : i.labels.map), this.#n.textContent = i.labels.keys, a ? this.#t.setAttribute("aria-describedby", this.#n.id) : this.#t.removeAttribute("aria-describedby"), this.#o = new t(this.#t, i, this.#d(), a ? ({ lat: e, lng: t }) => {
			this.#f(n, e), this.#f(r, t);
		} : void 0), this.#s = this.#a?.subscribe(() => this.#o.show(this.#d()));
	}
};
customElements.define("maps-picker", r);
