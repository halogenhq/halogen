import { _ as e, g as t, s as n, v as r, y as s } from "./words.js";
import { a, i, o, r as c } from "./media-upload.js";
// src/crop-editor.js
var l = {
	nw: "left-0 top-0 cursor-nwse-resize",
	ne: "left-full top-0 cursor-nesw-resize",
	se: "left-full top-full cursor-nwse-resize",
	sw: "left-0 top-full cursor-nesw-resize"
}, u = (e, t, n) => Math.min(Math.max(e, t), n);
function d({ x: e, y: t, width: n, height: r }, s) {
	let a = u(Math.round(e), 0, s.width - 1), i = u(Math.round(t), 0, s.height - 1);
	return {
		x: a,
		y: i,
		width: u(Math.round(n), 1, s.width - a),
		height: u(Math.round(r), 1, s.height - i)
	};
}
function f({ x: e, y: t, width: n, height: r }, s, a, i) {
	return {
		x: u(Math.round(e + s), 0, i.width - n),
		y: u(Math.round(t + a), 0, i.height - r),
		width: n,
		height: r
	};
}
function p({ x: e, y: t, width: n, height: r }, s, a, i, o) {
	let [c, l, d, f] = [
		e,
		t,
		e + n,
		t + r
	];
	return s.includes("w") && (c = u(Math.round(c + a), 0, d - 1)), s.includes("e") && (d = u(Math.round(d + a), c + 1, o.width)), s.includes("n") && (l = u(Math.round(l + i), 0, f - 1)), s.includes("s") && (f = u(Math.round(f + i), l + 1, o.height)), {
		x: c,
		y: l,
		width: d - c,
		height: f - l
	};
}
var m = class extends t {
	static properties = {
		dialogId: { attribute: !1 },
		name: { attribute: !1 },
		source: { attribute: !1 },
		crop: { attribute: !1 },
		t: { attribute: !1 },
		_crop: { state: !0 },
		_size: { state: !0 },
		_hasFailed: { state: !0 },
		_typed: { state: !0 }
	};
	#e;
	constructor() {
		super(), this.dialogId = "", this.name = "", this.source = "", this.crop = void 0, this.t = (e) => e, this._crop = void 0, this._size = void 0, this._hasFailed = !1, this._typed = void 0, this.addEventListener("keydown", this.#d, { capture: !0 });
	}
	createRenderRoot() {
		return this;
	}
	firstUpdated() {
		this.querySelector("dialog")?.showModal();
	}
	render() {
		let { dialogId: t, t: n, _size: r } = this;
		return o({
			id: t,
			title: n("crop", { name: this.name }),
			description: n("cropHelp"),
			close: n("close"),
			size: "sm:max-w-2xl!",
			focused: !0,
			onEnter: () => this.#o(),
			onClose: () => this.dispatchEvent(new Event("close")),
			content: s`
                <div
                    class="relative mx-auto w-fit max-w-full touch-none select-none"
                    @pointerdown=${this.#c}
                    @pointermove=${this.#l}
                    @pointerup=${this.#u}
                    @pointercancel=${this.#u}
                >
                    <img
                        class="block max-h-[55dvh] max-w-full rounded-md bg-muted"
                        alt=""
                        draggable="false"
                        src=${this.source}
                        @load=${this.#r}
                        @error=${() => this._hasFailed = !0}
                    />
                    ${this._crop && r ? this.#t(this._crop, r) : e}
                </div>
                ${r ? e : s`<p class="text-xs text-muted-foreground" role="status">
                          ${n(this._hasFailed ? "cropFailed" : "cropLoading")}
                      </p>`}
                <div class="grid gap-2 max-sm:grid-cols-2 sm:grid-cols-4">
                    ${this.#n("x", "cropLeft", 0, r && r.width - 1)}
                    ${this.#n("y", "cropTop", 0, r && r.height - 1)}
                    ${this.#n("width", "cropWidth", 1, r && r.width - this._crop.x)}
                    ${this.#n("height", "cropHeight", 1, r && r.height - this._crop.y)}
                </div>
            `,
			footer: s`
                ${this.crop ? s`<button type="button" class="${c} ${i}" @click=${() => this.#a(void 0)}>
                          ${n("cropRemove")}
                      </button>` : e}
                <button type="button" class="${c} ${i} ms-auto" @click=${this.#i}>
                    ${n("cropCancel")}
                </button>
                <button type="button" class="${c} ${a}" ?disabled=${!r} @click=${this.#o}>
                    ${n("cropApply")}
                </button>
            `
		});
	}
	#t({ x: e, y: t, width: n, height: r }, a) {
		let i = [
			`left: ${e / a.width * 100}%`,
			`top: ${t / a.height * 100}%`,
			`width: ${n / a.width * 100}%`,
			`height: ${r / a.height * 100}%`
		].join("; ");
		return s`
            <div
                class="pointer-events-none absolute inset-0 overflow-hidden rounded-md"
            >
                <div class="absolute crop-scrim" style=${i}></div>
            </div>
            <div
                class="absolute cursor-move outline-2 outline-background"
                data-corner=""
                style=${i}
            >
                ${Object.entries(l).map(([e, t]) => s`<span
                            class="absolute size-4 -translate-1/2 rounded-full border-2 border-background bg-primary pointer-coarse:size-6 ${t}"
                            data-corner=${e}
                        ></span>`)}
            </div>
        `;
	}
	#n(t, a, i, o) {
		return s`
            <label class="flex flex-col gap-1 text-xs text-muted-foreground">
                ${this.t(a)}
                <input
                    type="number"
                    inputmode="numeric"
                    step="1"
                    class="halogen-input text-foreground tabular-nums"
                    min=${i}
                    max=${o ?? e}
                    ?disabled=${!this._size}
                    .value=${t === this._typed ? r : n(String(this._crop?.[t] ?? ""))}
                    @input=${(e) => this.#s(t, e.target.valueAsNumber)}
                    @change=${() => this._typed = void 0}
                />
            </label>
        `;
	}
	#r({ target: e }) {
		let { naturalWidth: t, naturalHeight: n } = e;
		!t || !n ? this._hasFailed = !0 : (this._size = {
			width: t,
			height: n
		}, this._crop = d(this.crop ?? {
			x: 0,
			y: 0,
			width: t,
			height: n
		}, this._size));
	}
	#i() {
		this.querySelector("dialog")?.close();
	}
	#a(e) {
		this.dispatchEvent(new CustomEvent("crop", { detail: e })), this.#i();
	}
	#o() {
		let { _crop: e, _size: t } = this;
		e && t && this.#a(e.width === t.width && e.height === t.height ? void 0 : e);
	}
	#s(e, t) {
		this._typed = e, Number.isFinite(t) && (this._crop = d({
			...this._crop,
			[e]: t
		}, this._size));
	}
	#c(e) {
		let t = e.target, { corner: n } = t.dataset;
		if (n === void 0 || e.button !== 0) return;
		e.preventDefault(), t.setPointerCapture(e.pointerId);
		let r = this.querySelector("img").getBoundingClientRect().width;
		this.#e = {
			corner: n,
			x: e.clientX,
			y: e.clientY,
			crop: this._crop,
			scale: this._size.width / r
		};
	}
	#l(e) {
		if (!this.#e) return;
		let { corner: t, x: n, y: r, crop: s, scale: a } = this.#e, [i, o] = [(e.clientX - n) * a, (e.clientY - r) * a];
		this._crop = t ? p(s, t, i, o, this._size) : f(s, i, o, this._size);
	}
	#u() {
		this.#e = void 0;
	}
	#d(e) {
		e.key === "Escape" && this.#e && (e.preventDefault(), this._crop = this.#e.crop, this.#u());
	}
};
customElements.define("media-library-crop", m);
