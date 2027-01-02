import { cspNonce as e } from "@halogenhq/core";
import { l as t, n, o, s, t as a } from "./icons.js";
import { t as r } from "./draw.js";
import { i, n as c, t as l } from "./words.js";
// ../../../node_modules/lucide-static/dist/esm/icons/chevron-down.mjs
var u = "\n<svg\n  class=\"lucide lucide-chevron-down\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m6 9 6 6 6-6\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/printer.mjs
d = "\n<svg\n  class=\"lucide lucide-printer\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2\" />\n  <path d=\"M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6\" />\n  <rect x=\"6\" y=\"14\" width=\"12\" height=\"8\" rx=\"1\" />\n</svg>\n", 
// src/sheets.js
f = ({ columns: e, rows: t }) => e * t, p = ({ height: e }) => Math.min(Math.max(e * .1, 1.8), 4), 
// src/barcodes-labels.js
m = class extends o {
	static properties = {
		props: { attribute: !1 },
		_size: { state: !0 },
		_copies: { state: !0 },
		_isByQuantity: { state: !0 },
		_start: { state: !0 }
	};
	#e = Object.assign(document.createElement("style"), { nonce: e ?? "" });
	#t = /* @__PURE__ */ new Map();
	constructor() {
		super(), this.props = void 0, this._size = 0, this._copies = 1, this._isByQuantity = !0, this._start = 1;
	}
	createRenderRoot() {
		return this;
	}
	connectedCallback() {
		super.connectedCallback(), document.head.append(this.#e);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.#e.remove();
	}
	get #n() {
		return this.props.sizes[this._size];
	}
	willUpdate(e) {
		this.props && ((e.has("props") || e.has("_size")) && this.#t.clear(), this.#e.textContent = function(e) {
			let { paperWidth: t, paperHeight: n, columns: o, width: s, height: a, top: r, left: i, columnGap: c, rowGap: l } = e;
			return `
@page { size: ${t}mm ${n}mm; margin: 0; }
.halogen-barcodes-sheet {
    width: ${t}mm;
    height: ${n}mm;
    padding: ${r}mm 0 0 ${i}mm;
    grid-template-columns: repeat(${o}, ${s}mm);
    grid-auto-rows: ${a}mm;
    gap: ${l}mm ${c}mm;
}
.halogen-barcodes-label { font-size: ${p(e)}mm; }
@media print { .halogen-barcodes-sheet { height: ${n - .1}mm; } }`;
		}(this.#n));
	}
	render() {
		if (!this.props) return s;
		let { labels: e, hasQuantities: n, skipped: o, mostLabels: r } = this.props, u = l(this.props.words), p = e.map((e) => ({
			label: e,
			copies: n && this._isByQuantity ? e.quantity : this._copies
		})), m = p.reduce((e, { copies: t }) => e + t, 0), v = m > r, y = v ? [] : function(e, t, n) {
			let o = [...Array(n - 1).fill(null), ...e.flatMap(({ label: e, copies: t }) => Array(t).fill(e))];
			if (o.length < n) return [];
			let s = f(t);
			return Array.from({ length: Math.ceil(o.length / s) }, (e, t) => o.slice(t * s, (t + 1) * s));
		}(p, this.#n, this._start), b = f(this.#n), x = "halogen-barcodes-labels";
		return t`
            <div class="flex flex-col gap-4">
                <div class="flex flex-wrap items-end gap-4">
                    ${g(`${x}-paper`, u("paper"), h(`${x}-paper`, this.#a, this.props.sizes.map(({ name: e }, n) => t`<option value=${n} ?selected=${n === this._size}>${e}</option>`)))}
                    ${n ? g(`${x}-copies`, u("copies"), h(`${x}-copies`, ({ target: e }) => this._isByQuantity = e.value === "quantity", t`<option value="quantity" ?selected=${this._isByQuantity}>
                                              ${u("byQuantity")}
                                          </option>
                                          <option value="one" ?selected=${!this._isByQuantity}>
                                              ${u("oneOfEach")}
                                          </option>`)) : g(`${x}-copies`, u("copies"), _(`${x}-copies`, this._copies, r, (e) => this._copies = e))}
                    ${b > 1 ? g(`${x}-start`, u("start"), _(`${x}-start`, this._start, b, (e) => this._start = e)) : s}
                    <button
                        type="button"
                        class="${c} ${i}"
                        ?disabled=${y.length === 0}
                        @click=${() => window.print()}
                    >
                        ${a(d)}${u("print")}
                    </button>
                </div>
                <div class="flex flex-col gap-1 text-sm text-muted-foreground">
                    <p role="status" class=${v ? "text-destructive" : s}>
                        ${v ? u("tooMany", { count: r }) : [u("labels", { count: m }), u("sheets", { count: y.length })].join(" · ")}
                    </p>
                    ${o > 0 ? t`<p>${u("skipped", { count: o })}</p>` : s}
                    <p>${u("scale")}</p>
                </div>
                ${y.length > 0 ? t`<div class="overflow-x-auto p-px" role="region" aria-label=${u("preview")} tabindex="0">
                              <div class="halogen-barcodes-sheets halogen-prints-alone">
                                  ${y.map((e) => this.#r(e))}
                              </div>
                          </div>` : s}
            </div>
        `;
	}
	#r(e) {
		return t`<div class="halogen-barcodes-sheet">
            ${e.map((e) => e ? t`<div
                          class="halogen-barcodes-label"
                          role="img"
                          aria-label=${[e.text, e.code].filter(Boolean).join(", ")}
                      >
                          ${e.text ? t`<span>${e.text}</span>` : s}${this.#i(e)}
                      </div>` : t`<div class="halogen-barcodes-label"></div>`)}
        </div>`;
	}
	#i({ code: e, text: t }) {
		let o = JSON.stringify([e, !!t]);
		if (!this.#t.has(o)) {
			let { format: s, hasText: a } = this.props, { svg: i } = r({
				code: e,
				format: s,
				hasText: a,
				ratio: ((e, t) => (e.width - 3) / Math.max(e.height - 3 - (t ? p(e) * 2.4 + 1 : 0), 1))(this.#n, !!t)
			});
			this.#t.set(o, n(i));
		}
		return this.#t.get(o);
	}
	#a({ target: e }) {
		this._size = Number(e.value), this._start = 1;
	}
}, h = (e, n, o) => t`
    <span class="relative block">
        <select id=${e} class="halogen-input appearance-none pe-8!" @change=${n}>
            ${o}
        </select>
        <span class="pointer-events-none absolute inset-y-0 end-2 flex items-center text-muted-foreground"
            >${a(u)}</span
        >
    </span>
`, g = (e, n, o) => t`
    <div class="flex min-w-32 flex-col gap-1.5">
        <label for=${e} class="text-sm font-medium">${n}</label>
        ${o}
    </div>
`, _ = (e, n, o, s) => t`<input
        type="number"
        id=${e}
        class="halogen-input"
        min="1"
        max=${o}
        .value=${String(n)}
        @change=${({ target: e }) => {
	let t = Math.min(Math.max(Math.trunc(e.valueAsNumber) || 1, 1), o);
	e.value = String(t), s(t);
}}
    />`;
customElements.define("barcodes-labels", m);
