// src/filled.js
var e = (e, t) => Object.hasOwn(e, t) ? e[t] : void 0, t = (e) => {
	let t = document.createElement("div");
	return t.textContent = e, t.innerHTML.replaceAll("\"", "&quot;");
};
function n(e, { subject: n, body: r, subjectSlot: i, bodySlot: a, nonce: o }) {
	let s = e.replaceAll(a, () => r).replaceAll(i, () => t(n)).replace(/<head[^>]*>/i, (e) => `${e}<base target="_blank">`);
	return o ? s.replace(/<style(?=[\s>])/gi, () => `<style nonce="${o}"`) : s;
}
// src/email-texts-preview.js
var r = 300, i = class extends HTMLElement {
	#e;
	#t = null;
	#n;
	#r;
	#i;
	#a;
	#o = "desktop";
	#s;
	#c;
	#l;
	set props(e) {
		JSON.stringify(e) !== JSON.stringify(this.#e) && (this.#e = e, this.#d());
	}
	set value(e) {
		JSON.stringify(e) !== JSON.stringify(this.#t) && (this.#t = e, this.#d());
	}
	set component(e) {
		let t = this.#n?.label;
		this.#n = e, e?.label !== t && this.#d();
	}
	set form(e) {
		e !== this.#r && (this.#r = e, this.#d());
	}
	connectedCallback() {
		this.#d();
	}
	disconnectedCallback() {
		this.#u();
	}
	#u() {
		this.#i?.(), clearTimeout(this.#a), this.#i = this.#a = this.#s = this.#c = this.#l = void 0;
	}
	#d() {
		if (!this.isConnected || !this.#e) return;
		this.#u();
		let { labels: e } = this.#e;
		if (!this.#t?.frame) {
			let t = document.createElement("p");
			t.className = "text-sm text-muted-foreground", t.textContent = e.failed, this.replaceChildren(t);
			return;
		}
		let t = document.createElement("p");
		t.className = "halogen-email-subject";
		let n = document.createElement("span");
		n.className = "text-muted-foreground", n.textContent = `${e.subject}: `, this.#s = document.createElement("span"), t.append(n, this.#s);
		let i = document.createElement("div");
		i.className = "halogen-email-bar", i.append(t, this.#f()), this.#c = document.createElement("iframe"), this.#c.title = this.#n?.label ?? "", this.#c.setAttribute("sandbox", ""), this.#c.dataset.width = this.#o;
		let a = document.createElement("div");
		a.className = "halogen-email-stage", a.append(this.#c), this.replaceChildren(i, a), this.#m(), this.#i = this.#r?.subscribe(() => {
			clearTimeout(this.#a), this.#a = setTimeout(() => this.#m(), r);
		});
	}
	#f() {
		let { labels: e } = this.#e, t = document.createElement("div");
		t.className = "halogen-email-widths", t.setAttribute("role", "group"), t.setAttribute("aria-label", e.width);
		let n = ["desktop", "phone"].map((t) => {
			let r = document.createElement("button");
			return r.type = "button", r.textContent = e[t], r.setAttribute("aria-pressed", String(t === this.#o)), r.addEventListener("click", () => {
				this.#o = this.#c.dataset.width = t;
				for (let e of n) e.setAttribute("aria-pressed", String(e === r));
			}), r;
		});
		return t.append(...n), t;
	}
	#p(e) {
		let t = this.#r?.get(e);
		return typeof t == "string" ? t : this.#t[e];
	}
	#m() {
		let { values: t, frame: r } = this.#t, i = function(t, n) {
			return t.replace(/\{\{ *([^{}]*[^{} ]) *\}\}/g, (t, r) => e(n, r)?.text ?? t).replace(/\s+/g, " ").trim();
		}(this.#p("subject"), t);
		this.#s.textContent = i;
		let a = n(r, {
			subject: i,
			body: function(t, n) {
				let r = new DOMParser().parseFromString(t, "text/html");
				for (let t of r.querySelectorAll("span[data-type=\"mergeTag\"]")) {
					let i = t.getAttribute("data-id") ?? "", a = e(n, i);
					if (a?.html === void 0) {
						t.replaceWith(a?.text ?? `{{ ${i} }}`);
						continue;
					}
					let o = r.createElement("template");
					o.innerHTML = a.html, (t.parentElement?.localName === "p" && t.parentElement.childNodes.length === 1 ? t.parentElement : t).replaceWith(o.content);
				}
				return r.body.innerHTML;
			}(this.#p("body"), t),
			subjectSlot: this.#e.subjectSlot,
			bodySlot: this.#e.bodySlot,
			nonce: document.querySelector("meta[property=\"csp-nonce\"]")?.nonce
		});
		a !== this.#l && (this.#c.srcdoc = this.#l = a);
	}
};
customElements.define("email-texts-preview", i);
