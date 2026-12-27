import { a as e, c as t, d as n, f as r, i, l as a, o, r as s, u as c } from "./media-upload.js";
// src/crop-editor.js
var l = {
	nw: "left-0 top-0 cursor-nwse-resize",
	ne: "left-full top-0 cursor-nesw-resize",
	se: "left-full top-full cursor-nwse-resize",
	sw: "left-0 top-full cursor-nesw-resize"
}, u = (e, t, n) => Math.min(Math.max(e, t), n);
function d({ x: e, y: t, width: n, height: r }, i) {
	let a = u(Math.round(e), 0, i.width - 1), o = u(Math.round(t), 0, i.height - 1);
	return {
		x: a,
		y: o,
		width: u(Math.round(n), 1, i.width - a),
		height: u(Math.round(r), 1, i.height - o)
	};
}
function f({ x: e, y: t, width: n, height: r }, i, a, o) {
	return {
		x: u(Math.round(e + i), 0, o.width - n),
		y: u(Math.round(t + a), 0, o.height - r),
		width: n,
		height: r
	};
}
function p({ x: e, y: t, width: n, height: r }, i, a, o, s) {
	let [c, l, d, f] = [
		e,
		t,
		e + n,
		t + r
	];
	return i.includes("w") && (c = u(Math.round(c + a), 0, d - 1)), i.includes("e") && (d = u(Math.round(d + a), c + 1, s.width)), i.includes("n") && (l = u(Math.round(l + o), 0, f - 1)), i.includes("s") && (f = u(Math.round(f + o), l + 1, s.height)), {
		x: c,
		y: l,
		width: d - c,
		height: f - l
	};
}
var m = class extends a {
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
		super(), this.dialogId = "", this.name = "", this.source = "", this.crop = void 0, this.t = (e) => e, this._crop = void 0, this._size = void 0, this._hasFailed = !1, this._typed = void 0;
	}
	createRenderRoot() {
		return this;
	}
	firstUpdated() {
		this.querySelector("dialog")?.showModal();
	}
	render() {
		let { dialogId: t, t: n, _size: a } = this;
		return o({
			id: t,
			title: n("crop", { name: this.name }),
			description: n("cropHelp"),
			size: "sm:max-w-2xl!",
			focused: !0,
			onEnter: () => this.#o(),
			onClose: () => this.dispatchEvent(new Event("close")),
			content: r`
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
                    ${this._crop && a ? this.#t(this._crop, a) : c}
                </div>
                ${a ? c : r`<p class="text-xs text-muted-foreground" role="status">
                          ${n(this._hasFailed ? "cropFailed" : "cropLoading")}
                      </p>`}
                <div class="grid gap-2 max-sm:grid-cols-2 sm:grid-cols-4">
                    ${this.#n("x", "cropLeft", 0, a && a.width - 1)}
                    ${this.#n("y", "cropTop", 0, a && a.height - 1)}
                    ${this.#n("width", "cropWidth", 1, a && a.width - this._crop.x)}
                    ${this.#n("height", "cropHeight", 1, a && a.height - this._crop.y)}
                </div>
            `,
			footer: r`
                ${this.crop ? r`<button type="button" class="${s} ${i}" @click=${() => this.#a(void 0)}>
                          ${n("cropRemove")}
                      </button>` : c}
                <button type="button" class="${s} ${i} ms-auto" @click=${this.#i}>
                    ${n("cropCancel")}
                </button>
                <button type="button" class="${s} ${e}" ?disabled=${!a} @click=${this.#o}>
                    ${n("cropApply")}
                </button>
            `
		});
	}
	#t({ x: e, y: t, width: n, height: i }, a) {
		let o = [
			`left: ${e / a.width * 100}%`,
			`top: ${t / a.height * 100}%`,
			`width: ${n / a.width * 100}%`,
			`height: ${i / a.height * 100}%`
		].join("; ");
		return r`
            <div
                class="pointer-events-none absolute inset-0 overflow-hidden rounded-md"
            >
                <div class="absolute crop-scrim" .style=${o}></div>
            </div>
            <div
                class="absolute cursor-move outline-2 outline-background"
                data-corner=""
                .style=${o}
            >
                ${Object.entries(l).map(([e, t]) => r`<span
                            class="absolute size-4 -translate-1/2 rounded-full border-2 border-background bg-primary pointer-coarse:size-6 ${t}"
                            data-corner=${e}
                        ></span>`)}
            </div>
        `;
	}
	#n(e, i, a, o) {
		return r`
            <label class="flex flex-col gap-1 text-xs text-muted-foreground">
                ${this.t(i)}
                <input
                    type="number"
                    inputmode="numeric"
                    step="1"
                    class="halogen-input text-foreground tabular-nums"
                    min=${a}
                    max=${o ?? c}
                    ?disabled=${!this._size}
                    .value=${e === this._typed ? n : t(String(this._crop?.[e] ?? ""))}
                    @input=${(t) => this.#s(e, t.target.valueAsNumber)}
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
		let { corner: t, x: n, y: r, crop: i, scale: a } = this.#e, [o, s] = [(e.clientX - n) * a, (e.clientY - r) * a];
		this._crop = t ? p(i, t, o, s, this._size) : f(i, o, s, this._size);
	}
	#u() {
		this.#e = void 0;
	}
};
customElements.define("media-library-crop", m);
