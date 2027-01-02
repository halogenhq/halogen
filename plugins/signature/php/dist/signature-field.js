import { HALOGEN_CHANGE as e, errorMessage as t, fieldErrors as n } from "@halogenhq/core";
import { a as r, c as i, i as a, n as o, o as s, r as c, s as l, t as u } from "./paper.js";
// ../../../node_modules/lit-html/directive.js
var d = {
	ATTRIBUTE: 1,
	CHILD: 2,
	PROPERTY: 3,
	BOOLEAN_ATTRIBUTE: 4,
	EVENT: 5,
	ELEMENT: 6
}, f = class {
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
}, 
// ../../../node_modules/lit-html/directive-helpers.js
{ I: p } = i, m = {}, h = (e, t = m) => e._$AH = t, 
// ../../../node_modules/lit-html/directives/live.js
g = ((e) => (...t) => ({
	_$litDirective$: e,
	values: t
}))(class extends f {
	constructor(e) {
		if (super(e), e.type !== d.PROPERTY && e.type !== d.ATTRIBUTE && e.type !== d.BOOLEAN_ATTRIBUTE) throw Error("The `live` directive is not allowed on child or event bindings");
		if (e.strings !== void 0) throw Error("`live` bindings can only contain a single expression");
	}
	render(e) {
		return e;
	}
	update(e, [t]) {
		if (t === s || t === r) return t;
		let n = e.element, i = e.name;
		if (e.type === d.PROPERTY) {
			if (t === n[i]) return s;
		} else if (e.type === d.BOOLEAN_ATTRIBUTE) {
			if (!!t === n.hasAttribute(i)) return s;
		} else if (e.type === d.ATTRIBUTE && n.getAttribute(i) === t + "") return s;
		return h(e), t;
	}
}), 
// ../../../node_modules/signature_pad/dist/signature_pad.js
_ = class {
	x;
	y;
	pressure;
	time;
	constructor(e, t, n, r) {
		if (isNaN(e) || isNaN(t)) throw Error(`Point is invalid: (${e}, ${t})`);
		this.x = +e, this.y = +t, this.pressure = n || 0, this.time = r || Date.now();
	}
	distanceTo(e) {
		return Math.sqrt((this.x - e.x) ** 2 + (this.y - e.y) ** 2);
	}
	equals(e) {
		return this.x === e.x && this.y === e.y && this.pressure === e.pressure && this.time === e.time;
	}
	velocityFrom(e) {
		return this.time === e.time ? 0 : this.distanceTo(e) / (this.time - e.time);
	}
}, v = class e {
	static fromPoints(t, n) {
		let r = this.calculateControlPoints(t[0], t[1], t[2]).c2, i = this.calculateControlPoints(t[1], t[2], t[3]).c1;
		return new e(t[1], r, i, t[2], n.start, n.end);
	}
	static calculateControlPoints(e, t, n) {
		let r = e.x - t.x, i = e.y - t.y, a = t.x - n.x, o = t.y - n.y, s = {
			x: (e.x + t.x) / 2,
			y: (e.y + t.y) / 2
		}, c = {
			x: (t.x + n.x) / 2,
			y: (t.y + n.y) / 2
		}, l = Math.sqrt(r * r + i * i), u = Math.sqrt(a * a + o * o), d = s.x - c.x, f = s.y - c.y, p = l + u == 0 ? 0 : u / (l + u), m = {
			x: c.x + d * p,
			y: c.y + f * p
		}, h = t.x - m.x, g = t.y - m.y;
		return {
			c1: new _(s.x + h, s.y + g),
			c2: new _(c.x + h, c.y + g)
		};
	}
	startPoint;
	control2;
	control1;
	endPoint;
	startWidth;
	endWidth;
	constructor(e, t, n, r, i, a) {
		this.startPoint = e, this.control2 = t, this.control1 = n, this.endPoint = r, this.startWidth = i, this.endWidth = a;
	}
	length() {
		let e = 0, t, n;
		for (let r = 0; r <= 10; r += 1) {
			let i = r / 10, a = this.point(i, this.startPoint.x, this.control1.x, this.control2.x, this.endPoint.x), o = this.point(i, this.startPoint.y, this.control1.y, this.control2.y, this.endPoint.y);
			if (r > 0) {
				let r = a - t, i = o - n;
				e += Math.sqrt(r * r + i * i);
			}
			t = a, n = o;
		}
		return e;
	}
	point(e, t, n, r, i) {
		return t * (1 - e) * (1 - e) * (1 - e) + 3 * n * (1 - e) * (1 - e) * e + 3 * r * (1 - e) * e * e + i * e * e * e;
	}
}, y = class {
	_et;
	constructor() {
		try {
			let e = typeof window < "u" && window.EventTarget ? window.EventTarget : EventTarget;
			this._et = new e();
		} catch {
			this._et = document;
		}
	}
	addEventListener(e, t, n) {
		this._et.addEventListener(e, t, n);
	}
	dispatchEvent(e) {
		return this._et.dispatchEvent(e);
	}
	removeEventListener(e, t, n) {
		this._et.removeEventListener(e, t, n);
	}
};
function b(e, t = 250) {
	let n = 0, r = null, i, a, o, s = () => {
		n = Date.now(), r = null, i = e.apply(a, o), r || (a = null, o = []);
	};
	return function(...c) {
		let l = Date.now(), u = t - (l - n);
		return a = this, o = c, u <= 0 || u > t ? (r &&= (clearTimeout(r), null), n = l, i = e.apply(a, o), r || (a = null, o = [])) : r ||= window.setTimeout(s, u), i;
	};
}
var x = class e extends y {
	dotSize;
	minWidth;
	maxWidth;
	penColor;
	minDistance;
	velocityFilterWeight;
	compositeOperation;
	backgroundColor;
	throttle;
	canvasContextOptions;
	canvas;
	_ctx;
	_drawingStroke = !1;
	_isEmpty = !0;
	_dataUrl;
	_dataUrlOptions;
	_lastPoints = [];
	_data = [];
	_lastVelocity = 0;
	_lastWidth = 0;
	_strokeMoveUpdate;
	_strokePointerId;
	constructor(t, n = {}) {
		super(), this.canvas = t, this.velocityFilterWeight = n.velocityFilterWeight ?? .7, this.minWidth = n.minWidth || .5, this.maxWidth = n.maxWidth || 2.5, this.throttle = n.throttle ?? 16, this.minDistance = n.minDistance ?? 5, this.dotSize = n.dotSize || 0, this.penColor = n.penColor || "black", this.backgroundColor = n.backgroundColor || "rgba(0,0,0,0)", this.compositeOperation = n.compositeOperation || "source-over", this.canvasContextOptions = n.canvasContextOptions ?? {}, this._strokeMoveUpdate = this.throttle ? b(e.prototype._strokeUpdate, this.throttle) : e.prototype._strokeUpdate, this._handleMouseDown = this._handleMouseDown.bind(this), this._handleMouseMove = this._handleMouseMove.bind(this), this._handleMouseUp = this._handleMouseUp.bind(this), this._handleTouchStart = this._handleTouchStart.bind(this), this._handleTouchMove = this._handleTouchMove.bind(this), this._handleTouchEnd = this._handleTouchEnd.bind(this), this._handlePointerDown = this._handlePointerDown.bind(this), this._handlePointerMove = this._handlePointerMove.bind(this), this._handlePointerUp = this._handlePointerUp.bind(this), this._handlePointerCancel = this._handlePointerCancel.bind(this), this._handleTouchCancel = this._handleTouchCancel.bind(this), this._ctx = t.getContext("2d", this.canvasContextOptions), this.clear(), this.on();
	}
	clear() {
		let { _ctx: e, canvas: t } = this;
		e.fillStyle = this.backgroundColor, e.globalCompositeOperation = "source-over", e.clearRect(0, 0, t.width, t.height), e.fillRect(0, 0, t.width, t.height), this._data = [], this._reset(this._getPointGroupOptions()), this._isEmpty = !0, this._dataUrl = void 0, this._dataUrlOptions = void 0, this._drawingStroke || (this._strokePointerId = void 0);
	}
	redraw() {
		let e = this._data, t = this._dataUrl, n = this._dataUrlOptions;
		if (this.clear(), !t) {
			this.fromData(e, { clear: !1 });
			return;
		}
		let r = this.fromDataURL(t, n), i = this._data = this._data.concat(e), a = () => {
			this._data === i && this._drawPointGroups(e);
		};
		r.then(a, a);
	}
	_drawPointGroups(e) {
		this._fromData(e, this._drawCurve.bind(this), this._drawDot.bind(this), this._drawLine.bind(this));
	}
	fromDataURL(e, t = {}) {
		return new Promise((n, r) => {
			let i = new Image(), a = t.ratio || Math.max(window.devicePixelRatio || 1, 1), o = t.width || this.canvas.width / a, s = t.height || this.canvas.height / a, c = t.xOffset || 0, l = t.yOffset || 0;
			this._reset(this._getPointGroupOptions()), i.onload = () => {
				this._ctx.drawImage(i, c, l, o, s), n();
			}, i.onerror = (e) => {
				r(e);
			}, i.crossOrigin = "anonymous", i.src = e, this._isEmpty = !1, this._dataUrl = e, this._dataUrlOptions = { ...t };
		});
	}
	toDataURL(e = "image/png", t) {
		return e === "image/svg+xml" ? (typeof t != "object" && (t = void 0), `data:image/svg+xml;base64,${btoa(this.toSVG(t))}`) : (typeof t != "number" && (t = void 0), this.canvas.toDataURL(e, t));
	}
	on() {
		this.canvas.style.touchAction = "none", this.canvas.style.msTouchAction = "none", this.canvas.style.userSelect = "none", this.canvas.style.webkitUserSelect = "none";
		let e = /Macintosh/.test(navigator.userAgent) && "ontouchstart" in document;
		window.PointerEvent && !e ? this._handlePointerEvents() : (this._handleMouseEvents(), "ontouchstart" in window && this._handleTouchEvents());
	}
	off() {
		this.canvas.style.touchAction = "auto", this.canvas.style.msTouchAction = "auto", this.canvas.style.userSelect = "auto", this.canvas.style.webkitUserSelect = "auto", this.canvas.removeEventListener("pointerdown", this._handlePointerDown), this.canvas.removeEventListener("mousedown", this._handleMouseDown), this.canvas.removeEventListener("touchstart", this._handleTouchStart), this._removeMoveUpEventListeners();
	}
	_getListenerFunctions() {
		let e = window.document === this.canvas.ownerDocument ? window : this.canvas.ownerDocument.defaultView ?? this.canvas.ownerDocument;
		return {
			addEventListener: e.addEventListener.bind(e),
			removeEventListener: e.removeEventListener.bind(e)
		};
	}
	_removeMoveUpEventListeners() {
		let { removeEventListener: e } = this._getListenerFunctions();
		e("pointermove", this._handlePointerMove), e("pointerup", this._handlePointerUp), e("pointercancel", this._handlePointerCancel), e("mousemove", this._handleMouseMove), e("mouseup", this._handleMouseUp), e("touchmove", this._handleTouchMove), e("touchend", this._handleTouchEnd), e("touchcancel", this._handleTouchCancel);
	}
	isEmpty() {
		return this._isEmpty;
	}
	fromData(e, { clear: t = !0 } = {}) {
		t && this.clear(), this._drawPointGroups(e), this._data = this._data.concat(e);
	}
	toData() {
		return this._data;
	}
	_isLeftButtonPressed(e, t) {
		return t ? e.buttons === 1 : (e.buttons & 1) == 1;
	}
	_pointerEventToSignatureEvent(e) {
		return {
			event: e,
			type: e.type,
			x: e.clientX,
			y: e.clientY,
			pressure: "pressure" in e ? e.pressure : 0
		};
	}
	_touchEventToSignatureEvent(e) {
		let t = e.changedTouches[0];
		return {
			event: e,
			type: e.type,
			x: t.clientX,
			y: t.clientY,
			pressure: t.force
		};
	}
	_handleMouseDown(e) {
		this._isLeftButtonPressed(e, !0) && !this._drawingStroke && this._strokeBegin(this._pointerEventToSignatureEvent(e));
	}
	_handleMouseMove(e) {
		!this._isLeftButtonPressed(e, !0) || !this._drawingStroke ? this._strokeEnd(this._pointerEventToSignatureEvent(e), !1) : this._strokeMoveUpdate(this._pointerEventToSignatureEvent(e));
	}
	_handleMouseUp(e) {
		this._isLeftButtonPressed(e) || this._strokeEnd(this._pointerEventToSignatureEvent(e));
	}
	_handleTouchStart(e) {
		e.targetTouches.length !== 1 || this._drawingStroke || (e.cancelable && e.preventDefault(), this._strokeBegin(this._touchEventToSignatureEvent(e)));
	}
	_handleTouchMove(e) {
		e.targetTouches.length === 1 && (e.cancelable && e.preventDefault(), this._drawingStroke ? this._strokeMoveUpdate(this._touchEventToSignatureEvent(e)) : this._strokeEnd(this._touchEventToSignatureEvent(e), !1));
	}
	_handleTouchEnd(e) {
		e.targetTouches.length === 0 && (e.cancelable && e.preventDefault(), this._strokeEnd(this._touchEventToSignatureEvent(e)));
	}
	_handlePointerCancel(e) {
		this._allowPointerId(e) && (e.preventDefault(), this._strokeEnd(this._pointerEventToSignatureEvent(e), !1));
	}
	_handleTouchCancel(e) {
		e.cancelable && e.preventDefault(), this._strokeEnd(this._touchEventToSignatureEvent(e), !1);
	}
	_getPointerId(e) {
		return e.persistentDeviceId || e.pointerId;
	}
	_allowPointerId(e, t = !1) {
		return this._strokePointerId === void 0 ? t : this._getPointerId(e) === this._strokePointerId;
	}
	_handlePointerDown(e) {
		!this._drawingStroke && this._isLeftButtonPressed(e) && this._allowPointerId(e, !0) && (this._strokePointerId = this._getPointerId(e), e.preventDefault(), this._strokeBegin(this._pointerEventToSignatureEvent(e)), this._drawingStroke || (this._strokePointerId = void 0));
	}
	_handlePointerMove(e) {
		this._allowPointerId(e) && (!this._isLeftButtonPressed(e, !0) || !this._drawingStroke ? this._strokeEnd(this._pointerEventToSignatureEvent(e), !1) : (e.preventDefault(), this._strokeMoveUpdate(this._pointerEventToSignatureEvent(e))));
	}
	_handlePointerUp(e) {
		!this._isLeftButtonPressed(e) && this._allowPointerId(e) && (e.preventDefault(), this._strokeEnd(this._pointerEventToSignatureEvent(e)));
	}
	_getPointGroupOptions(e) {
		return {
			penColor: e && "penColor" in e ? e.penColor : this.penColor,
			dotSize: e && "dotSize" in e ? e.dotSize : this.dotSize,
			minWidth: e && "minWidth" in e ? e.minWidth : this.minWidth,
			maxWidth: e && "maxWidth" in e ? e.maxWidth : this.maxWidth,
			velocityFilterWeight: e && "velocityFilterWeight" in e ? e.velocityFilterWeight : this.velocityFilterWeight,
			compositeOperation: e && "compositeOperation" in e ? e.compositeOperation : this.compositeOperation
		};
	}
	_strokeBegin(e) {
		if (!this.dispatchEvent(new CustomEvent("beginStroke", {
			detail: e,
			cancelable: !0
		}))) return;
		let { addEventListener: t } = this._getListenerFunctions();
		switch (e.event.type) {
			case "mousedown":
				t("mousemove", this._handleMouseMove, { passive: !1 }), t("mouseup", this._handleMouseUp, { passive: !1 });
				break;
			case "touchstart":
				t("touchmove", this._handleTouchMove, { passive: !1 }), t("touchend", this._handleTouchEnd, { passive: !1 }), t("touchcancel", this._handleTouchCancel, { passive: !1 });
				break;
			case "pointerdown": t("pointermove", this._handlePointerMove, { passive: !1 }), t("pointerup", this._handlePointerUp, { passive: !1 }), t("pointercancel", this._handlePointerCancel, { passive: !1 });
		}
		this._drawingStroke = !0;
		let n = this._getPointGroupOptions(), r = {
			...n,
			points: []
		};
		this._data.push(r), this._reset(n), this._strokeUpdate(e);
	}
	_strokeUpdate(e) {
		if (!this._drawingStroke) return;
		if (this._data.length === 0) {
			this._strokeBegin(e);
			return;
		}
		this.dispatchEvent(new CustomEvent("beforeUpdateStroke", { detail: e }));
		let t = this._createPoint(e.x, e.y, e.pressure), n = this._data[this._data.length - 1], r = n.points, i = r.length > 0 && r[r.length - 1], a = i ? t.distanceTo(i) <= this.minDistance : !1, o = this._getPointGroupOptions(n);
		if (!i || !(i && a)) {
			let e = this._addPoint(t, o);
			i ? e && this._drawCurve(e, o) : this._drawDot(t, o), r.push({
				time: t.time,
				x: t.x,
				y: t.y,
				pressure: t.pressure
			});
		}
		this.dispatchEvent(new CustomEvent("afterUpdateStroke", { detail: e }));
	}
	_strokeEnd(e, t = !0) {
		if (this._removeMoveUpEventListeners(), !this._drawingStroke) return;
		t && this._strokeUpdate(e);
		let n = this._data[this._data.length - 1];
		if (n) {
			let e = this._getPointGroupOptions(n), t = this._addLastPoint(e);
			t && this._drawCurve(t, e);
		}
		this._drawingStroke = !1, this._strokePointerId = void 0, this.dispatchEvent(new CustomEvent("endStroke", { detail: e }));
	}
	_handlePointerEvents() {
		this._drawingStroke = !1, this._strokePointerId = void 0, this.canvas.addEventListener("pointerdown", this._handlePointerDown, { passive: !1 });
	}
	_handleMouseEvents() {
		this._drawingStroke = !1, this.canvas.addEventListener("mousedown", this._handleMouseDown, { passive: !1 });
	}
	_handleTouchEvents() {
		this.canvas.addEventListener("touchstart", this._handleTouchStart, { passive: !1 });
	}
	_reset(e) {
		this._lastPoints = [], this._lastVelocity = 0, this._lastWidth = (e.minWidth + e.maxWidth) / 2, this._ctx.fillStyle = e.penColor, this._ctx.globalCompositeOperation = e.compositeOperation;
	}
	_createPoint(e, t, n) {
		let r = this.canvas.getBoundingClientRect();
		return new _(e - r.left, t - r.top, n, (/* @__PURE__ */ new Date()).getTime());
	}
	_addPoint(e, t) {
		let { _lastPoints: n } = this;
		if (n.push(e), n.length > 2) {
			n.length === 3 && n.unshift(n[0]);
			let e = this._calculateCurveWidths(n[1], n[2], t), r = v.fromPoints(n, e);
			return n.shift(), r;
		}
		return null;
	}
	_addLastPoint(e) {
		let { _lastPoints: t } = this;
		return t.length < 3 ? null : this._addPoint(t[t.length - 1], e);
	}
	_calculateCurveWidths(e, t, n) {
		let r = n.velocityFilterWeight * t.velocityFrom(e) + (1 - n.velocityFilterWeight) * this._lastVelocity, i = this._strokeWidth(r, n), a = {
			end: i,
			start: this._lastWidth
		};
		return this._lastVelocity = r, this._lastWidth = i, a;
	}
	_strokeWidth(e, t) {
		return Math.max(t.maxWidth / (e + 1), t.minWidth);
	}
	_drawCurveSegment(e, t, n) {
		let r = this._ctx;
		r.moveTo(e, t), r.arc(e, t, n, 0, 2 * Math.PI, !1), this._isEmpty = !1;
	}
	_drawCurve(e, t) {
		let n = this._ctx, r = e.endWidth - e.startWidth, i = Math.ceil(e.length()) * 2;
		n.beginPath(), n.fillStyle = t.penColor;
		for (let n = 0; n < i; n += 1) {
			let a = n / i, o = a * a, s = o * a, c = 1 - a, l = c * c, u = l * c, d = u * e.startPoint.x;
			d += 3 * l * a * e.control1.x, d += 3 * c * o * e.control2.x, d += s * e.endPoint.x;
			let f = u * e.startPoint.y;
			f += 3 * l * a * e.control1.y, f += 3 * c * o * e.control2.y, f += s * e.endPoint.y;
			let p = Math.min(e.startWidth + s * r, t.maxWidth);
			this._drawCurveSegment(d, f, p);
		}
		n.closePath(), n.fill();
	}
	_getDotSize(e) {
		return e.dotSize > 0 ? e.dotSize : (e.minWidth + e.maxWidth) / 2;
	}
	_drawDot(e, t) {
		let n = this._ctx, r = this._getDotSize(t);
		n.beginPath(), this._drawCurveSegment(e.x, e.y, r), n.closePath(), n.fillStyle = t.penColor, n.fill();
	}
	_drawLine(e, t, n) {
		let r = this._ctx;
		r.save(), r.beginPath(), r.moveTo(e.x, e.y), r.lineTo(t.x, t.y), r.lineWidth = this._getDotSize(n) * 2, r.lineCap = "round", r.strokeStyle = n.penColor, r.stroke(), r.restore(), this._isEmpty = !1;
	}
	_fromData(e, t, n, r) {
		for (let i of e) {
			let { points: e } = i, a = this._getPointGroupOptions(i);
			if (e.length > 2) {
				for (let n = 0; n < e.length; n += 1) {
					let r = e[n], i = new _(r.x, r.y, r.pressure, r.time);
					n === 0 && this._reset(a);
					let o = this._addPoint(i, a);
					o && t(o, a);
				}
				let n = this._addLastPoint(a);
				n && t(n, a);
			} else e.length === 2 ? (this._reset(a), r(e[0], e[1], a)) : (this._reset(a), n(e[0], a));
		}
	}
	toSVG({ includeBackgroundColor: e = !1, includeDataUrl: t = !1 } = {}) {
		let n = this._data, r = Math.max(window.devicePixelRatio || 1, 1), i = this.canvas.width / r, a = this.canvas.height / r, o = document.createElementNS("http://www.w3.org/2000/svg", "svg");
		if (o.setAttribute("xmlns", "http://www.w3.org/2000/svg"), o.setAttribute("xmlns:xlink", "http://www.w3.org/1999/xlink"), o.setAttribute("viewBox", `0 0 ${i} ${a}`), o.setAttribute("width", i.toString()), o.setAttribute("height", a.toString()), e && this.backgroundColor) {
			let e = document.createElement("rect");
			e.setAttribute("width", "100%"), e.setAttribute("height", "100%"), e.setAttribute("fill", this.backgroundColor), o.appendChild(e);
		}
		if (t && this._dataUrl) {
			let e = this._dataUrlOptions?.ratio || Math.max(window.devicePixelRatio || 1, 1), t = this._dataUrlOptions?.width || this.canvas.width / e, n = this._dataUrlOptions?.height || this.canvas.height / e, r = this._dataUrlOptions?.xOffset || 0, i = this._dataUrlOptions?.yOffset || 0, a = document.createElement("image");
			a.setAttribute("x", r.toString()), a.setAttribute("y", i.toString()), a.setAttribute("width", t.toString()), a.setAttribute("height", n.toString()), a.setAttribute("preserveAspectRatio", "none"), a.setAttribute("href", this._dataUrl), o.appendChild(a);
		}
		let { _lastPoints: s, _lastVelocity: c, _lastWidth: l } = this;
		return this._fromData(n, (e, { penColor: t }) => {
			let n = document.createElement("path");
			if (!isNaN(e.control1.x) && !isNaN(e.control1.y) && !isNaN(e.control2.x) && !isNaN(e.control2.y)) {
				let r = `M ${e.startPoint.x.toFixed(3)},${e.startPoint.y.toFixed(3)} C ${e.control1.x.toFixed(3)},${e.control1.y.toFixed(3)} ${e.control2.x.toFixed(3)},${e.control2.y.toFixed(3)} ${e.endPoint.x.toFixed(3)},${e.endPoint.y.toFixed(3)}`;
				n.setAttribute("d", r), n.setAttribute("stroke-width", (e.endWidth * 2.25).toFixed(3)), n.setAttribute("stroke", t), n.setAttribute("fill", "none"), n.setAttribute("stroke-linecap", "round"), o.appendChild(n);
			}
		}, (e, { penColor: t, dotSize: n, minWidth: r, maxWidth: i }) => {
			let a = document.createElement("circle"), s = n > 0 ? n : (r + i) / 2;
			a.setAttribute("r", s.toString()), a.setAttribute("cx", e.x.toString()), a.setAttribute("cy", e.y.toString()), a.setAttribute("fill", t), o.appendChild(a);
		}, (e, t, n) => {
			let r = document.createElement("line");
			r.setAttribute("x1", e.x.toString()), r.setAttribute("y1", e.y.toString()), r.setAttribute("x2", t.x.toString()), r.setAttribute("y2", t.y.toString()), r.setAttribute("stroke", n.penColor), r.setAttribute("stroke-width", (this._getDotSize(n) * 2).toString()), r.setAttribute("stroke-linecap", "round"), o.appendChild(r);
		}), this._lastPoints = s, this._lastVelocity = c, this._lastWidth = l, o.outerHTML;
	}
}, 
// src/drawing.js
S = "rgb(17, 24, 39)", C = "rgb(255, 255, 255)", w = (e) => `italic ${e}px Georgia, 'Times New Roman', serif`, T = class {
	#e;
	#t = new ResizeObserver(() => this.#i());
	#n = 0;
	#r = "";
	constructor(e, t) {
		this.canvas = e, this.#e = new x(e, {
			penColor: S,
			backgroundColor: C
		}), this.#e.addEventListener("beginStroke", () => this.#a()), this.#e.addEventListener("endStroke", t), this.#i(), this.#t.observe(e);
	}
	get isTyped() {
		return this.#r !== "";
	}
	get isEmpty() {
		return !this.isTyped && this.#e.isEmpty();
	}
	undo() {
		this.#e.fromData(this.#e.toData().slice(0, -1));
	}
	clear() {
		this.#r = "", this.#e.clear();
	}
	type(e) {
		this.clear(), this.#r = e.trim(), this.isTyped && this.#o();
	}
	picture() {
		return new Promise((e, t) => {
			this.canvas.toBlob((n) => n ? e(n) : t(/* @__PURE__ */ Error()), "image/png");
		});
	}
	release() {
		this.#t.disconnect(), this.#e.off();
	}
	#i() {
		let { canvas: e } = this, { clientWidth: t, clientHeight: n } = e;
		if (t === 0 || t === this.#n) return;
		let r = function(e, t) {
			return e.map((e) => ({
				...e,
				dotSize: e.dotSize * t,
				minWidth: e.minWidth * t,
				maxWidth: e.maxWidth * t,
				points: e.points.map((e) => ({
					...e,
					x: e.x * t,
					y: e.y * t
				}))
			}));
		}(this.#e.toData(), t / (this.#n || t)), i = Math.min(Math.max(window.devicePixelRatio || 1, 2), 3);
		this.#n = t, e.width = Math.round(t * i), e.height = Math.round(n * i), e.getContext("2d").scale(i, i), this.#e.fromData(r), this.isTyped && this.#o();
	}
	#a() {
		if (!this.isTyped) return;
		this.#r = "";
		let { width: e, height: t } = this.canvas, n = this.canvas.getContext("2d");
		n.fillStyle = C, n.fillRect(0, 0, e, t);
	}
	#o() {
		let { clientWidth: e, clientHeight: t } = this.canvas, n = this.canvas.getContext("2d"), r = t / 3, i = e * .9;
		n.font = w(r);
		let a = n.measureText(this.#r).width;
		a > i && (n.font = w(r * i / a)), n.fillStyle = S, n.textAlign = "center", n.textBaseline = "middle", n.fillText(this.#r, e / 2, t / 2);
	}
}, 
// src/signature-field.js
E = "inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center rounded-lg px-2.5 font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50", D = `${E} text-foreground border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!`, O = `${E} bg-secondary text-secondary-foreground hover:bg-secondary/80!`, k = /* @__PURE__ */ new Map(), A = class extends a {
	static properties = {
		props: { attribute: !1 },
		upload: { attribute: !1 },
		controlId: { attribute: !1 },
		describedBy: { attribute: !1 },
		error: { attribute: !1 },
		disabled: { attribute: !1 },
		_name: { state: !0 },
		_removed: { state: !0 },
		_isUploading: { state: !0 },
		_status: { state: !0 }
	};
	#e = null;
	#t = "null";
	#n;
	#r;
	constructor() {
		super(), this.props = void 0, this.upload = void 0, this.controlId = "", this.describedBy = void 0, this.error = void 0, this.disabled = !1, this._name = "", this._removed = void 0, this._isUploading = !1, this._status = "";
	}
	set value(e) {
		let t = e && !Array.isArray(e) ? e : null, n = JSON.stringify(t);
		n !== this.#t && (this.#t = n, this.#e = t, this.#r?.abort(), this.#n?.clear(), this._name = t && t.id === void 0 ? t.signer : "", this._removed = void 0, this._status = "", this.requestUpdate());
	}
	get value() {
		return this.#e;
	}
	get t() {
		return c(this.props?.labels ?? {});
	}
	createRenderRoot() {
		return this;
	}
	updated() {
		let e = this.querySelector("canvas");
		e !== (this.#n?.canvas ?? null) && (this.#n?.release(), this.#n = e ? new T(e, () => this.#c("")) : void 0);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.#r?.abort();
	}
	render() {
		let { props: e, disabled: t, t: n } = this;
		if (!e) return r;
		let i = this.#e, a = i?.id !== void 0, o = !a && !i?.upload && !t, s = a ? "" : e.statement, c = s && this.controlId ? `${this.controlId}-statement` : void 0, u = [this.describedBy, c].filter(Boolean).join(" ");
		return l`
            <div class="@container flex flex-col items-start gap-3 text-sm">
                <input
                    type="text"
                    id=${this.controlId || r}
                    class="halogen-input max-w-120"
                    autocomplete="off"
                    maxlength="255"
                    placeholder=${n("signer")}
                    aria-describedby=${u || r}
                    aria-invalid=${this.error ? "true" : r}
                    .value=${g(o ? this._name : i?.signer ?? "")}
                    ?readonly=${!o || this._isUploading}
                    ?disabled=${t}
                    @input=${this.#l}
                />
                ${s ? l`<p id=${c ?? r} class="text-foreground">${s}</p>` : r}
                ${a ? this.#i(i) : o ? this.#o() : this.#a(i)}
                <p class="text-muted-foreground empty:sr-only" role="status">${this._status}</p>
            </div>
        `;
	}
	#i(e) {
		let { props: t, t: n } = this;
		return l`
            ${o({
			signature: e,
			props: t,
			t: n
		})}
            ${e.clearable && !this.disabled ? l`<button type="button" class=${D} data-action="remove" @click=${this.#g}>
                          ${n("remove")}
                      </button>` : r}
        `;
	}
	#a(e) {
		let { t } = this;
		if (!e?.upload) return l`<p class="text-muted-foreground">${t("none")}</p>`;
		let n = k.get(e.upload);
		return l`
            ${n ? l`<img
                          class="${u} object-contain"
                          alt=${t("picture", { name: e.signer })}
                          src=${n}
                      />` : r}
            ${this.disabled ? r : l`<button type="button" class=${D} data-action="again" @click=${this.#h}>
                          ${t("signAgain")}
                      </button>`}
        `;
	}
	#o() {
		let { t: e } = this;
		return l`
            <div class="flex w-full flex-col items-start gap-3" ?inert=${this._isUploading}>
                <div
                    class="${u} overflow-hidden data-invalid:border-destructive!"
                    ?data-invalid=${!!this.error}
                >
                    <canvas class="block size-full cursor-crosshair" role="img" aria-label=${e("canvas")}></canvas>
                </div>
                <div class="flex flex-wrap items-center gap-2 @max-md:w-full">
                    <button type="button" class=${D} data-action="undo" @click=${this.#u}>${e("undo")}</button>
                    <button type="button" class=${D} data-action="clear" @click=${this.#d}>
                        ${e("clear")}
                    </button>
                    <button type="button" class=${D} data-action="name" @click=${this.#f}>
                        ${e("useName")}
                    </button>
                    <button
                        type="button"
                        class="${O} @max-md:w-full"
                        data-action="accept"
                        @click=${this.#p}
                    >
                        ${e("accept")}
                    </button>
                    ${this._removed ? l`<button type="button" class=${D} data-action="keep" @click=${this.#_}>
                                  ${e("keep")}
                              </button>` : r}
                </div>
            </div>
        `;
	}
	#s(t) {
		this.#e = t, this.#t = JSON.stringify(t), this.requestUpdate(), this.dispatchEvent(new CustomEvent(e, {
			detail: t,
			bubbles: !0
		}));
	}
	#c(e) {
		this._status = e;
		let t = this._name.trim() === "" && (this.#n?.isEmpty ?? !0) ? null : { signer: this._name };
		JSON.stringify(t) !== this.#t && this.#s(t);
	}
	#l(e) {
		this._name = e.target.value, this.#n?.isTyped && this.#n.type(this._name), this.#c("");
	}
	#u() {
		this.#n && !this.#n.isEmpty && (this.#n.isTyped ? this.#n.clear() : this.#n.undo(), this.#c(this.t(this.#n.isEmpty ? "cleared" : "undone")));
	}
	#d() {
		this.#n?.clear(), this.#c(this.t("cleared"));
	}
	#f() {
		if (this._name.trim() === "") return this.#v("needName");
		this.#n?.type(this._name), this.#c(this.t("nameUsed"));
	}
	async #p() {
		let e = this.#n, t = this._name.trim().normalize("NFC");
		if (t === "") return this.#v("needName");
		if (!e || e.isEmpty) {
			this._status = this.t("needSignature");
			return;
		}
		let n = e.isTyped ? "typed" : "drawn", r = this.#r = new AbortController(), i, a;
		this._isUploading = !0, this._status = this.t("uploading");
		try {
			if (!this.upload) throw Error();
			i = await e.picture(), a = await this.upload(new File([i], "signature.png", { type: "image/png" }), { signal: r.signal });
		} catch (e) {
			this._isUploading = !1, this._status = r.signal.aborted ? "" : this.#m(e), r.signal.aborted || await this.#y("accept");
			return;
		}
		this._isUploading = !1, r.signal.aborted || (k.set(a, URL.createObjectURL(i)), this.#s({
			signer: t,
			method: n,
			upload: a
		}), this._status = this.t("accepted"), await this.#y("again"));
	}
	#m(e) {
		return n(e)?.file ?? t(e) ?? (e instanceof Error && e.message ? e.message : this.t("failed"));
	}
	async #h() {
		let { upload: e, signer: t } = this.#e;
		URL.revokeObjectURL(k.get(e)), k.delete(e), this._name = t, this.#s({ signer: t }), this._status = "", await this.updateComplete, this.querySelector("input")?.focus();
	}
	async #g() {
		this._removed = this.#e, this._name = "", this.#s(null), this._status = this.t("removed"), await this.updateComplete, this.querySelector("input")?.focus();
	}
	async #_() {
		let e = this._removed;
		this._removed = void 0, this._name = "", this.#s(e), this._status = "", await this.#y("remove");
	}
	#v(e) {
		this._status = this.t(e), this.querySelector("input")?.focus();
	}
	async #y(e) {
		await this.updateComplete, this.querySelector(`[data-action=${e}]`)?.focus();
	}
};
customElements.define("signature-field", A);
