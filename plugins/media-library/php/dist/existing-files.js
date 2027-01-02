import { _ as e, g as t, s, y as c } from "./words.js";
import { a, i, n, o, r, s as l } from "./media-upload.js";
// src/existing-files.js
var u = 200, d = 50, f = class extends t {
	static properties = {
		dialogId: { attribute: !1 },
		isSingle: { attribute: !1 },
		room: { attribute: !1 },
		held: { attribute: !1 },
		search: { attribute: !1 },
		t: { attribute: !1 },
		_found: { state: !0 },
		_chosen: { state: !0 },
		_isBusy: { state: !0 }
	};
	#e = 0;
	#t;
	constructor() {
		super(), this.dialogId = "", this.isSingle = !1, this.room = 1e400, this.held = [], this.search = () => Promise.resolve([]), this.t = (e) => e, this._found = void 0, this._chosen = /* @__PURE__ */ new Map(), this._isBusy = !1;
	}
	createRenderRoot() {
		return this;
	}
	firstUpdated() {
		this.querySelector("dialog")?.showModal(), this.#c("");
	}
	updated(e) {
		e.has("_found") && (this.querySelector("fieldset").scrollTop = 0);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), clearTimeout(this.#t);
	}
	render() {
		let { dialogId: t, t: s } = this, n = () => this.querySelector("dialog")?.close(), l = this._chosen.size, u = !this.isSingle && l > this.room;
		return o({
			id: t,
			title: s("existing"),
			close: s("close"),
			size: "sm:max-w-lg!",
			onClose: () => this.dispatchEvent(new Event("close")),
			content: c`
                <input
                    type="text"
                    class="halogen-input"
                    autocomplete="off"
                    autofocus
                    enterkeyhint="search"
                    placeholder=${s("existingSearch")}
                    aria-label=${s("existingSearch")}
                    @input=${this.#s}
                />
                <fieldset
                    class="-mx-2 h-80 max-h-[50dvh] min-w-0 overflow-y-auto overscroll-contain aria-busy:opacity-50"
                    aria-labelledby="${t}-title"
                    aria-busy=${this._isBusy ? "true" : e}
                >
                    ${this.#r()}
                </fieldset>
            `,
			footer: c`
                <p
                    class="min-w-0 flex-1 text-xs ${u ? "text-destructive" : "text-muted-foreground"}"
                    role="status"
                >
                    ${u ? s("existingTooMany", { count: this.room }) : this.#a()}
                </p>
                <button type="button" class="${r} ${i}" @click=${n}>${s("existingCancel")}</button>
                <button
                    type="button"
                    class="${r} ${a}"
                    ?disabled=${l === 0 || u}
                    @click=${() => {
				this.dispatchEvent(new CustomEvent("choose", { detail: [...this._chosen.values()] })), n();
			}}
                >
                    ${s("existingAdd")}
                </button>
            `
		});
	}
	get #n() {
		return (this._found ?? []).slice(0, d).filter(({ value: e }) => !this.held.includes(e));
	}
	#r() {
		let e = this.#n;
		if (e.length > 0) return n(e, ({ value: e }) => e, (e) => this.#i(e));
		let t = this._found === null ? "existingFailed" : "existingNone";
		return c`<p class="flex h-full items-center justify-center p-4 text-center text-muted-foreground">
            ${this._found === void 0 ? "" : this.t(t)}
        </p>`;
	}
	#i(e) {
		return c`
            <label
                class="mx-2 flex items-center gap-3 rounded-lg p-2 hover:bg-accent has-checked:bg-accent has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-ring"
            >
                <input
                    type=${this.isSingle ? "radio" : "checkbox"}
                    name="${this.dialogId}-existing"
                    class="size-4 shrink-0 accent-primary outline-none"
                    .checked=${s(this._chosen.has(e.value))}
                    @change=${(t) => this.#o(e, t.target.checked)}
                />
                ${l(e.image, "size-10")}
                <span class="flex min-w-0 grow flex-col">
                    <span class="truncate font-medium">${e.label}</span>
                    <span class="truncate text-xs text-muted-foreground">${e.description}</span>
                </span>
            </label>
        `;
	}
	#a() {
		let { t: e, _found: t } = this, s = this.#n.length, c = this._chosen.size;
		return [
			t === null && e("existingFailed"),
			t && e(t.length > d ? "existingNewest" : "existingFound", { count: s }),
			c > 0 && e("existingChosen", { count: c })
		].filter(Boolean).join(" · ");
	}
	#o(e, t) {
		let s = new Map(this.isSingle ? [] : this._chosen);
		t ? s.set(e.value, e) : s.delete(e.value), this._chosen = s;
	}
	#s({ target: e }) {
		clearTimeout(this.#t), this.#t = setTimeout(() => void this.#c(e.value.trim()), u);
	}
	async #c(e) {
		let t = ++this.#e;
		this._isBusy = !0;
		let s = await this.search(e).catch(() => null);
		t === this.#e && (this._found = s, this._isBusy = !1);
	}
};
customElements.define("media-library-files", f);
