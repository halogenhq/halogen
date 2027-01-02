import { HALOGEN_CHANGE as e } from "@halogenhq/core";
import { a, c, i, l, o, r, s, t, u } from "./icons.js";
import { n, t as d } from "./camera.js";
// ../../../node_modules/lit-html/directive-helpers.js
var { I: f } = u, p = {}, m = (e, a = p) => e._$AH = a, 
// ../../../node_modules/lit-html/directives/live.js
h = r(class extends i {
	constructor(e) {
		if (super(e), e.type !== a.PROPERTY && e.type !== a.ATTRIBUTE && e.type !== a.BOOLEAN_ATTRIBUTE) throw Error("The `live` directive is not allowed on child or event bindings");
		if (e.strings !== void 0) throw Error("`live` bindings can only contain a single expression");
	}
	render(e) {
		return e;
	}
	update(e, [i]) {
		if (i === c || i === s) return i;
		let l = e.element, o = e.name;
		if (e.type === a.PROPERTY) {
			if (i === l[o]) return c;
		} else if (e.type === a.BOOLEAN_ATTRIBUTE) {
			if (!!i === l.hasAttribute(o)) return c;
		} else if (e.type === a.ATTRIBUTE && l.getAttribute(o) === i + "") return c;
		return m(e), i;
	}
}), 
// ../../../node_modules/lucide-static/dist/esm/icons/camera.mjs
g = "\n<svg\n  class=\"lucide lucide-camera\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M13.997 4a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 1.759-1.048l.489-.904A2 2 0 0 1 10.004 4z\" />\n  <circle cx=\"12\" cy=\"13\" r=\"3\" />\n</svg>\n", 
// src/barcodes-input.js
_ = /* @__PURE__ */ new Set([
	"ean_13",
	"ean_8",
	"upc_a",
	"upc_e",
	"itf_14"
]), v = ":is(input:not([type=hidden], [type=checkbox], [type=radio], [type=file], [readonly]), textarea:not([readonly]), select):enabled", y = class extends o {
	static properties = {
		props: { attribute: !1 },
		value: { attribute: !1 },
		controlId: { attribute: !1 },
		describedBy: { attribute: !1 },
		error: { attribute: !1 },
		disabled: { attribute: !1 },
		_isCameraOn: { state: !0 },
		_hasCameraFailed: { state: !0 },
		_read: { state: !0 }
	};
	constructor() {
		super(), this.props = void 0, this.value = null, this.controlId = "", this.describedBy = void 0, this.error = void 0, this.disabled = !1, this._isCameraOn = !1, this._hasCameraFailed = !1, this._read = "";
	}
	createRenderRoot() {
		return this;
	}
	render() {
		let e = this.disabled || !d() ? null : this.props?.camera;
		return l`
            <div class="relative">
                <input
                    type="text"
                    id=${this.controlId || s}
                    class="halogen-input ${e ? "pe-9! pointer-coarse:pe-11!" : ""}"
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    inputmode=${_.has(this.props?.format) ? "numeric" : s}
                    aria-describedby=${this.describedBy || s}
                    aria-invalid=${this.error ? "true" : s}
                    ?disabled=${this.disabled}
                    .value=${h(this.value ?? "")}
                    @input=${({ target: e }) => this.#r(e.value)}
                    @keydown=${this.#i}
                />
                ${e ? l`<button
                              type="button"
                              class="absolute inset-y-0 end-0 flex w-9 items-center justify-center rounded-lg text-muted-foreground hover:text-foreground! focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring pointer-coarse:w-11"
                              aria-label=${e.use}
                              title=${e.use}
                              aria-expanded=${this._isCameraOn ? "true" : "false"}
                              @click=${this.#e}
                          >
                              ${t(g)}
                          </button>` : s}
            </div>
            ${e && this._isCameraOn ? l`<barcodes-camera
                          class="mt-2 block"
                          .labels=${e}
                          .formats=${[this.props.format]}
                          @barcodes-read=${({ detail: e }) => this.#n(e)}
                          @barcodes-stop=${this.#t}
                      ></barcodes-camera>` : s}
            ${e ? l`<p
                          role="status"
                          class=${this._hasCameraFailed ? "mt-2 text-sm text-destructive" : "sr-only"}
                      >
                          ${this._hasCameraFailed ? e.failed : this._read}
                      </p>` : s}
        `;
	}
	async #e() {
		this._isCameraOn ? this._isCameraOn = !1 : (this._read = "", this._isCameraOn = await n(), this._hasCameraFailed = !this._isCameraOn);
	}
	#t() {
		this._isCameraOn = !1, this.querySelector("button")?.focus();
	}
	#n(e) {
		this.#r(e), this._read = e, this.#t();
	}
	#r(a) {
		this.value = a || null, this.dispatchEvent(new CustomEvent(e, {
			bubbles: !0,
			detail: this.value
		}));
	}
	#i(e) {
		let { key: a, target: c, isComposing: i, ctrlKey: l, metaKey: o } = e;
		if (a !== "Enter" || i || l || o) return;
		e.preventDefault();
		let r = c.value.trim();
		r !== c.value && this.#r(r);
		let s = [...c.form?.querySelectorAll(v) ?? []].filter((e) => e === c || e.checkVisibility?.({ visibilityProperty: !0 }) !== !1), t = s[s.indexOf(c) + 1];
		t ? t.focus() : c.select();
	}
};
customElements.define("barcodes-input", y);
