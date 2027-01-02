import { HALOGEN_VISIT as e, requestJson as a } from "@halogenhq/core";
import { l, o, s, t } from "./icons.js";
import { n, t as i } from "./camera.js";
import { n as c, r, t as u } from "./words.js";
// ../../../node_modules/lucide-static/dist/esm/icons/scan-barcode.mjs
var d = "\n<svg\n  class=\"lucide lucide-scan-barcode\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M3 7V5a2 2 0 0 1 2-2h2\" />\n  <path d=\"M17 3h2a2 2 0 0 1 2 2v2\" />\n  <path d=\"M21 17v2a2 2 0 0 1-2 2h-2\" />\n  <path d=\"M7 21H5a2 2 0 0 1-2-2v-2\" />\n  <path d=\"M8 7v10\" />\n  <path d=\"M12 7v10\" />\n  <path d=\"M17 7v10\" />\n</svg>\n", 
// src/barcodes-scan.js
f = [
	"code_128",
	"ean_13",
	"ean_8",
	"upc_a",
	"upc_e",
	"itf_14",
	"code_39",
	"qr_code",
	"data_matrix"
], p = 0, m = class extends o {
	static properties = {
		props: { attribute: !1 },
		_code: { state: !0 },
		_found: { state: !0 },
		_isBusy: { state: !0 },
		_hasFailed: { state: !0 },
		_isCameraOn: { state: !0 },
		_hasCameraFailed: { state: !0 }
	};
	#e = `halogen-barcodes-scan-${++p}`;
	#t = 0;
	constructor() {
		super(), this.props = void 0, this._code = "", this._found = [], this._isBusy = !1, this._hasFailed = !1, this._isCameraOn = !1, this._hasCameraFailed = !1;
	}
	createRenderRoot() {
		return this;
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.#t += 1;
	}
	get #n() {
		return this.querySelector("dialog");
	}
	get #r() {
		return this.querySelector("input");
	}
	render() {
		if (!this.props) return s;
		let e = u(this.props.labels), a = i() ? this.props.camera : null;
		return l`
            <button
                type="button"
                data-slot="button"
                class="inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-muted! focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                aria-label=${e("scan")}
                title=${e("scan")}
                aria-haspopup="dialog"
                @click=${this.#o}
            >
                ${t(d)}
            </button>
            <dialog
                class="m-auto w-full max-w-[calc(100%-2rem)] flex-col gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground outline-1 outline-foreground/10 backdrop:window-scrim dark:backdrop:window-scrim-dark open:flex sm:max-w-md!"
                aria-labelledby="${this.#e}-title"
                closedby="any"
                @keydown=${(e) => e.stopPropagation()}
                @close=${this.#u}
            >
                <h2 id="${this.#e}-title" class="text-base leading-none font-medium">${e("title")}</h2>
                <form class="contents" @submit=${this.#d}>
                    <input
                        type="text"
                        class="halogen-input"
                        autocomplete="off"
                        autocapitalize="off"
                        spellcheck="false"
                        autofocus
                        enterkeyhint="search"
                        placeholder=${e("code")}
                        aria-label=${e("code")}
                        aria-describedby="${this.#e}-status"
                    />
                </form>
                ${a && this._isCameraOn ? l`<barcodes-camera
                              class="block"
                              .labels=${a}
                              .formats=${f}
                              @barcodes-read=${({ detail: e }) => this.#c(e)}
                              @barcodes-stop=${this.#l}
                          ></barcodes-camera>` : s}
                <p
                    id="${this.#e}-status"
                    role="status"
                    class="min-h-5 wrap-anywhere ${this._hasFailed || this._hasCameraFailed ? "text-destructive" : "text-muted-foreground"}"
                    aria-busy=${this._isBusy ? "true" : s}
                >
                    ${this.#i(e)}
                </p>
                ${this._found.length > 1 ? l`<ul class="-mx-2 flex max-h-[50dvh] flex-col overflow-y-auto">
                              ${this._found.map((e) => this.#a(e))}
                          </ul>` : s}
                <div class="-mx-4 -mb-4 flex justify-end gap-2 rounded-b-xl border-t border-border bg-muted/50 p-4">
                    ${a && !this._isCameraOn ? l`<button
                                  type="button"
                                  class="${c} ${r}"
                                  data-camera
                                  @click=${this.#s}
                              >
                                  ${a.use}
                              </button>` : s}
                    <button type="button" class="${c} ${r}" @click=${() => this.#n.close()}>
                        ${e("close")}
                    </button>
                </div>
            </dialog>
        `;
	}
	#i(e) {
		return this._isBusy ? e("searching", { code: this._code }) : this._hasCameraFailed ? this.props.camera.failed : this._hasFailed ? e("failed") : this._code === "" ? "" : e(this._found.length === 0 ? "none" : "several", { code: this._code });
	}
	#a({ title: e, label: a, url: o }) {
		return l`
            <li>
                <a
                    href=${o}
                    class="flex flex-col rounded-lg p-2 hover:bg-accent! focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                    @click=${(e) => {
			e.ctrlKey || e.metaKey || e.shiftKey || e.altKey || (e.preventDefault(), this.#p(o));
		}}
                >
                    <span class="truncate font-medium">${e}</span>
                    <span class="truncate text-xs text-muted-foreground">${a}</span>
                </a>
            </li>
        `;
	}
	#o() {
		this.#n.showModal(), this.#r.focus();
	}
	async #s() {
		let e = await n();
		if (!this.#n.open) return;
		this._isCameraOn = e, this._hasCameraFailed = !e, await this.updateComplete;
		let a = this.querySelector("barcodes-camera");
		await a?.updateComplete, (a?.querySelector("[data-stop]"))?.focus();
	}
	#c(e) {
		this.#f(e), this.#l();
	}
	async #l() {
		this._isCameraOn = !1, await this.updateComplete, this.querySelector("[data-camera]")?.focus();
	}
	#u() {
		this.#t += 1, this.#r.value = "", this._code = "", this._found = [], this._isBusy = !1, this._hasFailed = !1, this._isCameraOn = !1, this._hasCameraFailed = !1;
	}
	#d(e) {
		e.preventDefault(), this.#f(this.#r.value.trim());
	}
	async #f(e) {
		if (e === "") return;
		let l = ++this.#t;
		this.#r.value = "", this._code = e, this._found = [], this._hasFailed = !1, this._isBusy = !0, this._isCameraOn = !1, this._hasCameraFailed = !1;
		let o = await a({
			method: "post",
			url: this.props.url,
			data: { code: e }
		}).then(({ records: e }) => e, () => void 0);
		l === this.#t && (o?.length === 1 ? this.#p(o[0].url) : (this._found = o ?? [], this._hasFailed = o === void 0, this._isBusy = !1));
	}
	#p(a) {
		this.#n.close(), this.dispatchEvent(new CustomEvent(e, {
			bubbles: !0,
			detail: { url: a }
		}));
	}
};
customElements.define("barcodes-scan", m);
