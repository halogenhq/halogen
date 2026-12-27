import { HALOGEN_CHANGE as e, errorMessage as t, fieldErrors as n } from "@halogenhq/core";
// \0rolldown/runtime.js
var r = Object.defineProperty, i = (e, t) => {
	let n = Object.setPrototypeOf({}, null);
	for (var i in e) r(n, i, {
		get: e[i],
		enumerable: !0
	});
	return t & 1 || r(n, Symbol.toStringTag, { value: "Module" }), t & 2 ? n : Object.preventExtensions(n);
}, a = globalThis, o = a.ShadowRoot && (a.ShadyCSS === void 0 || a.ShadyCSS.nativeShadow) && "adoptedStyleSheets" in Document.prototype && "replace" in CSSStyleSheet.prototype, s = Symbol(), c = /* @__PURE__ */ new WeakMap(), l = class {
	constructor(e, t, n) {
		if (this._$cssResult$ = !0, n !== s) throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");
		this.cssText = e, this.t = t;
	}
	get styleSheet() {
		let e = this.o, t = this.t;
		if (o && e === void 0) {
			let n = t !== void 0 && t.length === 1;
			n && (e = c.get(t)), e === void 0 && ((this.o = e = new CSSStyleSheet()).replaceSync(this.cssText), n && c.set(t, e));
		}
		return e;
	}
	toString() {
		return this.cssText;
	}
}, u = (e) => new l(typeof e == "string" ? e : e + "", void 0, s), d = (e, t) => {
	if (o) e.adoptedStyleSheets = t.map((e) => e instanceof CSSStyleSheet ? e : e.styleSheet);
	else for (let n of t) {
		let t = document.createElement("style"), r = a.litNonce;
		r !== void 0 && t.setAttribute("nonce", r), t.textContent = n.cssText, e.appendChild(t);
	}
}, f = o ? (e) => e : (e) => e instanceof CSSStyleSheet ? ((e) => {
	let t = "";
	for (let n of e.cssRules) t += n.cssText;
	return u(t);
})(e) : e, { is: p, defineProperty: m, getOwnPropertyDescriptor: ee, getOwnPropertyNames: te, getOwnPropertySymbols: ne, getPrototypeOf: re } = Object, h = globalThis, ie = h.trustedTypes, ae = ie ? ie.emptyScript : "", oe = h.reactiveElementPolyfillSupport, g = (e, t) => e, _ = {
	toAttribute(e, t) {
		switch (t) {
			case Boolean:
				e = e ? ae : null;
				break;
			case Object:
			case Array: e = e == null ? e : JSON.stringify(e);
		}
		return e;
	},
	fromAttribute(e, t) {
		let n = e;
		switch (t) {
			case Boolean:
				n = e !== null;
				break;
			case Number:
				n = e === null ? null : Number(e);
				break;
			case Object:
			case Array: try {
				n = JSON.parse(e);
			} catch {
				n = null;
			}
		}
		return n;
	}
}, se = (e, t) => !p(e, t), ce = {
	attribute: !0,
	type: String,
	converter: _,
	reflect: !1,
	useDefault: !1,
	hasChanged: se
};
Symbol.metadata ??= Symbol("metadata"), h.litPropertyMetadata ??= /* @__PURE__ */ new WeakMap();
var v = class extends HTMLElement {
	static addInitializer(e) {
		this._$Ei(), (this.l ??= []).push(e);
	}
	static get observedAttributes() {
		return this.finalize(), this._$Eh && [...this._$Eh.keys()];
	}
	static createProperty(e, t = ce) {
		if (t.state && (t.attribute = !1), this._$Ei(), this.prototype.hasOwnProperty(e) && ((t = Object.create(t)).wrapped = !0), this.elementProperties.set(e, t), !t.noAccessor) {
			let n = Symbol(), r = this.getPropertyDescriptor(e, n, t);
			r !== void 0 && m(this.prototype, e, r);
		}
	}
	static getPropertyDescriptor(e, t, n) {
		let { get: r, set: i } = ee(this.prototype, e) ?? {
			get() {
				return this[t];
			},
			set(e) {
				this[t] = e;
			}
		};
		return {
			get: r,
			set(t) {
				let a = r?.call(this);
				i?.call(this, t), this.requestUpdate(e, a, n);
			},
			configurable: !0,
			enumerable: !0
		};
	}
	static getPropertyOptions(e) {
		return this.elementProperties.get(e) ?? ce;
	}
	static _$Ei() {
		if (this.hasOwnProperty(g("elementProperties"))) return;
		let e = re(this);
		e.finalize(), e.l !== void 0 && (this.l = [...e.l]), this.elementProperties = new Map(e.elementProperties);
	}
	static finalize() {
		if (this.hasOwnProperty(g("finalized"))) return;
		if (this.finalized = !0, this._$Ei(), this.hasOwnProperty(g("properties"))) {
			let e = this.properties, t = [...te(e), ...ne(e)];
			for (let n of t) this.createProperty(n, e[n]);
		}
		let e = this[Symbol.metadata];
		if (e !== null) {
			let t = litPropertyMetadata.get(e);
			if (t !== void 0) for (let [e, n] of t) this.elementProperties.set(e, n);
		}
		this._$Eh = /* @__PURE__ */ new Map();
		for (let [e, t] of this.elementProperties) {
			let n = this._$Eu(e, t);
			n !== void 0 && this._$Eh.set(n, e);
		}
		this.elementStyles = this.finalizeStyles(this.styles);
	}
	static finalizeStyles(e) {
		let t = [];
		if (Array.isArray(e)) {
			let n = new Set(e.flat(1 / 0).reverse());
			for (let e of n) t.unshift(f(e));
		} else e !== void 0 && t.push(f(e));
		return t;
	}
	static _$Eu(e, t) {
		let n = t.attribute;
		return !1 === n ? void 0 : typeof n == "string" ? n : typeof e == "string" ? e.toLowerCase() : void 0;
	}
	constructor() {
		super(), this._$Ep = void 0, this.isUpdatePending = !1, this.hasUpdated = !1, this._$Em = null, this._$Ev();
	}
	_$Ev() {
		this._$ES = new Promise((e) => this.enableUpdating = e), this._$AL = /* @__PURE__ */ new Map(), this._$E_(), this.requestUpdate(), this.constructor.l?.forEach((e) => e(this));
	}
	addController(e) {
		(this._$EO ??= /* @__PURE__ */ new Set()).add(e), this.renderRoot !== void 0 && this.isConnected && e.hostConnected?.();
	}
	removeController(e) {
		this._$EO?.delete(e);
	}
	_$E_() {
		let e = /* @__PURE__ */ new Map(), t = this.constructor.elementProperties;
		for (let n of t.keys()) this.hasOwnProperty(n) && (e.set(n, this[n]), delete this[n]);
		e.size > 0 && (this._$Ep = e);
	}
	createRenderRoot() {
		let e = this.shadowRoot ?? this.attachShadow(this.constructor.shadowRootOptions);
		return d(e, this.constructor.elementStyles), e;
	}
	connectedCallback() {
		this.renderRoot ??= this.createRenderRoot(), this.enableUpdating(!0), this._$EO?.forEach((e) => e.hostConnected?.());
	}
	enableUpdating(e) {}
	disconnectedCallback() {
		this._$EO?.forEach((e) => e.hostDisconnected?.());
	}
	attributeChangedCallback(e, t, n) {
		this._$AK(e, n);
	}
	_$ET(e, t) {
		let n = this.constructor.elementProperties.get(e), r = this.constructor._$Eu(e, n);
		if (r !== void 0 && !0 === n.reflect) {
			let i = (n.converter?.toAttribute === void 0 ? _ : n.converter).toAttribute(t, n.type);
			this._$Em = e, i == null ? this.removeAttribute(r) : this.setAttribute(r, i), this._$Em = null;
		}
	}
	_$AK(e, t) {
		let n = this.constructor, r = n._$Eh.get(e);
		if (r !== void 0 && this._$Em !== r) {
			let e = n.getPropertyOptions(r), i = typeof e.converter == "function" ? { fromAttribute: e.converter } : e.converter?.fromAttribute === void 0 ? _ : e.converter;
			this._$Em = r;
			let a = i.fromAttribute(t, e.type);
			this[r] = a ?? this._$Ej?.get(r) ?? a, this._$Em = null;
		}
	}
	requestUpdate(e, t, n, r = !1, i) {
		if (e !== void 0) {
			let a = this.constructor;
			if (!1 === r && (i = this[e]), n ??= a.getPropertyOptions(e), !((n.hasChanged ?? se)(i, t) || n.useDefault && n.reflect && i === this._$Ej?.get(e) && !this.hasAttribute(a._$Eu(e, n)))) return;
			this.C(e, t, n);
		}
		!1 === this.isUpdatePending && (this._$ES = this._$EP());
	}
	C(e, t, { useDefault: n, reflect: r, wrapped: i }, a) {
		n && !(this._$Ej ??= /* @__PURE__ */ new Map()).has(e) && (this._$Ej.set(e, a ?? t ?? this[e]), !0 !== i || a !== void 0) || (this._$AL.has(e) || (this.hasUpdated || n || (t = void 0), this._$AL.set(e, t)), !0 === r && this._$Em !== e && (this._$Eq ??= /* @__PURE__ */ new Set()).add(e));
	}
	async _$EP() {
		this.isUpdatePending = !0;
		try {
			await this._$ES;
		} catch (e) {
			Promise.reject(e);
		}
		let e = this.scheduleUpdate();
		return e != null && await e, !this.isUpdatePending;
	}
	scheduleUpdate() {
		return this.performUpdate();
	}
	performUpdate() {
		if (!this.isUpdatePending) return;
		if (!this.hasUpdated) {
			if (this.renderRoot ??= this.createRenderRoot(), this._$Ep) {
				for (let [e, t] of this._$Ep) this[e] = t;
				this._$Ep = void 0;
			}
			let e = this.constructor.elementProperties;
			if (e.size > 0) for (let [t, n] of e) {
				let { wrapped: e } = n, r = this[t];
				!0 !== e || this._$AL.has(t) || r === void 0 || this.C(t, void 0, n, r);
			}
		}
		let e = !1, t = this._$AL;
		try {
			e = this.shouldUpdate(t), e ? (this.willUpdate(t), this._$EO?.forEach((e) => e.hostUpdate?.()), this.update(t)) : this._$EM();
		} catch (t) {
			throw e = !1, this._$EM(), t;
		}
		e && this._$AE(t);
	}
	willUpdate(e) {}
	_$AE(e) {
		this._$EO?.forEach((e) => e.hostUpdated?.()), this.hasUpdated || (this.hasUpdated = !0, this.firstUpdated(e)), this.updated(e);
	}
	_$EM() {
		this._$AL = /* @__PURE__ */ new Map(), this.isUpdatePending = !1;
	}
	get updateComplete() {
		return this.getUpdateComplete();
	}
	getUpdateComplete() {
		return this._$ES;
	}
	shouldUpdate(e) {
		return !0;
	}
	update(e) {
		this._$Eq &&= this._$Eq.forEach((e) => this._$ET(e, this[e])), this._$EM();
	}
	updated(e) {}
	firstUpdated(e) {}
};
v.elementStyles = [], v.shadowRootOptions = { mode: "open" }, v[g("elementProperties")] = /* @__PURE__ */ new Map(), v[g("finalized")] = /* @__PURE__ */ new Map(), oe?.({ ReactiveElement: v }), (h.reactiveElementVersions ??= []).push("2.1.2");
// ../../../node_modules/lit-html/lit-html.js
var y = globalThis, le = (e) => e, b = y.trustedTypes, ue = b ? b.createPolicy("lit-html", { createHTML: (e) => e }) : void 0, x = "$lit$", S = `lit$${Math.random().toFixed(9).slice(2)}$`, C = "?" + S, de = `<${C}>`, w = document, T = () => w.createComment(""), E = (e) => e === null || typeof e != "object" && typeof e != "function", D = Array.isArray, O = (e) => D(e) || typeof e?.[Symbol.iterator] == "function", k = "[ 	\n\f\r]", A = /<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g, fe = /-->/g, pe = />/g, j = RegExp(`>|${k}(?:([^\\s"'>=/]+)(${k}*=${k}*(?:[^ 	
\r"'\`<>=]|("|')|))|$)`, "g"), me = /'/g, he = /"/g, ge = /^(?:script|style|textarea|title)$/i, M = ((e) => (t, ...n) => ({
	_$litType$: e,
	strings: t,
	values: n
}))(1), N = Symbol.for("lit-noChange"), P = Symbol.for("lit-nothing"), _e = /* @__PURE__ */ new WeakMap(), F = w.createTreeWalker(w, 129);
function ve(e, t) {
	if (!D(e) || !e.hasOwnProperty("raw")) throw Error("invalid template strings array");
	return ue === void 0 ? t : ue.createHTML(t);
}
var ye = (e, t) => {
	let n = e.length - 1, r = [], i, a = t === 2 ? "<svg>" : t === 3 ? "<math>" : "", o = A;
	for (let t = 0; t < n; t++) {
		let n = e[t], s, c, l = -1, u = 0;
		for (; u < n.length && (o.lastIndex = u, c = o.exec(n), c !== null);) u = o.lastIndex, o === A ? c[1] === "!--" ? o = fe : c[1] === void 0 ? c[2] === void 0 ? c[3] !== void 0 && (o = j) : (ge.test(c[2]) && (i = RegExp("</" + c[2], "g")), o = j) : o = pe : o === j ? c[0] === ">" ? (o = i ?? A, l = -1) : c[1] === void 0 ? l = -2 : (l = o.lastIndex - c[2].length, s = c[1], o = c[3] === void 0 ? j : c[3] === "\"" ? he : me) : o === he || o === me ? o = j : o === fe || o === pe ? o = A : (o = j, i = void 0);
		let d = o === j && e[t + 1].startsWith("/>") ? " " : "";
		a += o === A ? n + de : l >= 0 ? (r.push(s), n.slice(0, l) + x + n.slice(l) + S + d) : n + S + (l === -2 ? t : d);
	}
	return [ve(e, a + (e[n] || "<?>") + (t === 2 ? "</svg>" : t === 3 ? "</math>" : "")), r];
}, I = class e {
	constructor({ strings: t, _$litType$: n }, r) {
		let i;
		this.parts = [];
		let a = 0, o = 0, s = t.length - 1, c = this.parts, [l, u] = ye(t, n);
		if (this.el = e.createElement(l, r), F.currentNode = this.el.content, n === 2 || n === 3) {
			let e = this.el.content.firstChild;
			e.replaceWith(...e.childNodes);
		}
		for (; (i = F.nextNode()) !== null && c.length < s;) {
			if (i.nodeType === 1) {
				if (i.hasAttributes()) for (let e of i.getAttributeNames()) if (e.endsWith(x)) {
					let t = u[o++], n = i.getAttribute(e).split(S), r = /([.?@])?(.*)/.exec(t);
					c.push({
						type: 1,
						index: a,
						name: r[2],
						strings: n,
						ctor: r[1] === "." ? xe : r[1] === "?" ? Se : r[1] === "@" ? Ce : z
					}), i.removeAttribute(e);
				} else e.startsWith(S) && (c.push({
					type: 6,
					index: a
				}), i.removeAttribute(e));
				if (ge.test(i.tagName)) {
					let e = i.textContent.split(S), t = e.length - 1;
					if (t > 0) {
						i.textContent = b ? b.emptyScript : "";
						for (let n = 0; n < t; n++) i.append(e[n], T()), F.nextNode(), c.push({
							type: 2,
							index: ++a
						});
						i.append(e[t], T());
					}
				}
			} else if (i.nodeType === 8) {
				if (i.data === C) c.push({
					type: 2,
					index: a
				});
				else {
					let e = -1;
					for (; (e = i.data.indexOf(S, e + 1)) !== -1;) c.push({
						type: 7,
						index: a
					}), e += S.length - 1;
				}
			}
			a++;
		}
	}
	static createElement(e, t) {
		let n = w.createElement("template");
		return n.innerHTML = e, n;
	}
};
function L(e, t, n = e, r) {
	if (t === N) return t;
	let i = r === void 0 ? n._$Cl : n._$Co?.[r], a = E(t) ? void 0 : t._$litDirective$;
	return i?.constructor !== a && (i?._$AO?.(!1), a === void 0 ? i = void 0 : (i = new a(e), i._$AT(e, n, r)), r === void 0 ? n._$Cl = i : (n._$Co ??= [])[r] = i), i !== void 0 && (t = L(e, i._$AS(e, t.values), i, r)), t;
}
var be = class {
	constructor(e, t) {
		this._$AV = [], this._$AN = void 0, this._$AD = e, this._$AM = t;
	}
	get parentNode() {
		return this._$AM.parentNode;
	}
	get _$AU() {
		return this._$AM._$AU;
	}
	u(e) {
		let { el: { content: t }, parts: n } = this._$AD, r = (e?.creationScope ?? w).importNode(t, !0);
		F.currentNode = r;
		let i = F.nextNode(), a = 0, o = 0, s = n[0];
		for (; s !== void 0;) {
			if (a === s.index) {
				let t;
				s.type === 2 ? t = new R(i, i.nextSibling, this, e) : s.type === 1 ? t = new s.ctor(i, s.name, s.strings, this, e) : s.type === 6 && (t = new we(i, this, e)), this._$AV.push(t), s = n[++o];
			}
			a !== s?.index && (i = F.nextNode(), a++);
		}
		return F.currentNode = w, r;
	}
	p(e) {
		let t = 0;
		for (let n of this._$AV) n !== void 0 && (n.strings === void 0 ? n._$AI(e[t]) : (n._$AI(e, n, t), t += n.strings.length - 2)), t++;
	}
}, R = class e {
	get _$AU() {
		return this._$AM?._$AU ?? this._$Cv;
	}
	constructor(e, t, n, r) {
		this.type = 2, this._$AH = P, this._$AN = void 0, this._$AA = e, this._$AB = t, this._$AM = n, this.options = r, this._$Cv = r?.isConnected ?? !0;
	}
	get parentNode() {
		let e = this._$AA.parentNode, t = this._$AM;
		return t !== void 0 && e?.nodeType === 11 && (e = t.parentNode), e;
	}
	get startNode() {
		return this._$AA;
	}
	get endNode() {
		return this._$AB;
	}
	_$AI(e, t = this) {
		e = L(this, e, t), E(e) ? e === P || e == null || e === "" ? (this._$AH !== P && this._$AR(), this._$AH = P) : e !== this._$AH && e !== N && this._(e) : e._$litType$ === void 0 ? e.nodeType === void 0 ? O(e) ? this.k(e) : this._(e) : this.T(e) : this.$(e);
	}
	O(e) {
		return this._$AA.parentNode.insertBefore(e, this._$AB);
	}
	T(e) {
		this._$AH !== e && (this._$AR(), this._$AH = this.O(e));
	}
	_(e) {
		this._$AH !== P && E(this._$AH) ? this._$AA.nextSibling.data = e : this.T(w.createTextNode(e)), this._$AH = e;
	}
	$(e) {
		let { values: t, _$litType$: n } = e, r = typeof n == "number" ? this._$AC(e) : (n.el === void 0 && (n.el = I.createElement(ve(n.h, n.h[0]), this.options)), n);
		if (this._$AH?._$AD === r) this._$AH.p(t);
		else {
			let e = new be(r, this), n = e.u(this.options);
			e.p(t), this.T(n), this._$AH = e;
		}
	}
	_$AC(e) {
		let t = _e.get(e.strings);
		return t === void 0 && _e.set(e.strings, t = new I(e)), t;
	}
	k(t) {
		D(this._$AH) || (this._$AH = [], this._$AR());
		let n = this._$AH, r, i = 0;
		for (let a of t) i === n.length ? n.push(r = new e(this.O(T()), this.O(T()), this, this.options)) : r = n[i], r._$AI(a), i++;
		i < n.length && (this._$AR(r && r._$AB.nextSibling, i), n.length = i);
	}
	_$AR(e = this._$AA.nextSibling, t) {
		for (this._$AP?.(!1, !0, t); e !== this._$AB;) {
			let t = le(e).nextSibling;
			le(e).remove(), e = t;
		}
	}
	setConnected(e) {
		this._$AM === void 0 && (this._$Cv = e, this._$AP?.(e));
	}
}, z = class {
	get tagName() {
		return this.element.tagName;
	}
	get _$AU() {
		return this._$AM._$AU;
	}
	constructor(e, t, n, r, i) {
		this.type = 1, this._$AH = P, this._$AN = void 0, this.element = e, this.name = t, this._$AM = r, this.options = i, n.length > 2 || n[0] !== "" || n[1] !== "" ? (this._$AH = Array(n.length - 1).fill(/* @__PURE__ */ new String()), this.strings = n) : this._$AH = P;
	}
	_$AI(e, t = this, n, r) {
		let i = this.strings, a = !1;
		if (i === void 0) e = L(this, e, t, 0), a = !E(e) || e !== this._$AH && e !== N, a && (this._$AH = e);
		else {
			let r = e, o, s;
			for (e = i[0], o = 0; o < i.length - 1; o++) s = L(this, r[n + o], t, o), s === N && (s = this._$AH[o]), a ||= !E(s) || s !== this._$AH[o], s === P ? e = P : e !== P && (e += (s ?? "") + i[o + 1]), this._$AH[o] = s;
		}
		a && !r && this.j(e);
	}
	j(e) {
		e === P ? this.element.removeAttribute(this.name) : this.element.setAttribute(this.name, e ?? "");
	}
}, xe = class extends z {
	constructor() {
		super(...arguments), this.type = 3;
	}
	j(e) {
		this.element[this.name] = e === P ? void 0 : e;
	}
}, Se = class extends z {
	constructor() {
		super(...arguments), this.type = 4;
	}
	j(e) {
		this.element.toggleAttribute(this.name, !!e && e !== P);
	}
}, Ce = class extends z {
	constructor(e, t, n, r, i) {
		super(e, t, n, r, i), this.type = 5;
	}
	_$AI(e, t = this) {
		if ((e = L(this, e, t, 0) ?? P) === N) return;
		let n = this._$AH, r = e === P && n !== P || e.capture !== n.capture || e.once !== n.once || e.passive !== n.passive, i = e !== P && (n === P || r);
		r && this.element.removeEventListener(this.name, this, n), i && this.element.addEventListener(this.name, this, e), this._$AH = e;
	}
	handleEvent(e) {
		typeof this._$AH == "function" ? this._$AH.call(this.options?.host ?? this.element, e) : this._$AH.handleEvent(e);
	}
}, we = class {
	constructor(e, t, n) {
		this.element = e, this.type = 6, this._$AN = void 0, this._$AM = t, this.options = n;
	}
	get _$AU() {
		return this._$AM._$AU;
	}
	_$AI(e) {
		L(this, e);
	}
}, Te = {
	M: x,
	P: S,
	A: C,
	C: 1,
	L: ye,
	R: be,
	D: O,
	V: L,
	I: R,
	H: z,
	N: Se,
	U: Ce,
	B: xe,
	F: we
};
(0, y.litHtmlPolyfillSupport)?.(I, R), (y.litHtmlVersions ??= []).push("3.3.3");
var Ee = (e, t, n) => {
	let r = n?.renderBefore ?? t, i = r._$litPart$;
	if (i === void 0) {
		let e = n?.renderBefore ?? null;
		r._$litPart$ = i = new R(t.insertBefore(T(), e), e, void 0, n ?? {});
	}
	return i._$AI(e), i;
}, B = globalThis, V = class extends v {
	constructor() {
		super(...arguments), this.renderOptions = { host: this }, this._$Do = void 0;
	}
	createRenderRoot() {
		let e = super.createRenderRoot();
		return this.renderOptions.renderBefore ??= e.firstChild, e;
	}
	update(e) {
		let t = this.render();
		this.hasUpdated || (this.renderOptions.isConnected = this.isConnected), super.update(e), this._$Do = Ee(t, this.renderRoot, this.renderOptions);
	}
	connectedCallback() {
		super.connectedCallback(), this._$Do?.setConnected(!0);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this._$Do?.setConnected(!1);
	}
	render() {
		return N;
	}
};
V._$litElement$ = !0, V.finalized = !0, B.litElementHydrateSupport?.({ LitElement: V }), (0, B.litElementPolyfillSupport)?.({ LitElement: V }), (B.litElementVersions ??= []).push("4.2.2");
// ../../../node_modules/lit-html/directive.js
var H = {
	ATTRIBUTE: 1,
	CHILD: 2,
	PROPERTY: 3,
	BOOLEAN_ATTRIBUTE: 4,
	EVENT: 5,
	ELEMENT: 6
}, U = (e) => (...t) => ({
	_$litDirective$: e,
	values: t
}), W = class {
	constructor(e) {}
	get _$AU() {
		return this._$AM._$AU;
	}
	_$AT(e, t, n) {
		this._$Ct = e, this._$AM = t, this._$Ci = n;
	}
	_$AS(e, t) {
		return this.update(e, t);
	}
	update(e, t) {
		return this.render(...t);
	}
}, { I: De } = Te, Oe = (e) => e, ke = (e) => e.strings === void 0, Ae = () => document.createComment(""), G = (e, t, n) => {
	let r = e._$AA.parentNode, i = t === void 0 ? e._$AB : t._$AA;
	if (n === void 0) n = new De(r.insertBefore(Ae(), i), r.insertBefore(Ae(), i), e, e.options);
	else {
		let t = n._$AB.nextSibling, a = n._$AM, o = a !== e;
		if (o) {
			let t;
			n._$AQ?.(e), n._$AM = e, n._$AP !== void 0 && (t = e._$AU) !== a._$AU && n._$AP(t);
		}
		if (t !== i || o) {
			let e = n._$AA;
			for (; e !== t;) {
				let t = Oe(e).nextSibling;
				Oe(r).insertBefore(e, i), e = t;
			}
		}
	}
	return n;
}, K = (e, t, n = e) => (e._$AI(t, n), e), je = {}, Me = (e, t = je) => e._$AH = t, Ne = (e) => e._$AH, q = (e) => {
	e._$AR(), e._$AA.remove();
}, Pe = U(class extends W {
	constructor(e) {
		if (super(e), e.type !== H.PROPERTY && e.type !== H.ATTRIBUTE && e.type !== H.BOOLEAN_ATTRIBUTE) throw Error("The `live` directive is not allowed on child or event bindings");
		if (!ke(e)) throw Error("`live` bindings can only contain a single expression");
	}
	render(e) {
		return e;
	}
	update(e, [t]) {
		if (t === N || t === P) return t;
		let n = e.element, r = e.name;
		if (e.type === H.PROPERTY) {
			if (t === n[r]) return N;
		} else if (e.type === H.BOOLEAN_ATTRIBUTE) {
			if (!!t === n.hasAttribute(r)) return N;
		} else if (e.type === H.ATTRIBUTE && n.getAttribute(r) === t + "") return N;
		return Me(e), t;
	}
}), Fe = "\n<svg\n  class=\"lucide lucide-arrow-down\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M12 5v14\" />\n  <path d=\"m19 12-7 7-7-7\" />\n</svg>\n", Ie = "\n<svg\n  class=\"lucide lucide-arrow-up\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m5 12 7-7 7 7\" />\n  <path d=\"M12 19V5\" />\n</svg>\n", Le = "\n<svg\n  class=\"lucide lucide-crop\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M6 2v14a2 2 0 0 0 2 2h14\" />\n  <path d=\"M18 22V8a2 2 0 0 0-2-2H2\" />\n</svg>\n", Re = "\n<svg\n  class=\"lucide lucide-file\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z\" />\n  <path d=\"M14 2v5a1 1 0 0 0 1 1h5\" />\n</svg>\n", ze = "\n<svg\n  class=\"lucide lucide-grip-vertical\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <circle cx=\"9\" cy=\"12\" r=\"1\" />\n  <circle cx=\"9\" cy=\"5\" r=\"1\" />\n  <circle cx=\"9\" cy=\"19\" r=\"1\" />\n  <circle cx=\"15\" cy=\"12\" r=\"1\" />\n  <circle cx=\"15\" cy=\"5\" r=\"1\" />\n  <circle cx=\"15\" cy=\"19\" r=\"1\" />\n</svg>\n", Be = "\n<svg\n  class=\"lucide lucide-images\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"m22 11-1.296-1.296a2.4 2.4 0 0 0-3.408 0L11 16\" />\n  <path d=\"M4 8a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2\" />\n  <circle cx=\"13\" cy=\"7\" r=\"1\" fill=\"currentColor\" />\n  <rect x=\"8\" y=\"2\" width=\"14\" height=\"14\" rx=\"2\" />\n</svg>\n", Ve = "\n<svg\n  class=\"lucide lucide-upload\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M12 3v12\" />\n  <path d=\"m17 8-5-5-5 5\" />\n  <path d=\"M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4\" />\n</svg>\n", He = "\n<svg\n  class=\"lucide lucide-x\"\n  xmlns=\"http://www.w3.org/2000/svg\"\n  width=\"24\"\n  height=\"24\"\n  viewBox=\"0 0 24 24\"\n  fill=\"none\"\n  stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"\n  stroke-linejoin=\"round\"\n>\n  <path d=\"M18 6 6 18\" />\n  <path d=\"m6 6 12 12\" />\n</svg>\n", J = class extends W {
	constructor(e) {
		if (super(e), this.it = P, e.type !== H.CHILD) throw Error(this.constructor.directiveName + "() can only be used in child bindings");
	}
	render(e) {
		if (e === P || e == null) return this._t = void 0, this.it = e;
		if (e === N) return e;
		if (typeof e != "string") throw Error(this.constructor.directiveName + "() called with a non-string value");
		if (e === this.it) return this._t;
		this.it = e;
		let t = [e];
		return t.raw = t, this._t = {
			_$litType$: this.constructor.resultType,
			strings: t,
			values: []
		};
	}
};
J.directiveName = "unsafeHTML", J.resultType = 1;
var Ue = U(J);
// src/icons.js
function Y(e, t = "size-4") {
	return M`<span class="flex shrink-0 ${t} *:size-full" aria-hidden="true">${Ue(e)}</span>`;
}
// src/parts.js
var X = "inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center gap-1.5 rounded-lg px-2.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50", We = "border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!", Ge = "bg-primary text-primary-foreground hover:bg-primary/80!";
function Ke(e, t) {
	return M`
        <span
            class="relative flex shrink-0 items-center justify-center overflow-hidden rounded-sm bg-muted text-muted-foreground ${t}"
        >
            ${Y(Re)}
            ${e ? M`<img
                      class="absolute inset-0 size-full bg-muted object-cover"
                      alt=""
                      loading="lazy"
                      src=${e}
                      @error=${(e) => e.target.hidden = !0}
                  />` : P}
        </span>
    `;
}
function qe({ id: e, title: t, description: n, size: r, content: i, footer: a, focused: o = !1, onEnter: s, onClose: c }) {
	return M`
        <dialog
            class="m-auto w-full max-w-[calc(100%-2rem)] flex-col gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground outline-1 outline-foreground/10 backdrop:window-scrim backdrop:backdrop-blur-xs open:flex ${r}"
            aria-labelledby="${e}-title"
            aria-describedby=${n ? `${e}-description` : P}
            closedby="any"
            ?autofocus=${o}
            @keydown=${(e) => {
		e.stopPropagation(), e.key === "Enter" && e.target instanceof HTMLInputElement && (e.preventDefault(), s?.());
	}}
            @close=${c}
        >
            <h2 id="${e}-title" class="text-base leading-none font-medium">${t}</h2>
            ${n ? M`<p id="${e}-description" class="text-muted-foreground">${n}</p>` : P}
            ${i}
            <div class="-mx-4 -mb-4 flex items-center gap-2 rounded-b-xl border-t border-border bg-muted/50 p-4">
                ${a}
            </div>
        </dialog>
    `;
}
// ../../../node_modules/lit-html/directives/repeat.js
var Je = (e, t, n) => {
	let r = /* @__PURE__ */ new Map();
	for (let i = t; i <= n; i++) r.set(e[i], i);
	return r;
}, Ye = U(class extends W {
	constructor(e) {
		if (super(e), e.type !== H.CHILD) throw Error("repeat() can only be used in text expressions");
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
	update(e, [t, n, r]) {
		let i = Ne(e), { values: a, keys: o } = this.dt(t, n, r);
		if (!Array.isArray(i)) return this.ut = o, a;
		let s = this.ut ??= [], c = [], l, u, d = 0, f = i.length - 1, p = 0, m = a.length - 1;
		for (; d <= f && p <= m;) if (i[d] === null) d++;
		else if (i[f] === null) f--;
		else if (s[d] === o[p]) c[p] = K(i[d], a[p]), d++, p++;
		else if (s[f] === o[m]) c[m] = K(i[f], a[m]), f--, m--;
		else if (s[d] === o[m]) c[m] = K(i[d], a[m]), G(e, c[m + 1], i[d]), d++, m--;
		else if (s[f] === o[p]) c[p] = K(i[f], a[p]), G(e, i[d], i[f]), f--, p++;
		else if (l === void 0 && (l = Je(o, p, m), u = Je(s, d, f)), l.has(s[d])) {
			if (l.has(s[f])) {
				let t = u.get(o[p]), n = t === void 0 ? null : i[t];
				if (n === null) {
					let t = G(e, i[d]);
					K(t, a[p]), c[p] = t;
				} else c[p] = K(n, a[p]), G(e, i[d], n), i[t] = null;
				p++;
			} else q(i[f]), f--;
		} else q(i[d]), d++;
		for (; p <= m;) {
			let t = G(e, c[m + 1]);
			K(t, a[p]), c[p++] = t;
		}
		for (; d <= f;) {
			let e = i[d++];
			e !== null && q(e);
		}
		return this.ut = o, Me(e, c), N;
	}
}), Xe = [
	"byte",
	"kilobyte",
	"megabyte",
	"gigabyte"
], Ze = () => document.documentElement.lang || void 0;
function Qe(e) {
	return (t, n = {}) => {
		let r = (e[t] ?? t).split("|");
		return r[$e(n.count, r.length)].replace(/:(\w+)/g, (e, t) => t in n ? String(n[t]) : e);
	};
}
function $e(e, t) {
	if (typeof e != "number" || t === 1) return 0;
	let n = new Intl.PluralRules(Ze()), r = n.resolvedOptions().pluralCategories, i = [
		"zero",
		"one",
		"two",
		"few",
		"many",
		"other"
	].filter((e) => r.includes(e));
	return Math.min(i.indexOf(n.select(e)), t - 1);
}
function Z(e) {
	let t = 0, n = e;
	for (; n >= 1024 && t < Xe.length - 1;) n /= 1024, t += 1;
	return new Intl.NumberFormat(Ze(), {
		style: "unit",
		unit: Xe[t],
		unitDisplay: "short",
		maximumFractionDigits: t < 2 ? 0 : 1
	}).format(n);
}
// src/media-list.js
function et(e, t) {
	return e.length === 0 || t.type === "" || e.some((e) => e === t.type || e.endsWith("/*") && t.type.startsWith(e.slice(0, -1)));
}
function tt(e) {
	let t = e.lastIndexOf(".");
	return t > 0 ? e.slice(0, t) : e;
}
function Q(e) {
	return typeof e == "string" && e.startsWith("image/") && e !== "image/svg+xml";
}
var nt = class {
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
			let t = e.crop ? { crop: e.crop } : {};
			if (e.source) {
				let n = {
					...e.source,
					name: e.name
				};
				return delete n.crop, [{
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
		let r = (e) => new Map(this.entries.flatMap((t) => t[e] ? [[t[e], t]] : [])), i = new Map(this.entries.flatMap((e) => e.source ? [[e.source.uuid, e]] : [])), [a, o] = [r("token"), r("existing")], s = this.entries.filter((e) => !e.source && !e.token && !e.existing), c = t.map((e) => {
			let t = "uuid" in e && e.fileName || e.name, [n, r] = "uuid" in e ? [i.get(e.uuid), { source: e }] : "existing" in e ? [o.get(e.existing), { existing: e.existing }] : [a.get(e.upload), { token: e.upload }];
			return Object.assign(n ?? { label: t }, r, {
				name: e.name,
				crop: e.crop ?? void 0
			});
		});
		for (let e of this.entries) !c.includes(e) && !s.includes(e) && this.#s(e);
		this.entries = [...c, ...s], this.#e.requestUpdate();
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
				name: tt(n.name),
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
		return !this.#e.props?.editable || e.error ? !1 : e.file ? Q(e.file.type) : Q(e.source?.mimeType) && !!e.source?.original;
	}
	preview(e) {
		if (this.#e.props?.image) return e.file ? Q(e.file.type) ? this.original(e) : void 0 : e.source?.url ?? e.option?.image ?? void 0;
	}
	original(e) {
		return e.file ? e.preview ??= URL.createObjectURL(e.file) : e.source?.original ?? void 0;
	}
	#n() {
		this.#e.requestUpdate();
		let t = this.value, n = JSON.stringify(t);
		n !== this.#t && (this.#t = n, this.#e.dispatchEvent(new CustomEvent(e, {
			detail: t,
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
		if (!et(t.acceptedFileTypes ?? [], e)) return n("wrongType");
		if (t.maxSize && e.size > t.maxSize * 1024) return n("tooLarge", { size: Z(t.maxSize * 1024) });
	}
	async #a(e) {
		let r = this.#e, i = new AbortController();
		Object.assign(e, {
			controller: i,
			progress: 0
		});
		try {
			if (!r.upload) throw Error();
			e.token = await r.upload(e.file, {
				signal: i.signal,
				onProgress: (t) => {
					e.progress = t, r.requestUpdate();
				}
			});
		} catch (i) {
			e.error = n(i)?.file ?? t(i) ?? (i instanceof Error && i.message ? i.message : r.t("failed"));
		}
		e.controller = void 0, this.entries.includes(e) && (e.token && r.announce("uploaded", { name: e.name }), this.#n());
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
}, rt = "relative inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-muted! pointer-coarse:after:absolute pointer-coarse:after:-inset-2 focus-visible:outline-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50";
function it({ entry: e, t, preview: n, disabled: r, isMovable: i, isCroppable: a, isFirst: o, isLast: s, ...c }) {
	let l = e.name || e.label, u = e.file?.size ?? e.source?.size, d = (e, t, n, i, a) => M`
        <button
            type="button"
            class=${rt}
            data-action=${e}
            aria-label=${t}
            aria-haspopup=${e === "crop" ? "dialog" : P}
            title=${t}
            ?disabled=${r || i}
            @click=${a}
        >
            ${Y(n)}
        </button>
    `;
	return M`
        ${i && !r ? M`<span
                  class="flex size-7 shrink-0 cursor-grab items-center justify-center rounded-md hover:bg-muted! active:cursor-grabbing!"
                  aria-hidden="true"
                  @pointerdown=${() => c.onGrab(!0)}
                  @pointerup=${() => c.onGrab(!1)}
                  >${Y(ze)}</span
              >` : P}
        ${Ke(n, "size-8")}
        <div class="-ms-1.5 flex min-w-0 grow basis-36 flex-col">
            <input
                type="text"
                autocomplete="off"
                class="h-6 w-full min-w-0 rounded-sm border border-transparent bg-transparent px-1.25 text-sm font-medium text-foreground hover:border-input! focus-visible:border-ring! focus-visible:outline-2 focus-visible:outline-ring/50 disabled:pointer-events-none"
                aria-label=${t("rename", { name: e.label })}
                ?disabled=${r || !!e.error}
                .value=${Pe(e.name)}
                @input=${(e) => c.onRename(e.target.value)}
            />
            <p class="flex flex-wrap items-center gap-x-2 px-1.5 text-xs text-muted-foreground">
                <span>${u === void 0 ? e.option?.description : Z(u)}</span>
                ${e.crop ? M`<span class="inline-flex items-center gap-1">${Y(Le, "size-3")}${t("cropped")}</span>` : P}
            </p>
            ${e.controller ? M`<progress
                      class="mx-1.5 my-1 h-1.5 accent-primary"
                      max="100"
                      .value=${e.progress}
                      aria-label=${t("uploading", { name: l })}
                  ></progress>` : P}
            ${e.error ? M`<p class="px-1.5 text-sm text-destructive" role="alert">${e.error}</p>` : P}
        </div>
        <div class="ms-auto flex shrink-0 items-center gap-2">
            ${i ? [d("up", t("moveUp", { name: l }), Ie, o, () => c.onStep(-1)), d("down", t("moveDown", { name: l }), Fe, s, () => c.onStep(1))] : P}
            ${a ? d("crop", t("crop", { name: l }), Le, !1, c.onCrop) : P}
            ${d("remove", t("remove", { name: l }), He, !1, c.onRemove)}
        </div>
    `;
}
// src/media-upload.js
var at = /* @__PURE__ */ i({ MediaUpload: () => $ }), $ = class extends V {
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
		_isChoosing: { state: !0 },
		_status: { state: !0 }
	};
	#e = new nt(this);
	constructor() {
		super(), this.props = void 0, this.upload = void 0, this.options = void 0, this.controlId = "", this.describedBy = void 0, this.error = void 0, this.disabled = !1, this._isOver = !1, this._grabbed = void 0, this._dragged = void 0, this._target = void 0, this._cropped = void 0, this._isChoosing = !1, this._status = "";
	}
	set value(e) {
		this.#e.value = e;
	}
	get value() {
		return this.#e.value;
	}
	get t() {
		return Qe(this.props?.labels ?? {});
	}
	announce(e, t) {
		this._status = this.t(e, t);
	}
	createRenderRoot() {
		return this;
	}
	willUpdate() {
		(this.disabled || !this.isConnected) && (this._isChoosing = !1), (this.disabled || !this.#e.entries.includes(this._cropped)) && (this._cropped = void 0);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this._isChoosing = !1, this._cropped = void 0;
	}
	render() {
		let { props: e, disabled: t, t: n } = this;
		if (!e) return P;
		let { entries: r } = this.#e, i = this.#t(), a = i && this.controlId ? `${this.controlId}-limits` : void 0, o = [this.describedBy, a].filter(Boolean).join(" ");
		return M`
            <div
                class="flex flex-col gap-2"
                @dragover=${this.#v}
                @dragleave=${this.#y}
                @drop=${this.#b}
            >
                ${r.length > 0 ? M`<ul class="flex flex-col gap-2">
                          ${Ye(r, (e) => e, (e, t) => this.#n(e, t))}
                      </ul>` : P}
                <div
                    class="relative flex flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-input p-6 text-center text-sm/relaxed text-balance text-muted-foreground transition-colors has-focus-visible:border-ring! has-focus-visible:outline-2 has-focus-visible:outline-ring/50 has-disabled:opacity-50 data-dragging:bg-muted data-invalid:border-destructive!"
                    ?data-dragging=${this._isOver}
                    ?data-invalid=${!!this.error}
                >
                    <input
                        type="file"
                        id=${this.controlId || P}
                        class="absolute inset-0 size-full cursor-pointer opacity-0 disabled:cursor-not-allowed"
                        accept=${(e.acceptedFileTypes ?? []).join(",")}
                        aria-describedby=${o || P}
                        aria-invalid=${this.error ? "true" : P}
                        ?multiple=${!this.#e.isSingle}
                        ?disabled=${t}
                        @change=${this.#l}
                    />
                    <span class="mb-2 flex size-8 items-center justify-center rounded-lg bg-muted text-foreground">
                        ${Y(Ve)}
                    </span>
                    <p>
                        ${n("drop")}
                        <span class="font-medium text-primary-text underline underline-offset-4">${n("browse")}</span>
                    </p>
                    ${i ? M`<p id=${a ?? P}>${i}</p>` : P}
                </div>
                ${e.existing && this.options ? M`<button
                          type="button"
                          class="${X} ${We} self-start"
                          aria-haspopup="dialog"
                          ?disabled=${t || !this.#e.isSingle && this.#e.room <= 0}
                          @click=${this.#a}
                      >
                          ${Y(Be)}${n("existing")}
                      </button>` : P}
                ${this._cropped ? this.#r(this._cropped) : P} ${this._isChoosing ? this.#i() : P}
                <p class="sr-only" role="status">${this._status}</p>
            </div>
        `;
	}
	#t() {
		let { props: e, t } = this, n = [e.maxSize && t("maxSize", { size: Z(e.maxSize * 1024) }), e.maxFiles > 1 && t("maxFiles", { count: e.maxFiles })].filter(Boolean).join(" · ");
		return n.charAt(0).toLocaleUpperCase(document.documentElement.lang || void 0) + n.slice(1);
	}
	#n(e, t) {
		let n = this.#e;
		return M`
            <li
                class="flex flex-wrap items-center gap-2.5 rounded-lg border border-border px-3 py-2.5 text-sm text-foreground data-dragging:opacity-50 data-drop:outline-2 data-drop:outline-primary data-failed:border-destructive!"
                draggable=${this._grabbed === e ? "true" : P}
                ?data-dragging=${this._dragged === e}
                ?data-drop=${this._target === e}
                ?data-failed=${!!e.error}
                @dragstart=${(t) => this.#m(e, t)}
                @dragover=${(t) => this.#h(e, t)}
                @dragleave=${(e) => {
			e.currentTarget.contains(e.relatedTarget) || (this._target = void 0);
		}}
                @drop=${(t) => this.#g(e, t)}
                @dragend=${() => {
			this._grabbed = this._dragged = this._target = void 0;
		}}
            >
                ${it({
			entry: e,
			t: this.t,
			preview: n.preview(e),
			disabled: this.disabled,
			isMovable: n.isMovable(e),
			isCroppable: n.isCroppable(e),
			isFirst: t === 0,
			isLast: t === n.entries.length - 1,
			onGrab: (t) => this._grabbed = t ? e : void 0,
			onRename: (t) => n.change(e, { name: t }),
			onStep: (t) => this.#d(e, t),
			onCrop: () => this.#s(e),
			onRemove: () => this.#u(e)
		})}
            </li>
        `;
	}
	#r(e) {
		return M`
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
	#i() {
		let { entries: e, isSingle: t, room: n } = this.#e;
		return M`
            <media-library-files
                .dialogId=${`${this.controlId || "media-library"}-files`}
                .isSingle=${t}
                .room=${n}
                .held=${e.flatMap((e) => e.existing ?? e.source?.uuid ?? [])}
                .search=${this.options?.search}
                .t=${this.t}
                @choose=${(e) => this.#c(e.detail)}
                @close=${this.#o}
            ></media-library-files>
        `;
	}
	async #a() {
		await import("./existing-files.js"), this._isChoosing = !0;
	}
	async #o() {
		this._isChoosing = !1, await this.updateComplete, this.querySelector("button[aria-haspopup=dialog]:not([data-action])")?.disabled && this.#p(this.#e.entries.at(-1), "remove")?.focus();
	}
	async #s(e) {
		await import("./crop-editor.js"), this._cropped = e;
	}
	#c(e) {
		this.#e.copy(e), this._status = e.map(({ label: e }) => this.t("existingAdded", { name: e })).join(" ");
	}
	#l({ target: e }) {
		let t = [...e.files];
		e.value = "", this.#e.add(t);
	}
	async #u(e) {
		let t = this.#e.entries.indexOf(e);
		this.#e.remove(e), this.announce("removed", { name: e.name }), await this.updateComplete;
		let n = this.#e.entries[t] ?? this.#e.entries[t - 1];
		(n ? this.#p(n, "remove") : this.querySelector("input[type=file]"))?.focus();
	}
	async #d(e, t) {
		this.#f(e, this.#e.entries.indexOf(e) + t), await this.updateComplete;
		let [n, r] = t < 0 ? ["up", "down"] : ["down", "up"], i = this.#p(e, n);
		(i?.disabled ? this.#p(e, r) : i)?.focus();
	}
	#f(e, t) {
		this.#e.move(e, t), this.announce("moved", {
			name: e.name,
			position: t + 1,
			count: this.#e.entries.length
		});
	}
	#p(e, t) {
		return this.querySelectorAll("li")[this.#e.entries.indexOf(e)]?.querySelector(`[data-action=${t}]`);
	}
	#m(e, t) {
		this._grabbed === e && t.dataTransfer && (this._dragged = e, t.dataTransfer.effectAllowed = "move", t.dataTransfer.setData("text/plain", e.name));
	}
	#h(e, t) {
		this._dragged && this._dragged !== e && !e.error && (t.preventDefault(), t.dataTransfer && (t.dataTransfer.dropEffect = "move"), this._target = e);
	}
	#g(e, t) {
		let n = this._dragged;
		n && (t.preventDefault(), n !== e && this.#f(n, this.#e.entries.indexOf(e)));
	}
	#_(e) {
		return !this._dragged && [...e.dataTransfer?.types ?? []].includes("Files");
	}
	#v(e) {
		this.#_(e) && (e.preventDefault(), e.dataTransfer.dropEffect = this.disabled ? "none" : "copy", this._isOver = !this.disabled);
	}
	#y(e) {
		e.currentTarget.contains(e.relatedTarget) || (this._isOver = !1);
	}
	#b(e) {
		this.#_(e) && (e.preventDefault(), this._isOver = !1, this.#e.add([...e.dataTransfer.files]));
	}
};
customElements.define("media-library-upload", $);
export { $ as MediaUpload, Ge as a, Pe as c, N as d, M as f, We as i, V as l, Ye as n, qe as o, X as r, Ke as s, at as t, P as u };
