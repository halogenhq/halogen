import { n as e, t } from "./place-map.js";
// src/maps-picker.js
var n = 0, r = class extends HTMLElement {
	#e = this.attachShadow({ mode: "open" });
	#t = document.createElement("div");
	#n = document.createElement("p");
	#r = document.createElement("p");
	#i;
	#a;
	#o;
	#s;
	#c;
	constructor() {
		super(), this.#t.className = "halogen-maps-canvas", this.#t.setAttribute("role", "region"), this.#n.id = `halogen-maps-keys-${++n}`, this.#n.hidden = !0, this.#r.className = "sr-only", this.#r.setAttribute("role", "status");
		let e = this.#e.appendChild(document.createElement("div"));
		e.setAttribute("role", "group"), e.setAttribute("aria-labelledby", "label"), e.part = "group", e.innerHTML = "<div id=\"label\" part=\"label\"></div><slot></slot><div part=\"inputs\"></div>";
	}
	set props(e) {
		let t = JSON.stringify(e) !== JSON.stringify(this.#i);
		this.#i = e, t && this.#m();
	}
	set component(e) {
		let t = this.#d();
		this.#a = e, this.#d() !== t && this.#m();
	}
	set form(e) {
		e !== this.#o && (this.#o = e, this.#m());
	}
	set slotNames(e) {
		this.#e.querySelector("[part=inputs]").replaceChildren(...e.map((e) => Object.assign(document.createElement("slot"), { name: e })));
	}
	connectedCallback() {
		this.contains(this.#t) || this.append(this.#t, this.#n, this.#r), this.#m();
	}
	disconnectedCallback() {
		this.#l();
	}
	#l() {
		this.#c?.(), this.#s?.remove(), this.#c = this.#s = void 0, this.#t.replaceChildren();
	}
	#u(e) {
		return this.#a?.children.find((t) => t.name === e);
	}
	#d() {
		let e = (e) => e && !e.disabled && !e.readOnly;
		return !!this.#o && this.#o.operation !== "view" && !!this.#i && e(this.#u(this.#i.latitude)) && e(this.#u(this.#i.longitude));
	}
	#f() {
		return e(this.#o?.get(this.#i.latitude), this.#o?.get(this.#i.longitude));
	}
	#p(e, t) {
		this.#o.set(e, this.#u(e).type === "number" ? t : String(t));
	}
	#m() {
		if (!this.isConnected || !this.#i) return;
		this.#l();
		let { label: e, latitude: n, longitude: r, map: i } = this.#i, a = this.#d();
		this.#e.querySelector("[part=label]").textContent = e, this.#t.setAttribute("aria-label", a ? i.labels.pick : i.labels.map), this.#n.textContent = i.labels.keys, a ? this.#t.setAttribute("aria-describedby", this.#n.id) : this.#t.removeAttribute("aria-describedby"), this.#s = new t(this.#t, i, this.#f(), a ? ({ lat: t, lng: i }) => {
			this.#p(n, t), this.#p(r, i), this.#r.textContent = `${e}: ${t}, ${i}`;
		} : void 0), this.#c = this.#o?.subscribe(() => this.#s.show(this.#f()));
	}
};
customElements.define("maps-picker", r);
