import { _ as e, g as t, i, s, y as n } from "./words.js";
import { a, c, i as l, o, r, s as u } from "./media-upload.js";
// ../../../node_modules/lucide-static/dist/esm/icons/chevron-left.mjs
var d = "\n<svg\n  class=\"lucide lucide-chevron-left\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m15 18-6-6 6-6\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/chevron-right.mjs
f = "\n<svg\n  class=\"lucide lucide-chevron-right\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m9 18 6-6-6-6\" />\n</svg>\n", 
// src/details-editor.js
p = class extends t {
	static properties = {
		dialogId: { attribute: !1 },
		items: { attribute: !1 },
		at: { attribute: !1 },
		languages: { attribute: !1 },
		t: { attribute: !1 },
		_drafts: { state: !0 },
		_status: { state: !0 }
	};
	constructor() {
		super(), this.dialogId = "", this.items = [], this.at = 0, this.languages = [], this.t = (e) => e, this._drafts = [], this._status = "";
	}
	createRenderRoot() {
		return this;
	}
	willUpdate() {
		this.hasUpdated || (this._drafts = this.items.map(({ entry: e, name: t, texts: i }) => ({
			entry: e,
			name: t,
			texts: i
		})));
	}
	firstUpdated() {
		this.querySelector("dialog")?.showModal();
	}
	render() {
		let { dialogId: t, items: c, at: p, t: m } = this, h = this._drafts[p], g = c.length, _ = c[p].name || h.entry.label;
		return o({
			id: t,
			title: m("details", { name: _ }),
			close: m("close"),
			size: "sm:max-w-2xl!",
			closedby: "closerequest",
			onEnter: () => this.#s(),
			onClose: () => this.dispatchEvent(new Event("close")),
			content: n`
                ${g > 1 ? n`<p class="text-xs text-muted-foreground" role="status">
                              ${this._status || m("detailsPlace", {
				name: _,
				position: p + 1,
				count: g
			})}
                          </p>` : e}
                <div
                    data-scroll
                    class="-mx-4 grid max-h-[65dvh] content-start gap-4 overflow-y-auto overscroll-contain px-4 py-1 sm:grid-cols-[14rem_minmax(0,1fr)]"
                >
                    <div class="flex items-start justify-center">
                        ${c[p].picture ? n`<img
                                      class="max-h-40 max-w-full rounded-md bg-muted object-contain sm:max-h-64"
                                      alt=""
                                      src=${c[p].picture}
                                  />` : u(void 0, "size-20")}
                    </div>
                    <div class="flex min-w-0 flex-col gap-4">
                        <div class="flex flex-col gap-2">
                            <label for="${t}-name" class="text-sm leading-snug font-medium"
                                >${m("detailsName")}</label
                            >
                            <input
                                type="text"
                                autocomplete="off"
                                autofocus
                                id="${t}-name"
                                class="halogen-input"
                                maxlength="255"
                                .value=${s(h.name)}
                                @input=${(e) => this.#i({ name: e.target.value })}
                            />
                        </div>
                        ${i({
				id: t,
				fields: c[p].fields,
				texts: h.texts,
				languages: this.languages,
				t: m,
				after: (e) => this.#t(e),
				onChange: (e) => this.#i({ texts: e(this._drafts[this.at].texts) })
			})}
                    </div>
                </div>
            `,
			footer: n`
                ${g > 1 ? [this.#e("previous", "detailsPrevious", d, -1, p === 0), this.#e("next", "detailsNext", f, 1, p === g - 1)] : e}
                <button type="button" class="${r} ${l} ms-auto" @click=${this.#o}>
                    ${m("detailsCancel")}
                </button>
                <button type="button" class="${r} ${a}" @click=${this.#s}>${m("detailsDone")}</button>
            `
		});
	}
	#e(e, t, i, s, a) {
		return n`
            <button
                type="button"
                class="${r} ${l}"
                data-action=${e}
                aria-label=${this.t(t)}
                title=${this.t(t)}
                ?disabled=${a}
                @click=${() => this.#a(s)}
            >
                ${c(i, "size-4 rtl:-scale-x-100")}
            </button>
        `;
	}
	#t(t) {
		let i = this.#n(t).length;
		return t.decorative || t.isLocked || i < 2 ? e : n`
            <button
                type="button"
                class="${r} ${l} self-start"
                aria-describedby=${`${this.dialogId}-all-${t.key}`}
                @click=${() => this.#r(t)}
            >
                ${this.t("detailsForAll", { count: i })}
            </button>
            <span id=${`${this.dialogId}-all-${t.key}`} hidden>${t.label}</span>
        `;
	}
	#n({ key: e }) {
		return this.items.filter(({ fields: t }) => t.some((t) => t.key === e && !t.isLocked));
	}
	#r(e) {
		let { key: t, label: i } = e, s = this._drafts[this.at].texts.properties[t], n = this.#n(e).map(({ entry: e }) => e);
		this._drafts = this._drafts.map((e) => n.includes(e.entry) ? {
			...e,
			texts: {
				...e.texts,
				properties: {
					...e.texts.properties,
					[t]: s
				}
			}
		} : e), this._status = this.t("detailsUsedForAll", {
			property: i,
			count: n.length
		});
	}
	#i(e) {
		this._status = "", this._drafts = this._drafts.with(this.at, {
			...this._drafts[this.at],
			...e
		});
	}
	async #a(e) {
		this.at += e, this._status = "", await this.updateComplete, this.querySelector("[data-scroll]").scrollTop = 0;
		let [t, i] = e < 0 ? ["previous", "next"] : ["next", "previous"], s = (e) => this.querySelector(`[data-action=${e}]`);
		s(t)?.disabled && s(i)?.focus();
	}
	#o() {
		this.querySelector("dialog")?.close();
	}
	#s() {
		let e = this._drafts.filter(({ name: e, texts: t }, i) => {
			let s = this.items[i];
			return e !== s.name || JSON.stringify(t) !== JSON.stringify(s.texts);
		});
		this.dispatchEvent(new CustomEvent("describe", { detail: e })), this.#o();
	}
};
customElements.define("media-library-details", p);
