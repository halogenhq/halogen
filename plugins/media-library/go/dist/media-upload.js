import { _ as e, a as t, c as n, d as r, f as i, g as a, h as o, l, m as c, n as d, o as h, p, r as f, s, t as m, u, v, y as _ } from "./words.js";
import { HALOGEN_CHANGE as g, errorMessage as y, fieldErrors as b } from "@halogenhq/core";
// \0rolldown/runtime.js
var x = Object.defineProperty, S = (e, t) => {
	let n = Object.setPrototypeOf({}, null);
	for (var r in e) x(n, r, {
		get: e[r],
		enumerable: !0
	});
	return t & 1 || x(n, Symbol.toStringTag, { value: "Module" }), t & 2 ? n : Object.preventExtensions(n);
}, 
// ../../../node_modules/lucide-static/dist/esm/icons/arrow-down.mjs
C = "\n<svg\n  class=\"lucide lucide-arrow-down\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M12 5v14\" />\n  <path d=\"m19 12-7 7-7-7\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/arrow-up.mjs
w = "\n<svg\n  class=\"lucide lucide-arrow-up\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m5 12 7-7 7 7\" />\n  <path d=\"M12 19V5\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/crop.mjs
T = "\n<svg\n  class=\"lucide lucide-crop\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M6 2v14a2 2 0 0 0 2 2h14\" />\n  <path d=\"M18 22V8a2 2 0 0 0-2-2H2\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/file.mjs
E = "\n<svg\n  class=\"lucide lucide-file\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z\" />\n  <path d=\"M14 2v5a1 1 0 0 0 1 1h5\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/grip-vertical.mjs
D = "\n<svg\n  class=\"lucide lucide-grip-vertical\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <circle cx=\"9\" cy=\"12\" r=\"1\" />\n  <circle cx=\"9\" cy=\"5\" r=\"1\" />\n  <circle cx=\"9\" cy=\"19\" r=\"1\" />\n  <circle cx=\"15\" cy=\"12\" r=\"1\" />\n  <circle cx=\"15\" cy=\"5\" r=\"1\" />\n  <circle cx=\"15\" cy=\"19\" r=\"1\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/images.mjs
O = "\n<svg\n  class=\"lucide lucide-images\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m22 11-1.296-1.296a2.4 2.4 0 0 0-3.408 0L11 16\" />\n  <path d=\"M4 8a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2\" />\n  <circle cx=\"13\" cy=\"7\" r=\"1\" fill=\"currentColor\" />\n  <rect x=\"8\" y=\"2\" width=\"14\" height=\"14\" rx=\"2\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/pencil.mjs
k = "\n<svg\n  class=\"lucide lucide-pencil\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z\" />\n  <path d=\"m15 5 4 4\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/upload.mjs
A = "\n<svg\n  class=\"lucide lucide-upload\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M12 3v12\" />\n  <path d=\"m17 8-5-5-5 5\" />\n  <path d=\"M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4\" />\n</svg>\n", 
// ../../../node_modules/lucide-static/dist/esm/icons/x.mjs
j = "\n<svg\n  class=\"lucide lucide-x\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M18 6 6 18\" />\n  <path d=\"m6 6 12 12\" />\n</svg>\n", 
// ../../../node_modules/lit-html/directives/unsafe-html.js
M = class extends c {
	constructor(t) {
		if (super(t), this.it = e, t.type !== o.CHILD) throw Error(this.constructor.directiveName + "() can only be used in child bindings");
	}
	render(t) {
		if (t === e || t == null) return this._t = void 0, this.it = t;
		if (t === v) return t;
		if (typeof t != "string") throw Error(this.constructor.directiveName + "() called with a non-string value");
		if (t === this.it) return this._t;
		this.it = t;
		let n = [t];
		return n.raw = n, this._t = {
			_$litType$: this.constructor.resultType,
			strings: n,
			values: []
		};
	}
};
M.directiveName = "unsafeHTML", M.resultType = 1;
var N = p(M);
// src/icons.js
function P(e, t = "size-4") {
	return _`<span class="flex shrink-0 ${t} *:size-full" aria-hidden="true">${N(e)}</span>`;
}
// src/parts.js
var F = "inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center gap-1.5 rounded-lg px-2.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50", I = "text-foreground border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!", L = "bg-primary text-primary-foreground hover:bg-primary/80!";
function R(t, n) {
	return _`
        <span
            class="relative flex shrink-0 items-center justify-center overflow-hidden rounded-sm bg-muted text-muted-foreground ${n}"
        >
            ${P(E)}
            ${t ? _`<img
                      class="absolute inset-0 size-full bg-muted object-cover"
                      alt=""
                      loading="lazy"
                      src=${t}
                      @error=${(e) => e.target.hidden = !0}
                  />` : e}
        </span>
    `;
}
function z({ id: t, title: n, description: r, close: i, size: a, content: o, footer: l, focused: c = !1, closedby: d = "any", onEnter: h, onClose: p }) {
	return _`
        <dialog
            class="m-auto w-full max-w-[calc(100%-2rem)] flex-col gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground outline-1 outline-foreground/10 backdrop:window-scrim dark:backdrop:window-scrim-dark open:flex ${a}"
            aria-labelledby="${t}-title"
            aria-describedby=${r ? `${t}-description` : e}
            closedby=${d}
            ?autofocus=${c}
            @keydown=${(e) => {
		e.stopPropagation(), e.isComposing || e.keyCode === 229 || e.key === "Enter" && e.target instanceof HTMLInputElement && (e.preventDefault(), h?.());
	}}
            @close=${p}
        >
            <h2 id="${t}-title" class="pe-8 text-base leading-none font-medium">${n}</h2>
            ${r ? _`<p id="${t}-description" class="text-muted-foreground">${r}</p>` : e}
            ${o}
            <div class="-mx-4 -mb-4 flex items-center gap-2 rounded-b-xl border-t border-border bg-muted/50 p-4">
                ${l}
            </div>
            <button
                type="button"
                class="absolute end-3 top-3 inline-flex size-7 items-center justify-center rounded-md hover:bg-muted! focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                aria-label=${i}
                @click=${(e) => e.currentTarget.closest("dialog").close()}
            >
                ${P(j)}
            </button>
        </dialog>
    `;
}
// ../../../node_modules/lit-html/directives/repeat.js
var B = (e, t, n) => {
	let r = /* @__PURE__ */ new Map();
	for (let i = t; i <= n; i++) r.set(e[i], i);
	return r;
}, V = p(class extends c {
	constructor(e) {
		if (super(e), e.type !== o.CHILD) throw Error("repeat() can only be used in text expressions");
	}
	dt(e, t, n) {
		let r;
		n === void 0 ? n = t : t !== void 0 && (r = t);
		let i = [], a = [], o = 0;
		for (let t of e) i[o] = r ? r(t, o) : o, a[o] = n(t, o), o++;
		return {
			values: a,
			keys: i
		};
	}
	render(e, t, n) {
		return this.dt(e, t, n).values;
	}
	update(e, [t, a, o]) {
		let c = n(e), { values: d, keys: h } = this.dt(t, a, o);
		if (!Array.isArray(c)) return this.ut = h, d;
		let p = this.ut ??= [], f = [], s, m, _ = 0, g = c.length - 1, y = 0, b = d.length - 1;
		for (; _ <= g && y <= b;) if (c[_] === null) _++;
		else if (c[g] === null) g--;
		else if (p[_] === h[y]) f[y] = r(c[_], d[y]), _++, y++;
		else if (p[g] === h[b]) f[b] = r(c[g], d[b]), g--, b--;
		else if (p[_] === h[b]) f[b] = r(c[_], d[b]), i(e, f[b + 1], c[_]), _++, b--;
		else if (p[g] === h[y]) f[y] = r(c[g], d[y]), i(e, c[_], c[g]), g--, y++;
		else if (s === void 0 && (s = B(h, y, b), m = B(p, _, g)), s.has(p[_])) {
			if (s.has(p[g])) {
				let t = m.get(h[y]), n = t === void 0 ? null : c[t];
				if (n === null) {
					let t = i(e, c[_]);
					r(t, d[y]), f[y] = t;
				} else f[y] = r(n, d[y]), i(e, c[_], n), c[t] = null;
				y++;
			} else l(c[g]), g--;
		} else l(c[_]), _++;
		for (; y <= b;) {
			let t = i(e, f[b + 1]);
			r(t, d[y]), f[y++] = t;
		}
		for (; _ <= g;) {
			let e = c[_++];
			e !== null && l(e);
		}
		return this.ut = h, u(e, f), v;
	}
});
function H(e) {
	let t = e.lastIndexOf(".");
	return t > 0 ? e.slice(0, t) : e;
}
function U(e) {
	return typeof e == "string" && e.startsWith("image/") && e !== "image/svg+xml";
}
function W({ properties: e, decorative: t }) {
	return {
		...e && { properties: e },
		...typeof t == "boolean" && { decorative: t }
	};
}
var G = class {
	entries = [];
	#e;
	#t = "";
	constructor(e) {
		this.#e = e, e.addController(this);
	}
	hostConnected() {
		this.#e.requestUpdate();
	}
	hostDisconnected() {
		for (let e of this.entries) this.#c(e);
	}
	hostUpdated() {
		this.#o();
	}
	get value() {
		return this.entries.flatMap((e) => {
			let t = {
				...e.crop && { crop: e.crop },
				...e.texts
			};
			if (e.source) {
				let n = {
					...e.source,
					name: e.name
				};
				for (let e of [
					"crop",
					"properties",
					"decorative"
				]) delete n[e];
				return [{
					...n,
					...t
				}];
			}
			return e.existing ? [{
				existing: e.existing,
				name: e.name,
				...t
			}] : e.token ? [{
				upload: e.token,
				name: e.name,
				...t
			}] : [];
		});
	}
	set value(e) {
		let t = Array.isArray(e) ? e : [], n = JSON.stringify(t);
		if (n === this.#t) return;
		this.#t = n;
		let r = (e) => new Map(this.entries.flatMap((t) => t[e] ? [[t[e], t]] : [])), i = new Map(this.entries.flatMap((e) => e.source ? [[e.source.uuid, e]] : [])), [a, o] = [r("token"), r("existing")], l = this.entries.filter((e) => !e.source && !e.token && !e.existing), c = t.map((e) => {
			let t = "uuid" in e && e.fileName || e.name, [n, r] = "uuid" in e ? [i.get(e.uuid), { source: e }] : "existing" in e ? [o.get(e.existing), { existing: e.existing }] : [a.get(e.upload), { token: e.upload }];
			return Object.assign(n ?? { label: t }, r, {
				name: e.name,
				crop: e.crop ?? void 0,
				texts: W(e)
			});
		});
		for (let e of this.entries) !c.includes(e) && !l.includes(e) && this.#s(e);
		this.entries = [...c, ...l], this.#e.requestUpdate();
	}
	get room() {
		let e = this.#e.props?.maxFiles;
		return e ? e - this.entries.filter((e) => !e.error).length : 1e400;
	}
	get isSingle() {
		return this.#e.props?.maxFiles === 1;
	}
	add(e) {
		let { props: t, disabled: n, t: r } = this.#e;
		if (n || !t) return;
		let i = this.room;
		for (let n of this.isSingle ? e.slice(0, 1) : e) {
			let e = {
				file: n,
				label: n.name,
				name: H(n.name),
				error: this.#i(n)
			};
			!e.error && this.isSingle && (this.#r(), i = 1), !e.error && i <= 0 && (e.error = r("tooMany", { count: t.maxFiles })), e.error || --i, this.entries.push(e), e.error || this.#a(e);
		}
		this.#n();
	}
	copy(e) {
		this.isSingle && this.#r();
		for (let t of e) this.entries.push({
			existing: t.value,
			option: t,
			label: t.label,
			name: t.label
		});
		this.#n();
	}
	change(e, t) {
		Object.assign(e, t), this.#n();
	}
	describe(e) {
		for (let { entry: t, name: n, texts: r } of e) Object.assign(t, {
			name: n,
			texts: r
		});
		this.#n();
	}
	remove(e) {
		this.#s(e), this.entries = this.entries.filter((t) => t !== e), this.#n();
	}
	move(e, t) {
		this.entries.splice(this.entries.indexOf(e), 1), this.entries.splice(t, 0, e), this.#n();
	}
	isMovable(e) {
		return !!this.#e.props?.reorderable && !e.error && this.entries.length > 1;
	}
	isCroppable(e) {
		return !this.#e.props?.editable || e.error ? !1 : e.file ? U(e.file.type) : U(e.source?.mimeType) && !!e.source?.original;
	}
	details(e) {
		let { image: t = !1, properties: n = [] } = this.#e.props ?? {}, r = e.source ?? e.option?.props, i = e.file?.type || r?.mimeType, a = f(n, r, typeof i == "string" ? i.startsWith("image/") : t), o = {
			...r,
			...e.texts,
			properties: {
				...r?.properties,
				...e.texts?.properties
			}
		};
		return {
			fields: a,
			texts: h(a, o)
		};
	}
	preview(e) {
		if (this.#e.props?.image) return e.file ? U(e.file.type) ? this.original(e) : void 0 : e.source?.url ?? e.option?.image ?? void 0;
	}
	original(e) {
		return e.file ? e.preview ??= URL.createObjectURL(e.file) : e.source?.original ?? void 0;
	}
	#n() {
		this.#e.requestUpdate();
		let e = this.value, t = JSON.stringify(e);
		t !== this.#t && (this.#t = t, this.#e.dispatchEvent(new CustomEvent(g, {
			detail: e,
			bubbles: !0
		})));
	}
	#r() {
		let e = this.entries.filter((e) => e.error);
		for (let e of this.entries) e.error || this.#s(e);
		this.entries = e;
	}
	#i(e) {
		let { props: t, t: n } = this.#e;
		if (!(
		// src/media-list.js
		function(e, t) {
			return e.length === 0 || t.type === "" || e.some((e) => e === t.type || e.endsWith("/*") && t.type.startsWith(e.slice(0, -1)));
		})(t.acceptedFileTypes ?? [], e)) return n("wrongType");
		if (t.maxSize && e.size > t.maxSize * 1024) return n("tooLarge", { size: m(t.maxSize * 1024) });
	}
	async #a(e) {
		let t = this.#e, n = new AbortController();
		Object.assign(e, {
			controller: n,
			progress: 0
		});
		try {
			if (!t.upload) throw Error();
			e.token = await t.upload(e.file, {
				signal: n.signal,
				onProgress: (n) => {
					e.progress = n, t.requestUpdate();
				}
			});
		} catch (n) {
			e.error = b(n)?.file ?? y(n) ?? (n instanceof Error && n.message ? n.message : t.t("failed"));
		}
		e.controller = void 0, this.entries.includes(e) && (e.token && t.announce("uploaded", { name: e.name }), this.#n());
	}
	async #o() {
		let e = this.entries.filter((e) => e.existing && !e.option), t = this.#e.options?.labels;
		if (e.length === 0 || !t) return;
		for (let t of e) t.option = {
			value: String(t.existing),
			label: t.label
		};
		let n = await t(e.map((e) => String(e.existing))).catch(() => []);
		for (let t of e) t.option = n.find(({ value: e }) => e === t.existing) ?? t.option;
		this.#e.requestUpdate();
	}
	#s(e) {
		e.controller?.abort(), this.#c(e);
	}
	#c(e) {
		e.preview && URL.revokeObjectURL(e.preview), e.preview = void 0;
	}
}, 
// src/media-tile.js
K = "relative inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-muted! pointer-coarse:after:absolute pointer-coarse:after:-inset-2 focus-visible:outline-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50";
function q({ entry: t, t: n, preview: r, disabled: i, isMovable: a, isCroppable: o, line: l, isFirst: c, isLast: d, ...h }) {
	let p = t.name || t.label, f = t.file?.size ?? t.source?.size, u = (t, n, r, a, o) => _`
        <button
            type="button"
            class=${K}
            data-action=${t}
            aria-label=${n}
            aria-haspopup=${t === "crop" || t === "details" ? "dialog" : e}
            title=${n}
            ?disabled=${i || a}
            @click=${o}
        >
            ${P(r)}
        </button>
    `;
	return _`
        ${a && !i ? _`<span
                  class="flex size-7 shrink-0 cursor-grab items-center justify-center rounded-md hover:bg-muted! active:cursor-grabbing!"
                  aria-hidden="true"
                  @pointerdown=${() => h.onGrab(!0)}
                  @pointerup=${() => h.onGrab(!1)}
                  >${P(D)}</span
              >` : e}
        ${R(r, "size-8")}
        <div class="-ms-1.5 flex min-w-0 grow basis-36 flex-col">
            <input
                type="text"
                autocomplete="off"
                class="h-6 w-full min-w-0 rounded-sm border border-transparent bg-transparent px-1.25 text-sm font-medium text-foreground hover:border-input! focus-visible:border-ring! focus-visible:outline-2 focus-visible:outline-ring/50 disabled:pointer-events-none"
                aria-label=${n("rename", { name: t.label })}
                ?disabled=${i || !!t.error}
                .value=${s(t.name)}
                @input=${(e) => h.onRename(e.target.value)}
            />
            <p class="flex flex-wrap items-center gap-x-2 px-1.5 text-xs text-muted-foreground">
                <span>${f === void 0 ? t.option?.description : m(f)}</span>
                ${t.crop ? _`<span class="inline-flex items-center gap-1">${P(T, "size-3")}${n("cropped")}</span>` : e}
            </p>
            ${l && l.facts.length + l.problems.length > 0 ? _`<p class="flex flex-wrap gap-x-2 px-1.5 text-xs text-muted-foreground">
                      ${l.facts.length > 0 ? _`<span class="min-w-0 wrap-anywhere">${l.facts.join(" · ")}</span>` : e}
                      ${l.problems.map((e) => _`<span class="text-destructive">${e}</span>`)}
                  </p>` : e}
            ${t.controller ? _`<progress
                      class="mx-1.5 my-1 h-1.5 accent-primary"
                      max="100"
                      .value=${t.progress}
                      aria-label=${n("uploading", { name: p })}
                  ></progress>` : e}
            ${t.error ? _`<p class="px-1.5 text-sm text-destructive" role="alert">${t.error}</p>` : e}
        </div>
        <div class="ms-auto flex shrink-0 items-center gap-2">
            ${a ? [u("up", n("moveUp", { name: p }), w, c, () => h.onStep(-1)), u("down", n("moveDown", { name: p }), C, d, () => h.onStep(1))] : e}
            ${l ? u("details", n("details", { name: p }), k, !1, h.onDescribe) : e}
            ${o ? u("crop", n("crop", { name: p }), T, !1, h.onCrop) : e}
            ${u("remove", n("remove", { name: p }), j, !1, h.onRemove)}
        </div>
    `;
}
// src/media-upload.js
var J = /* @__PURE__ */ S({ MediaUpload: () => Y }), Y = class extends a {
	static properties = {
		props: { attribute: !1 },
		upload: { attribute: !1 },
		options: { attribute: !1 },
		controlId: { attribute: !1 },
		describedBy: { attribute: !1 },
		error: { attribute: !1 },
		disabled: { attribute: !1 },
		_isOver: { state: !0 },
		_grabbed: { state: !0 },
		_dragged: { state: !0 },
		_target: { state: !0 },
		_cropped: { state: !0 },
		_details: { state: !0 },
		_isChoosing: { state: !0 },
		_status: { state: !0 }
	};
	#e = new G(this);
	constructor() {
		super(), this.props = void 0, this.upload = void 0, this.options = void 0, this.controlId = "", this.describedBy = void 0, this.error = void 0, this.disabled = !1, this._isOver = !1, this._grabbed = void 0, this._dragged = void 0, this._target = void 0, this._cropped = void 0, this._details = void 0, this._isChoosing = !1, this._status = "";
	}
	set value(e) {
		this.#e.value = e;
	}
	get value() {
		return this.#e.value;
	}
	get t() {
		return d(this.props?.labels ?? {});
	}
	announce(e, t) {
		this._status = this.t(e, t);
	}
	createRenderRoot() {
		return this;
	}
	willUpdate() {
		(this.disabled || !this.isConnected) && (this._isChoosing = !1), this.disabled && (this._details = void 0), (this.disabled || !this.#e.entries.includes(this._cropped)) && (this._cropped = void 0);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this._isChoosing = !1, this._cropped = void 0, this._details = void 0;
	}
	render() {
		let { props: t, disabled: n, t: r } = this;
		if (!t) return e;
		let { entries: i } = this.#e, a = this.#t(), o = a && this.controlId ? `${this.controlId}-limits` : void 0, l = [this.describedBy, o].filter(Boolean).join(" ");
		return _`
            <div
                class="flex flex-col gap-2"
                @dragover=${this.#b}
                @dragleave=${this.#x}
                @drop=${this.#S}
            >
                ${i.length > 0 ? _`<ul class="flex flex-col gap-2">
                          ${V(i, (e) => e, (e, t) => this.#n(e, t))}
                      </ul>` : e}
                <div
                    class="relative flex flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-input p-6 text-center text-sm/relaxed text-balance text-muted-foreground transition-colors has-focus-visible:border-ring! has-focus-visible:outline-2 has-focus-visible:outline-ring/50 has-disabled:opacity-50 data-dragging:bg-muted data-invalid:border-destructive!"
                    ?data-dragging=${this._isOver}
                    ?data-invalid=${!!this.error}
                >
                    <input
                        type="file"
                        id=${this.controlId || e}
                        class="absolute inset-0 size-full cursor-pointer opacity-0 disabled:cursor-not-allowed"
                        accept=${(t.acceptedFileTypes ?? []).join(",")}
                        aria-describedby=${l || e}
                        aria-invalid=${this.error ? "true" : e}
                        ?multiple=${!this.#e.isSingle}
                        ?disabled=${n}
                        @change=${this.#d}
                    />
                    <span class="mb-2 flex size-8 items-center justify-center rounded-lg bg-muted text-foreground">
                        ${P(A)}
                    </span>
                    <p>
                        ${r("drop")}
                        <span class="font-medium text-primary-text underline underline-offset-4">${r("browse")}</span>
                    </p>
                    ${a ? _`<p id=${o ?? e}>${a}</p>` : e}
                </div>
                ${t.existing && this.options ? _`<button
                          type="button"
                          class="${F} ${I} self-start"
                          aria-haspopup="dialog"
                          ?disabled=${n || !this.#e.isSingle && this.#e.room <= 0}
                          @click=${this.#o}
                      >
                          ${P(O)}${r("existing")}
                      </button>` : e}
                ${this._cropped ? this.#r(this._cropped) : e} ${this._isChoosing ? this.#a() : e}
                ${this._details ? this.#i(this._details) : e}
                <p class="sr-only" role="status">${this._status}</p>
            </div>
        `;
	}
	#t() {
		let { props: e, t } = this, n = [e.maxSize && t("maxSize", { size: m(e.maxSize * 1024) }), e.maxFiles > 1 && t("maxFiles", { count: e.maxFiles })].filter(Boolean).join(" · ");
		return n.charAt(0).toLocaleUpperCase(document.documentElement.lang || void 0) + n.slice(1);
	}
	#n(n, r) {
		let i = this.#e, { fields: a, texts: o } = i.details(n);
		return _`
            <li
                class="flex flex-wrap items-center gap-2.5 rounded-lg border border-border px-3 py-2.5 text-sm text-foreground data-dragging:opacity-50 data-drop:outline-2 data-drop:outline-primary data-failed:border-destructive!"
                draggable=${this._grabbed === n ? "true" : e}
                ?data-dragging=${this._dragged === n}
                ?data-drop=${this._target === n}
                ?data-failed=${!!n.error}
                @dragstart=${(e) => this.#g(n, e)}
                @dragover=${(e) => this.#_(n, e)}
                @dragleave=${(e) => {
			e.currentTarget.contains(e.relatedTarget) || (this._target = void 0);
		}}
                @drop=${(e) => this.#v(n, e)}
                @dragend=${() => {
			this._grabbed = this._dragged = this._target = void 0;
		}}
            >
                ${q({
			entry: n,
			t: this.t,
			preview: i.preview(n),
			disabled: this.disabled,
			isMovable: i.isMovable(n),
			isCroppable: i.isCroppable(n),
			line: a.length > 0 && !n.error ? t(a, o, this.props?.languages ?? [], this.t) : void 0,
			isFirst: r === 0,
			isLast: r === i.entries.length - 1,
			onGrab: (e) => this._grabbed = e ? n : void 0,
			onRename: (e) => i.change(n, { name: e }),
			onStep: (e) => this.#p(n, e),
			onCrop: () => this.#c(n),
			onDescribe: () => this.#l(n),
			onRemove: () => this.#f(n)
		})}
            </li>
        `;
	}
	#r(e) {
		return _`
            <media-library-crop
                .dialogId=${`${this.controlId || "media-library"}-crop`}
                .name=${e.name}
                .source=${this.#e.original(e)}
                .crop=${e.crop}
                .t=${this.t}
                @crop=${(t) => this.#e.change(e, { crop: t.detail })}
                @close=${() => this._cropped = void 0}
            ></media-library-crop>
        `;
	}
	#i({ items: e, at: t }) {
		return _`
            <media-library-details
                .dialogId=${`${this.controlId || "media-library"}-details`}
                .items=${e}
                .at=${t}
                .languages=${this.props?.languages ?? []}
                .t=${this.t}
                @describe=${({ detail: e }) => this.#e.describe(e.filter(({ entry: e }) => this.#e.entries.includes(e)))}
                @close=${() => this._details = void 0}
            ></media-library-details>
        `;
	}
	#a() {
		let { entries: e, isSingle: t, room: n } = this.#e;
		return _`
            <media-library-files
                .dialogId=${`${this.controlId || "media-library"}-files`}
                .isSingle=${t}
                .room=${n}
                .held=${e.flatMap((e) => e.existing ?? e.source?.uuid ?? [])}
                .search=${this.options?.search}
                .t=${this.t}
                @choose=${(e) => this.#u(e.detail)}
                @close=${this.#s}
            ></media-library-files>
        `;
	}
	async #o() {
		await import("./existing-files.js"), this._isChoosing = !0;
	}
	async #s() {
		this._isChoosing = !1, await this.updateComplete, this.querySelector("button[aria-haspopup=dialog]:not([data-action])")?.disabled && this.#h(this.#e.entries.at(-1), "remove")?.focus();
	}
	async #c(e) {
		await import("./crop-editor.js"), this._cropped = e;
	}
	async #l(e) {
		await import("./details-editor.js");
		let t = this.#e, n = t.entries.filter((e) => !e.error && t.details(e).fields.length > 0);
		this._details = {
			items: n.map((e) => ({
				entry: e,
				name: e.name,
				picture: t.preview(e) && (t.original(e) ?? t.preview(e)),
				...t.details(e)
			})),
			at: n.indexOf(e)
		};
	}
	#u(e) {
		this.#e.copy(e), this._status = e.map(({ label: e }) => this.t("existingAdded", { name: e })).join(" ");
	}
	#d({ target: e }) {
		let t = [...e.files];
		e.value = "", this.#e.add(t);
	}
	async #f(e) {
		let t = this.#e.entries.indexOf(e);
		this.#e.remove(e), this.announce("removed", { name: e.name }), await this.updateComplete;
		let n = this.#e.entries[t] ?? this.#e.entries[t - 1];
		(n ? this.#h(n, "remove") : this.querySelector("input[type=file]"))?.focus();
	}
	async #p(e, t) {
		this.#m(e, this.#e.entries.indexOf(e) + t), await this.updateComplete;
		let [n, r] = t < 0 ? ["up", "down"] : ["down", "up"], i = this.#h(e, n);
		(i?.disabled ? this.#h(e, r) : i)?.focus();
	}
	#m(e, t) {
		this.#e.move(e, t), this.announce("moved", {
			name: e.name,
			position: t + 1,
			count: this.#e.entries.length
		});
	}
	#h(e, t) {
		return this.querySelectorAll("li")[this.#e.entries.indexOf(e)]?.querySelector(`[data-action=${t}]`);
	}
	#g(e, t) {
		this._grabbed === e && t.dataTransfer && (this._dragged = e, t.dataTransfer.effectAllowed = "move", t.dataTransfer.setData("text/plain", e.name));
	}
	#_(e, t) {
		this._dragged && this._dragged !== e && !e.error && (t.preventDefault(), t.dataTransfer && (t.dataTransfer.dropEffect = "move"), this._target = e);
	}
	#v(e, t) {
		let n = this._dragged;
		n && (t.preventDefault(), n !== e && this.#m(n, this.#e.entries.indexOf(e)));
	}
	#y(e) {
		return !this._dragged && [...e.dataTransfer?.types ?? []].includes("Files");
	}
	#b(e) {
		this.#y(e) && (e.preventDefault(), e.dataTransfer.dropEffect = this.disabled ? "none" : "copy", this._isOver = !this.disabled);
	}
	#x(e) {
		e.currentTarget.contains(e.relatedTarget) || (this._isOver = !1);
	}
	#S(e) {
		this.#y(e) && (e.preventDefault(), this._isOver = !1, this.#e.add([...e.dataTransfer.files]));
	}
};
customElements.define("media-library-upload", Y);
export { Y as MediaUpload, L as a, P as c, I as i, V as n, z as o, F as r, R as s, J as t };
