// ../../../node_modules/@bwip-js/browser/dist/bwipp.mjs
var Q = null, $ = 0, n = [], r = {}, i = /* @__PURE__ */ new Map(), a = Math.abs, o = Math.ceil, s = Math.floor, c = Math.pow;
function l(e) {
	if (!arguments.length) {
		for (var t = $ - 1; t >= 0 && n[t] !== 1e400; t--);
		if (t < 0) throw Error("array-marker-not-found");
		e = n.splice(t + 1, $ - 1 - t), $ = t;
	} else if (!(e instanceof Array)) {
		var r = arguments[0] | 0;
		if (r >= 1 << 24) throw Error("array-size-limit");
		e = Array(r);
		for (var t = 0; t < r; t++) e[t] = null;
	}
	return e.b = e, e.o = 0, e;
}
function u() {
	for (var e = $ - 1; e >= 0 && n[e] !== 1e400; e -= 2) if (n[e - 1] === 1e400) throw Error("dict-malformed-stack");
	if (e < 0) throw Error("dict-marker-not-found");
	for (var t = /* @__PURE__ */ new Map(), r = e + 1; r < $; r += 2) {
		var i = n[r], a = typeof i;
		if (a == "number" || a == "string") t.set(i, n[r + 1]);
		else if (i instanceof Uint8Array) t.set(p(i), n[r + 1]);
		else throw Error("dict-not-a-valid-key(" + i + ")");
	}
	return $ = e, t;
}
function d(e) {
	var t = typeof e;
	if (t === "number") return new Uint8Array(e);
	t !== "string" && (e = "" + e);
	for (var n = new Uint8Array(e.length), r = 0, i = e.length; r < i; r++) n[r] = e.charCodeAt(r);
	return n;
}
function f(e, t) {
	if ($ < e) throw Error("roll: --stack-underflow--");
	if (t) {
		if (t < 0) var r = n.splice($ - e, -t);
		else var r = n.splice($ - e, e - t);
		n.splice.apply(n, [$ - r.length, 0].concat(r));
	}
}
function p(e) {
	return e instanceof Uint8Array ? String.fromCharCode.apply(null, e) : "" + e;
}
function m(e, t) {
	if (typeof e == "string" && (e = d(e)), t instanceof Uint8Array) for (var n = 0, r = t.length; n < r; n++) e[n] = t[n];
	else for (var n = 0, r = t.length; n < r; n++) e[n] = t.charCodeAt(n);
	return t.length < e.length ? e.subarray(0, t.length) : e;
}
function h(e, t) {
	var n = typeof t;
	n == "number" || n == "boolean" || t === null ? t = "" + t : n !== "string" && (t = "--nostringval--");
	for (var r = 0, i = t.length; r < i; r++) e[r] = t.charCodeAt(r);
	return r < e.length ? e.subarray(0, r) : e;
}
function g(e) {
	return e instanceof Uint8Array ? s(String.fromCharCode.apply(null, e).replace(/\0+$/, "")) : s("" + e);
}
function _(e, t, n) {
	return m(e, (~~t).toString(n).toUpperCase());
}
function v(e, t) {
	return e instanceof Uint8Array ? e[t] : typeof e == "string" ? e.charCodeAt(t) : e instanceof Array ? e.b[e.o + t] : (t instanceof Uint8Array && (t = p(t)), e instanceof Map ? e.get(t) : e[t]);
}
function y(e, t) {
	return e instanceof Uint8Array || typeof e == "string" || e instanceof Array ? t < e.length : (t instanceof Uint8Array && (t = p(t)), e instanceof Map ? e.has(t) : t in e);
}
function b(e, t) {
	if (e instanceof Map) t instanceof Uint8Array ? e.delete(p(t)) : e.delete(t);
	else if (typeof e == "object") t instanceof Uint8Array ? delete e[p(t)] : delete e[t];
	else throw Error("undef-not-a-dict-" + typeof e);
}
function x(e, t, n) {
	if (e instanceof Uint8Array) e[t] = n;
	else if (e instanceof Array) e.b[e.o + t] = n;
	else if (e instanceof Map) t instanceof Uint8Array ? e.set(p(t), n) : e.set(t, n);
	else if (typeof e == "object") t instanceof Uint8Array ? e[p(t)] = n : e[t] = n;
	else throw Error("put-not-writable-" + typeof e);
}
function S(e, t, n) {
	if (e instanceof Uint8Array) return e.subarray(t, t + n);
	if (e instanceof Array) {
		var r = Array(n);
		return r.b = e.b, r.o = e.o + t, r;
	}
	return e.substr(t, n);
}
function C(e, t, n) {
	if (e instanceof Uint8Array) {
		if (typeof n == "string") for (var r = 0, i = n.length; r < i; r++) e[t + r] = n.charCodeAt(r);
		else for (var r = n.length - 1; r >= 0; r--) e[t + r] = n[r];
	} else if (e instanceof Array) for (var a = e.b, o = t + e.o, s = n.b, c = n.o, r = 0, i = n.length; r < i; r++) a[o + r] = s[c + r];
	else throw Error("putinterval-not-writable-" + typeof e);
}
function w(e) {
	if (e == null) return "nulltype";
	var t = typeof e;
	return t == "number" ? isFinite(e) ? e % 1 ? "realtype" : "integertype" : "marktype" : t == "boolean" ? "booleantype" : t == "string" || e instanceof Uint8Array ? "stringtype" : t == "function" ? "operatortype" : e instanceof Array ? "arraytype" : "dicttype";
}
function T(e, t) {
	e instanceof Uint8Array || (e = d(e));
	var r = e.length;
	if (t.length == 1) for (var i = 1, a = t instanceof Uint8Array ? t[0] : t.charCodeAt(0), o = 0; o < r && e[o] != a; o++);
	else {
		t instanceof Uint8Array || (t = d(t));
		for (var i = t.length, a = t[0], o = 0; o < r && e[o] != a; o++);
		for (; o < r;) {
			for (var s = 1; s < i && e[o + s] === t[s]; s++);
			if (s === i) break;
			for (o++; o < r && e[o] != a; o++);
		}
	}
	o < r ? (n[$++] = e.subarray(o + i), n[$++] = e.subarray(o, o + i), n[$++] = e.subarray(0, o), n[$++] = !0) : (n[$++] = e, n[$++] = !1);
}
function E(e, t) {
	if (e instanceof Uint8Array) for (var r = 0, i = e.length; r < i && (n[$++] = e[r], !(t && t())); r++);
	else if (e instanceof Array) for (var a = e.b, r = e.o, i = e.o + e.length; r < i && (n[$++] = a[r], !(t && t())); r++);
	else if (typeof e == "string") for (var r = 0, i = e.length; r < i && (n[$++] = e.charCodeAt(r), !(t && t())); r++);
	else if (e instanceof Map) for (var o = e.keys(), r = 0, i = e.size; r < i; r++) {
		var s = o.next().value;
		if (n[$++] = s, n[$++] = e.get(s), t && t()) break;
	}
	else for (var s in e) if (n[$++] = s, n[$++] = e[s], t && t()) break;
}
function D() {
	for (; $ > 0 && n[--$] !== 1e400;);
}
function O() {
	for (var e = $ - 1; e >= 0 && n[e] !== 1e400; e--);
	return $ - e - 1;
}
function k(e) {
	for (var t = 0, r = e.length, i = e.b, a = e.o; t < r; t++) n[$++] = i[a + t];
}
function A(e) {
	for (var t = 0, r = e.length, i = e.b, a = e.o + r - 1; t < r; t++) i[a - t] = n[--$];
	n[$++] = e;
}
function j(e, t) {
	if (typeof e == "string" && typeof t == "string") return e == t;
	if (e instanceof Uint8Array && t instanceof Uint8Array) {
		if (e.length != t.length) return !1;
		for (var n = 0, r = e.length; n < r; n++) if (e[n] != t[n]) return !1;
		return !0;
	}
	return (e instanceof Uint8Array && typeof t == "string" || t instanceof Uint8Array && typeof e == "string") && (e instanceof Uint8Array ? e = p(e) : t = p(t)), e == t;
}
function M(e, t) {
	return !j(e, t);
}
function N(e, t) {
	return e instanceof Uint8Array && (e = p(e)), t instanceof Uint8Array && (t = p(t)), e < t;
}
function P(e, t) {
	return e instanceof Uint8Array && (e = p(e)), t instanceof Uint8Array && (t = p(t)), e <= t;
}
function F(e, t) {
	return e instanceof Uint8Array && (e = p(e)), t instanceof Uint8Array && (t = p(t)), e >= t;
}
function I(e, t) {
	return typeof e == "boolean" ? e && t : e & t;
}
function L(e, t) {
	return typeof e == "boolean" ? e || t : e | t;
}
function R(e, t) {
	return typeof e == "boolean" ? e != t : e ^ t;
}
function z(e, t) {
	return t < 0 ? s(e / c(2, -t)) : e * c(2, t);
}
var B = (function(e) {
	return (t) => (t | 0) == t ? t : (e[0] = t, e[0]);
})(/* @__PURE__ */ new Float32Array(1));
function V() {
	var e = n[--$], t = n[--$];
	throw i.set("errorname", t), i.set("errorinfo", e), typeof e == "string" || e instanceof Uint8Array ? Error(p(t) + ": " + p(e)) : p(t);
}
var H = /* @__PURE__ */ new Map([
	["", ""],
	["subspace", ""],
	["split", ""],
	["linegaps", 1.2],
	["color", "unset"],
	["xalign", "left"],
	["yalign", "above"],
	["direction", "forward"],
	["font", "OCR-B"],
	["size", 10],
	["xoffset", 0],
	["yoffset", 0],
	["gaps", 0]
]);
function U() {
	for (var e = 1; e <= 9; e++) for (var t = H, n = t.keys(), i = 0, a = t.size; i < a; i++) {
		var o = n.next().value;
		r["text" + e + o] = t.get(o);
	}
}
function W() {
	for (var e = l(9), t = H, i = 1; i <= 9; i++) {
		for (var a = /* @__PURE__ */ new Map(), o = "text" + i, s = t.keys(), c = 0, u = t.size; c < u; c++) {
			var d = s.next().value;
			a.set(d, r[o + d]);
		}
		x(e, i - 1, a);
	}
	n[$++] = e;
}
var G = {
	alttext: "text1",
	alttextsubspace: "text1subspace",
	alttextsplit: "text1split",
	textsubspace: "text1subspace",
	textsplit: "text1split",
	textlinegaps: "text1linegaps",
	textcolor: "text1color",
	textxalign: "text1xalign",
	textyalign: "text1yalign",
	textdirection: "text1direction",
	textfont: "text1font",
	textsize: "text1size",
	textxoffset: "text1xoffset",
	textyoffset: "text1yoffset",
	textgaps: "text1gaps",
	extratext: "text2",
	extratextsubspace: "text2subspace",
	extratextsplit: "text2split",
	extratextlinegaps: "text2linegaps",
	extratextcolor: "text2color",
	extratextxalign: "text2xalign",
	extratextyalign: "text2yalign",
	extratextdirection: "text2direction",
	extratextfont: "text2font",
	extratextsize: "text2size",
	extratextxoffset: "text2xoffset",
	extratextyoffset: "text2yoffset",
	extratextgaps: "text2gaps"
};
function K() {
	var e = n[--$], t = n[$ - 1];
	if (t instanceof Uint8Array && (t = p(t)), typeof t == "string") {
		let e = t.trim().split(/ +/g);
		n[$ - 1] = t = /* @__PURE__ */ new Map();
		for (let n = 0; n < e.length; n++) {
			let r = e[n].split("=");
			r.length === 1 ? t.set(r[0], !0) : t.set(r[0], r[1]);
		}
	}
	if (t.has("alttext") && t.has("text1")) throw Error("bwipp.invalidTextOptions: alttext and text1 are mutually exclusive");
	if (t.has("extratext") && t.has("text2")) throw Error("bwipp.invalidTextOptions: extratext and text2 are mutually exclusive");
	for (var i = t.keys(), a = 0, o = t.size; a < o; a++) {
		var s = i.next().value;
		e && e[s] ? t.set(e[s], t.get(s)) : G[s] && (t.set(G[s], t.get(s)), /^(?:alt|extra)text/.test(s) && t.delete(s));
	}
	for (var s in r) if (t.has(s)) {
		var c = t.get(s), l = r[s], u = typeof l;
		if (l === null || u == "number") {
			if (!isFinite(+c)) throw Error("bwipp.invalidOptionType: " + s + ": not a realtype: " + c);
			typeof c == "string" && (c = +c, t.set(s, c));
		} else if (u == "boolean") {
			if (c !== !0 && c !== !1) {
				if (c == null || (c | 0) === c) c = !!c;
				else if (c === "true") c = !0;
				else if (c === "false") c = !1;
				else throw Error("bwipp.invalidOptionType: " + s + ": not a booleantype: " + c);
				t.set(s, c);
			}
		} else if (u == "string" || l instanceof Uint8Array) {
			if (typeof c == "number") c = "" + c, t.set(s, c);
			else if (/^text\d$/.test(s) && typeof c == "string") c = d(c), t.set(s, c);
			else if (typeof c != "string" && !(c instanceof Uint8Array)) throw Error("bwipp.invalidOptionType: " + s + ": not a stringtype: " + c);
		} else if (Object.prototype.toString.call(c) !== Object.prototype.toString.call(l)) {
			var f = /\[object (\w+)\]/.exec(Object.prototype.toString.call(l)) || [, "unknown"];
			throw Error("bwipp.invalidOptionType: " + s + ": expected " + f[1].toLowerCase() + "type");
		}
		r[s] = c;
	}
}
function q() {
	var e = {
		limit: n[--$],
		max: n[--$],
		cache: /* @__PURE__ */ new Map(),
		fifo: [],
		state: {
			head: 0,
			cnt: 0,
			total: 0
		},
		fetch() {
			n[$++] = e, function() {
				var e = n[--$], t = n[--$], r = n[--$], i = n[--$];
				i instanceof Uint8Array && (i = String.fromCharCode.apply(null, i));
				var a = e.cache;
				if (a.has(i)) n[$++] = a.get(i);
				else {
					var o = e.fifo, s = e.max, c = e.limit;
					r();
					var l = n[$ - 1];
					t();
					var u = n[--$], d = e.state;
					if (u < c) {
						for (; !(d.total + u <= c && d.cnt < s);) {
							var f = o[d.head];
							n[$++] = a.get(f), t(), d.total -= n[--$], a.delete(f), d.head = (d.head + 1) % s, d.cnt--;
						}
						a.set(i, l), o[(d.head + d.cnt) % s] = i, d.cnt++, d.total += u;
					}
					n[$++] = l;
				}
			}();
		}
	};
	n[$++] = e;
}
function J() {
	if (!J.globals) {
		var e = r;
		r = J.globals = {}, n[$++] = 1e400;
		var t = l(/* @__PURE__ */ "NUL.SOH.STX.ETX.EOT.ENQ.ACK.BEL.BS.TAB.LF.VT.FF.CR...DLE.DC1.DC2.DC3.DC4.NAK.SYN.ETB.CAN.EM.SUB.ESC.FS.GS.RS.US".split("."));
		n[$++] = 0;
		for (var i = 0, a = t.length; i < a; i++) {
			var o = v(t, i), s = n[--$];
			n[$++] = o, n[$++] = s, n[$++] = s + 1;
		}
		$--, r.ctrl = u(), r = e;
	}
	var e = r;
	r = Object.assign({}, r, J.globals);
	var c = n[--$];
	r.fncvals = c;
	var f = n[--$];
	for (r.barcode = f, r.parse = v(r.fncvals, "parse"), b(r.fncvals, "parse"), r.parsefnc = v(r.fncvals, "parsefnc"), b(r.fncvals, "parsefnc"), r.parseonly = y(r.fncvals, "parseonly"), b(r.fncvals, "parseonly"), r.eci = y(r.fncvals, "eci"), b(r.fncvals, "eci"), r.msg = l(r.barcode.length), r.j = 0, n[$++] = r.barcode;;) {
		T(n[--$], "^");
		var p = n[--$], m = n[--$], h = m.length, _ = r.msg, w = r.j;
		if (n[$++] = 1e400, E(m), C(_, w, l()), r.j = B(h + r.j), p) {
			$--;
			for (var D = 0; D < 1; D++) {
				if (!r.parse && !r.parsefnc) {
					x(r.msg, r.j, 94), r.j += 1;
					break;
				}
				if (x(r.msg, r.j, 94), r.j += 1, r.parse) {
					if (n[$ - 1].length >= 3) {
						var O = S(n[$ - 1], 0, 3), k = r.ctrl, A = y(k, O);
						if (n[$++] = k, n[$++] = O, A) {
							--r.j;
							var M = n[--$], N = n[--$];
							x(r.msg, r.j, v(N, M)), r.j += 1;
							var P = n[--$];
							n[$++] = S(P, 3, P.length - 3);
							break;
						}
						$ -= 2;
					}
					if (n[$ - 1].length >= 2) {
						var F = S(n[$ - 1], 0, 2), I = r.ctrl, L = y(I, F);
						if (n[$++] = I, n[$++] = F, L) {
							--r.j;
							var R = n[--$], z = n[--$];
							x(r.msg, r.j, v(z, R)), r.j += 1;
							var H = n[--$];
							n[$++] = S(H, 2, H.length - 2);
							break;
						}
						$ -= 2;
					}
					if (n[$ - 1].length >= 3) {
						var U = S(n[$ - 1], 0, 3);
						n[$++] = !0;
						for (var W = 0, G = U.length; W < G; W++) {
							var K = v(U, W);
							(K < 48 || K > 57) && (n[$ - 1] = !1);
						}
						if (n[--$]) {
							var q = g(S(n[$ - 1], 0, 3));
							n[$++] = q, q > 255 && ($ -= 2, n[$++] = "bwipp.invalidOrdinal#521", n[$++] = "Ordinal must be 000 to 255", V()), --r.j;
							var ee = n[--$];
							x(r.msg, r.j, ee), r.j += 1;
							var Y = n[--$];
							n[$++] = S(Y, 3, Y.length - 3);
						}
					}
				}
				if (r.parseonly || !r.parsefnc || v(r.msg, r.j - 1) != 94) break;
				if (--r.j, n[$ - 1].length < 1 && (n[$ - 1] = "bwipp.truncatedCaret#540", n[$++] = "Caret character truncated", V()), v(n[$ - 1], 0) == 94) {
					x(r.msg, r.j, 94), r.j += 1;
					var X = n[--$];
					n[$++] = S(X, 1, X.length - 1);
					break;
				}
				if (n[$ - 1].length < 3 && (n[$ - 1] = "bwipp.truncatedFNC#550", n[$++] = "Function character truncated", V()), j(S(n[$ - 1], 0, 3), "ECI") && r.eci) {
					n[$ - 1].length < 9 && (n[$ - 1] = "bwipp.truncatedECI#555", n[$++] = "ECI truncated", V());
					var te = S(n[$ - 1], 3, 6);
					n[$++] = te;
					for (var ne = 0, re = te.length; ne < re; ne++) {
						var ie = v(te, ne);
						(ie < 48 || ie > 57) && ($ -= 2, n[$++] = "bwipp.invalidECI#561", n[$++] = "ECI must be 000000 to 999999", V());
					}
					var ae = n[--$], oe = 0;
					E(ae, function() {
						var e = n[--$];
						oe = B(oe - (e - 48)) * 10;
					}), x(r.msg, r.j, ~~(oe / 10) - 1e6), r.j += 1;
					var se = n[--$];
					n[$++] = S(se, 9, se.length - 9);
					break;
				}
				n[$ - 1].length < 4 && (n[$ - 1] = "bwipp.truncatedFNC#572", n[$++] = "Function character truncated", V());
				var ce = S(n[$ - 1], 0, 4), le = y(r.fncvals, ce);
				if (n[$++] = ce, !le) {
					var ue = n[--$], de = d(ue.length + 28);
					C(de, 28, ue), C(de, 0, "Unknown function character: "), n[$ - 1] = "bwipp.unknownFNC#578", n[$++] = de, V();
				}
				var fe = n[--$];
				x(r.msg, r.j, v(r.fncvals, fe)), r.j += 1;
				var pe = n[--$];
				n[$++] = S(pe, 4, pe.length - 4);
				break;
			}
		} else break;
	}
	if (!r.parseonly) n[$++] = S(r.msg, 0, r.j);
	else {
		n[$++] = d(r.j);
		for (var Z = 0, me = r.j - 1; Z <= me; Z += 1) x(n[$ - 1], Z, v(r.msg, Z));
	}
	r = e;
}
function ee() {
	if (!ee.globals) {
		var e = r;
		r = ee.globals = {}, r = e;
	}
	var e = r;
	r = Object.assign({}, r, ee.globals);
	var t = n[--$];
	r.rsprod = t;
	var i = n[--$];
	r.lfsr = i;
	var a = n[--$];
	r.nc = a;
	var o = n[--$];
	r.coeffs = o;
	var s = n[--$];
	r.nd = s;
	var c = n[--$];
	r.getdata = c;
	for (var l = 0, u = r.nc - 1; l <= u; l += 1) x(r.lfsr, l, 0);
	for (var d = 0, f = r.nd - 1; d <= f && (n[$++] = d, r.getdata() !== !0); d += 1) {
		var p = v(r.lfsr, 0), m = n[--$];
		n[$++] = R(m, p);
		for (var h = 0, g = r.nc - 2; h <= g; h += 1) {
			var _ = r.lfsr, y = v(_, h + 1), b = v(r.coeffs, B(r.nc - h) - 1), S = n[$ - 1];
			if (n[$++] = _, n[$++] = h, n[$++] = y, n[$++] = b, n[$++] = S, r.rsprod() === !0) break;
			var C = n[--$], w = n[--$], T = n[--$];
			x(n[--$], T, R(w, C));
		}
		var E = v(r.coeffs, 0), D = n[$ - 1];
		if (n[$++] = r.lfsr, n[$++] = r.nc - 1, n[$++] = E, n[$++] = D, r.rsprod() === !0) break;
		var O = n[--$], k = n[--$];
		x(n[--$], k, O), $--;
	}
	r = e;
}
function Y() {
	if (!Y.globals) {
		var e = r;
		r = Y.globals = {}, r.ean5_encs = l([
			"3211",
			"2221",
			"2122",
			"1411",
			"1132",
			"1231",
			"1114",
			"1312",
			"1213",
			"3112",
			"112",
			"11"
		]), r.ean5_barchars = "0123456789", r.ean5_mirrormaps = l([
			"11000",
			"10100",
			"10010",
			"10001",
			"01100",
			"00110",
			"00011",
			"01010",
			"01001",
			"00101"
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, Y.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 12, r.text1xoffset = 3.25, r.text1yoffset = null, r.height = -1, r.addondescent = 5, r.width = 0, r.modunit = 1, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), r.barcode.length != 5 && (n[$++] = "bwipp.ean5badLength#6511", n[$++] = "EAN-5 add-on must be 5 digits", V()), E(r.barcode, function() {
		var e = n[--$];
		(e < 48 || e > 57) && (n[$++] = "bwipp.ean5badCharacter#6515", n[$++] = "EAN-5 add-on must contain only digits", V());
	}), r.height == -1 && (r.height = .7), r.descent = r.addondescent * r.modunit / 72, r.text1yoffset ?? (r.text1yoffset = B(r.height * 72 + 4.75)), r.checksum = 0;
	for (var a = 0; a <= 4; a += 1) r.i = a, r.barchar = v(r.barcode, r.i) - 48, r.i % 2 == 0 ? r.checksum = B(r.barchar * 3 + r.checksum) : r.checksum = B(r.barchar * 9 + r.checksum);
	r.checksum %= 10, r.mirrormap = v(r.ean5_mirrormaps, r.checksum), r.sbs = d(31), r.txt = l(5);
	for (var o = 0; o <= 4; o += 1) {
		r.i = o, r.i == 0 ? C(r.sbs, 0, v(r.ean5_encs, 10)) : C(r.sbs, (r.i - 1) * 6 + 7, v(r.ean5_encs, 11)), T(r.ean5_barchars, S(r.barcode, r.i, 1)), $--;
		var s = n[--$];
		if (r.indx = s.length, $ -= 2, r.enc = v(r.ean5_encs, r.indx), v(r.mirrormap, r.i) == 49) {
			r.enclen = r.enc.length, r.revenc = d(r.enclen);
			for (var c = 0, f = r.enclen - 1; c <= f; c += 1) r.j = c, r.char = v(r.enc, r.j), x(r.revenc, r.enclen - r.j - 1, r.char);
			r.enc = r.revenc;
		}
		C(r.sbs, r.i * 6 + 3, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B((r.i - 1) * 9 + 10 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	n[$++] = 1e400;
	for (var p = [], m = r.sbs, h = 0, g = m.length; h < g; h++) p[h] = v(m, h) - 48;
	p = l(p);
	for (var _ = [], y = 0; y < 16; y++) _[y] = B(r.height + r.descent);
	_ = l(_);
	for (var b = [], w = 0; w < 16; w++) b[w] = -r.descent;
	b = l(b), n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = p, n[$++] = "bhs", n[$++] = _, n[$++] = "bbs", n[$++] = b, r.includetext && (n[$++] = "txt", n[$++] = r.txt), n[$++] = "opt", n[$++] = r.options, n[$++] = "guardrightpos", n[$++] = 5, n[$++] = "guardrightypos", n[$++] = r.text1yoffset, n[$++] = "borderleft", n[$++] = 12, n[$++] = "borderright", n[$++] = 5, n[$++] = "bordertop", n[$++] = 10;
	var D = u();
	n[$++] = D, r._render && Z(), r = e;
}
function X() {
	if (!X.globals) {
		var e = r;
		r = X.globals = {}, r.ean2_encs = l([
			"3211",
			"2221",
			"2122",
			"1411",
			"1132",
			"1231",
			"1114",
			"1312",
			"1213",
			"3112",
			"112",
			"11"
		]), r.ean2_barchars = "0123456789", r.ean2_mirrormaps = l([
			"00",
			"01",
			"10",
			"11"
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, X.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 12, r.text1xoffset = 3.25, r.text1yoffset = null, r.height = -1, r.addondescent = 5, r.width = 0, r.modunit = 1, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), r.barcode.length != 2 && (n[$++] = "bwipp.ean2badLength#6689", n[$++] = "EAN-2 add-on must be 2 digits", V()), E(r.barcode, function() {
		var e = n[--$];
		(e < 48 || e > 57) && (n[$++] = "bwipp.ean2badCharacter#6693", n[$++] = "EAN-2 add-on must contain only digits", V());
	}), r.height == -1 && (r.height = .7), r.descent = r.addondescent * r.modunit / 72, r.text1yoffset ?? (r.text1yoffset = B(r.height * 72 + 4.75)), r.mirrormap = v(r.ean2_mirrormaps, g(S(r.barcode, 0, 2)) % 4), r.sbs = d(13), r.txt = l(2);
	for (var a = 0; a <= 1; a += 1) {
		r.i = a, r.i == 0 ? C(r.sbs, 0, v(r.ean2_encs, 10)) : C(r.sbs, (r.i - 1) * 6 + 7, v(r.ean2_encs, 11)), T(r.ean2_barchars, S(r.barcode, r.i, 1)), $--;
		var o = n[--$];
		if (r.indx = o.length, $ -= 2, r.enc = v(r.ean2_encs, r.indx), v(r.mirrormap, r.i) == 49) {
			r.enclen = r.enc.length, r.revenc = d(r.enclen);
			for (var s = 0, c = r.enclen - 1; s <= c; s += 1) r.j = s, r.char = v(r.enc, r.j), x(r.revenc, r.enclen - r.j - 1, r.char);
			r.enc = r.revenc;
		}
		C(r.sbs, r.i * 6 + 3, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B((r.i - 1) * 9 + 10 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	n[$++] = 1e400;
	for (var f = [], p = r.sbs, m = 0, h = p.length; m < h; m++) f[m] = v(p, m) - 48;
	f = l(f);
	for (var _ = [], y = 0; y < 12; y++) _[y] = B(r.height + r.descent);
	_ = l(_);
	for (var b = [], w = 0; w < 12; w++) b[w] = -r.descent;
	b = l(b), n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = f, n[$++] = "bhs", n[$++] = _, n[$++] = "bbs", n[$++] = b, r.includetext && (n[$++] = "txt", n[$++] = r.txt), n[$++] = "opt", n[$++] = r.options, n[$++] = "guardrightpos", n[$++] = 5, n[$++] = "guardrightypos", n[$++] = r.text1yoffset, n[$++] = "borderleft", n[$++] = 12, n[$++] = "borderright", n[$++] = 5, n[$++] = "bordertop", n[$++] = 10;
	var D = u();
	n[$++] = D, r._render && Z(), r = e;
}
function te() {
	if (!te.globals) {
		var e = r;
		r = te.globals = {}, r.ean13_encs = l([
			"3211",
			"2221",
			"2122",
			"1411",
			"1132",
			"1231",
			"1114",
			"1312",
			"1213",
			"3112",
			"111",
			"11111",
			"111"
		]), r.ean13_barchars = "0123456789", r.ean13_mirrormaps = l([
			"000000",
			"001011",
			"001101",
			"001110",
			"010011",
			"011001",
			"011100",
			"010101",
			"010110",
			"011010"
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, te.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 12, r.text1xoffset = -7.75, r.text1yoffset = -5.25, r.height = -1, r.guarddescent = 5, r.addondescent = null, r.width = 0, r.addongap = 12, r.addontextfont = "unset", r.addontextsize = null, r.addontextxoffset = null, r.addontextyoffset = null, r.modunit = 1, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	if (r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), T(r.barcode, " "), n[--$]) {
		var a = n[--$];
		r.barcode = a, $--;
		var o = n[--$];
		r.addon = o;
	} else $--, r.addon = "";
	r.barcode.length != 12 && r.barcode.length != 13 && (n[$++] = "bwipp.ean13badLength#6878", n[$++] = "EAN-13 must be 12 or 13 digits", V()), E(r.barcode, function() {
		var e = n[--$];
		(e < 48 || e > 57) && (n[$++] = "bwipp.ean13badCharacter#6882", n[$++] = "EAN-13 must contain only digits", V());
	}), r.addon.length != 0 && r.addon.length != 2 && r.addon.length != 5 && (n[$++] = "bwipp.ean13badAddOnLength#6886", n[$++] = "Add-on for EAN-13 must be 2 or 5 digits", V()), r.descent = r.guarddescent * r.modunit / 72, r.addondescent ?? (r.addondescent = r.guarddescent), r.pad = d(13), r.checksum = 0;
	for (var s = 0; s <= 11; s += 1) r.i = s, r.barchar = v(r.barcode, r.i) - 48, r.i % 2 == 0 ? r.checksum = B(r.barchar + r.checksum) : r.checksum = B(r.barchar * 3 + r.checksum);
	r.checksum = (10 - r.checksum % 10) % 10, r.barcode.length == 13 && v(r.barcode, 12) != r.checksum + 48 && (n[$++] = "bwipp.ean13badCheckDigit#6915", n[$++] = "Incorrect EAN-13 check digit provided", V()), C(r.pad, 0, r.barcode), x(r.pad, 12, r.checksum + 48), r.barcode = r.pad, r.sbs = d(59), r.txt = l(13), C(r.sbs, 0, v(r.ean13_encs, 10)), r.mirrormap = v(r.ean13_mirrormaps, v(r.barcode, 0) - 48), x(r.txt, 0, l([
		S(r.barcode, 0, 1),
		r.text1xoffset,
		r.text1yoffset,
		r.text1font,
		r.text1size
	]));
	for (var c = 1; c <= 6; c += 1) {
		r.i = c, T(r.ean13_barchars, S(r.barcode, r.i, 1)), $--;
		var f = n[--$];
		if (r.indx = f.length, $ -= 2, r.enc = v(r.ean13_encs, r.indx), v(r.mirrormap, r.i - 1) == 49) {
			r.enclen = r.enc.length, r.revenc = d(r.enclen);
			for (var p = 0, m = r.enclen - 1; p <= m; p += 1) r.j = p, r.char = v(r.enc, r.j), x(r.revenc, r.enclen - r.j - 1, r.char);
			r.enc = r.revenc;
		}
		C(r.sbs, (r.i - 1) * 4 + 3, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B((r.i - 1) * 7 + 15 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	C(r.sbs, 27, v(r.ean13_encs, 11));
	for (var h = 7; h <= 12; h += 1) {
		r.i = h, T(r.ean13_barchars, S(r.barcode, r.i, 1)), $--;
		var g = n[--$];
		r.indx = g.length, $ -= 2, r.enc = v(r.ean13_encs, r.indx), C(r.sbs, (r.i - 1) * 4 + 8, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B((r.i - 1) * 7 + 19 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	C(r.sbs, 56, v(r.ean13_encs, 12)), n[$++] = 1e400;
	for (var _ = r.sbs, y = 0, b = _.length; y < b; y++) n[$++] = v(_, y) - 48;
	if (r.sbs = l(), r.height == -1 && (r.height = 1), r.includetext) {
		r.guardheight = B(r.height + r.descent), n[$++] = 1e400, n[$++] = r.guardheight, n[$++] = r.guardheight;
		for (var w = 0; w < 12; w++) n[$++] = r.height;
		n[$++] = r.guardheight, n[$++] = r.guardheight;
		for (var D = 0; D < 12; D++) n[$++] = r.height;
		n[$++] = r.guardheight, n[$++] = r.guardheight, r.bhs = l(), n[$++] = 1e400, n[$++] = -r.descent, n[$++] = -r.descent;
		for (var O = 0; O < 12; O++) n[$++] = 0;
		n[$++] = -r.descent, n[$++] = -r.descent;
		for (var A = 0; A < 12; A++) n[$++] = 0;
		n[$++] = -r.descent, n[$++] = -r.descent, r.bbs = l();
	} else {
		n[$++] = 1e400;
		for (var j = 0; j < 30; j++) n[$++] = r.height;
		r.bhs = l(), n[$++] = 1e400;
		for (var N = 0; N < 30; N++) n[$++] = 0;
		r.bbs = l(), r.txt = l([]);
	}
	if (r.guardrightypos = -5, r.addon.length != 0) {
		if (n[$++] = 1e400, n[$++] = "includetext", n[$++] = !0, n[$++] = "height", n[$++] = r.height, r.includetext) {
			var P = n[--$];
			n[$++] = B(P - .15);
		}
		n[$++] = "addondescent", n[$++] = r.addondescent, n[$++] = "text1xoffset", r.addontextxoffset == null ? n[$++] = B(98.25 + r.addongap) : n[$++] = r.addontextxoffset, r.addontextyoffset != null && (n[$++] = "text1yoffset", n[$++] = r.addontextyoffset), n[$++] = "text1size", r.addontextsize == null ? n[$++] = r.text1size : n[$++] = r.addontextsize;
		var F = M(r.addontextfont, "unset") ? r.addontextfont : r.text1font;
		n[$++] = "text1font", n[$++] = F, r.addopts = u(), r.bwipp_dontdraw = !0, r.addon.length == 2 && (n[$++] = r.addon, n[$++] = r.addopts, X()), r.addon.length == 5 && (n[$++] = r.addon, n[$++] = r.addopts, Y());
		var I = n[--$];
		r.addcode = I, n[$++] = 1e400, k(r.sbs);
		var L = v(r.addcode, "sbs");
		n[$++] = r.addongap, k(L), r.sbs = l(), n[$++] = 1e400, k(r.bhs), k(v(r.addcode, "bhs")), r.bhs = l(), n[$++] = 1e400, k(r.bbs), k(v(r.addcode, "bbs")), r.bbs = l(), n[$++] = 1e400, k(r.txt), k(v(r.addcode, "txt")), r.txt = l(), r.guardrightypos = v(r.addcode, "guardrightypos");
	}
	n[$++] = 1e400, n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = r.sbs, n[$++] = "bhs", n[$++] = r.bhs, n[$++] = "bbs", n[$++] = r.bbs, n[$++] = "txt", n[$++] = r.txt, n[$++] = "opt", n[$++] = r.options, n[$++] = "guardrightpos", r.addon.length == 0 ? n[$++] = 7 : n[$++] = 5, n[$++] = "guardrightypos", n[$++] = r.guardrightypos, n[$++] = "borderleft", n[$++] = 11, n[$++] = "borderright", r.addon.length == 0 ? n[$++] = 7 : n[$++] = 5, n[$++] = "bordertop", n[$++] = 0, n[$++] = "borderbottom", n[$++] = 5 + r.guarddescent * r.modunit;
	var R = u();
	n[$++] = R, r._render && Z(), r = e;
}
function ne() {
	if (!ne.globals) {
		var e = r;
		r = ne.globals = {}, r.ean8_encs = l([
			"3211",
			"2221",
			"2122",
			"1411",
			"1132",
			"1231",
			"1114",
			"1312",
			"1213",
			"3112",
			"111",
			"11111",
			"111"
		]), r.ean8_barchars = "0123456789", r = e;
	}
	var e = r;
	r = Object.assign({}, r, ne.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 12, r.text1xoffset = 7.25, r.text1yoffset = -5.25, r.height = -1, r.guarddescent = 5, r.addondescent = null, r.width = 0, r.modunit = 1, r.permitaddon = !1, r.addongap = 12, r.addontextfont = "unset", r.addontextsize = null, r.addontextxoffset = null, r.addontextyoffset = null, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	if (r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), T(r.barcode, " "), n[--$]) {
		var a = n[--$];
		r.barcode = a, $--;
		var o = n[--$];
		r.addon = o;
	} else $--, r.addon = "";
	r.barcode.length != 7 && r.barcode.length != 8 && (n[$++] = "bwipp.ean8badLength#7152", n[$++] = "EAN-8 must be 7 or 8 digits", V()), E(r.barcode, function() {
		var e = n[--$];
		(e < 48 || e > 57) && (n[$++] = "bwipp.ean8badCharacter#7156", n[$++] = "EAN-8 must contain only digits", V());
	}), r.addon.length != 0 && r.addon.length != 2 && r.addon.length != 5 && (n[$++] = "bwipp.ean8badAddOnLength#7160", n[$++] = "Add-on for EAN-8 must be 2 or 5 digits", V()), !r.permitaddon && r.addon.length != 0 && (n[$++] = "bwipp.ean8badAddOnLength#7163", n[$++] = "Non-standard use of add-on for EAN-8 requires \"permitaddon\" option", V()), r.descent = r.guarddescent * r.modunit / 72, r.addondescent ?? (r.addondescent = r.guarddescent), r.pad = d(8), r.checksum = 0;
	for (var s = 0; s <= 6; s += 1) r.i = s, r.barchar = v(r.barcode, r.i) - 48, r.i % 2 == 0 ? r.checksum = B(r.barchar * 3 + r.checksum) : r.checksum = B(r.barchar + r.checksum);
	r.checksum = (10 - r.checksum % 10) % 10, r.barcode.length == 8 && v(r.barcode, 7) != r.checksum + 48 && (n[$++] = "bwipp.ean8badCheckDigit#7192", n[$++] = "Incorrect EAN-8 check digit provided", V()), C(r.pad, 0, r.barcode), x(r.pad, 7, r.checksum + 48), r.barcode = r.pad, r.sbs = d(43), r.txt = l(8), C(r.sbs, 0, v(r.ean8_encs, 10));
	for (var c = 0; c <= 3; c += 1) {
		r.i = c, T(r.ean8_barchars, S(r.barcode, r.i, 1)), $--;
		var f = n[--$];
		r.indx = f.length, $ -= 2, r.enc = v(r.ean8_encs, r.indx), C(r.sbs, r.i * 4 + 3, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B(r.i * 7 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	C(r.sbs, 19, v(r.ean8_encs, 11));
	for (var p = 4; p <= 7; p += 1) {
		r.i = p, T(r.ean8_barchars, S(r.barcode, r.i, 1)), $--;
		var m = n[--$];
		r.indx = m.length, $ -= 2, r.enc = v(r.ean8_encs, r.indx), C(r.sbs, r.i * 4 + 8, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B(r.i * 7 + r.text1xoffset) + 4,
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	C(r.sbs, 40, v(r.ean8_encs, 12)), n[$++] = 1e400;
	for (var h = r.sbs, g = 0, _ = h.length; g < _; g++) n[$++] = v(h, g) - 48;
	if (r.sbs = l(), r.height == -1 && (r.height = 1), r.includetext) {
		r.guardheight = B(r.height + r.descent), n[$++] = 1e400, n[$++] = r.guardheight, n[$++] = r.guardheight;
		for (var y = 0; y < 8; y++) n[$++] = r.height;
		n[$++] = r.guardheight, n[$++] = r.guardheight;
		for (var b = 0; b < 8; b++) n[$++] = r.height;
		n[$++] = r.guardheight, n[$++] = r.guardheight, r.bhs = l(), n[$++] = 1e400, n[$++] = -r.descent, n[$++] = -r.descent;
		for (var w = 0; w < 8; w++) n[$++] = 0;
		n[$++] = -r.descent, n[$++] = -r.descent;
		for (var D = 0; D < 8; D++) n[$++] = 0;
		n[$++] = -r.descent, n[$++] = -r.descent, r.bbs = l();
	} else {
		n[$++] = 1e400;
		for (var O = 0; O < 22; O++) n[$++] = r.height;
		r.bhs = l(), n[$++] = 1e400;
		for (var A = 0; A < 22; A++) n[$++] = 0;
		r.bbs = l(), r.txt = l([]);
	}
	if (r.guardrightypos = -5, r.addon.length != 0) {
		if (n[$++] = 1e400, n[$++] = "includetext", n[$++] = !0, n[$++] = "height", n[$++] = r.height, r.includetext) {
			var j = n[--$];
			n[$++] = B(j - .15);
		}
		n[$++] = "addondescent", n[$++] = r.addondescent, n[$++] = "text1xoffset", r.addontextxoffset == null ? n[$++] = B(70.25 + r.addongap) : n[$++] = r.addontextxoffset, r.addontextyoffset != null && (n[$++] = "text1yoffset", n[$++] = r.addontextyoffset), n[$++] = "text1size", r.addontextsize == null ? n[$++] = r.text1size : n[$++] = r.addontextsize;
		var N = M(r.addontextfont, "unset") ? r.addontextfont : r.text1font;
		n[$++] = "text1font", n[$++] = N, r.addopts = u(), r.bwipp_dontdraw = !0, r.addon.length == 2 && (n[$++] = r.addon, n[$++] = r.addopts, X()), r.addon.length == 5 && (n[$++] = r.addon, n[$++] = r.addopts, Y());
		var P = n[--$];
		r.addcode = P, n[$++] = 1e400, k(r.sbs);
		var F = v(r.addcode, "sbs");
		n[$++] = r.addongap, k(F), r.sbs = l(), n[$++] = 1e400, k(r.bhs), k(v(r.addcode, "bhs")), r.bhs = l(), n[$++] = 1e400, k(r.bbs), k(v(r.addcode, "bbs")), r.bbs = l(), n[$++] = 1e400, k(r.txt), k(v(r.addcode, "txt")), r.txt = l(), r.guardrightypos = v(r.addcode, "guardrightypos");
	}
	n[$++] = 1e400, n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = r.sbs, n[$++] = "bhs", n[$++] = r.bhs, n[$++] = "bbs", n[$++] = r.bbs, n[$++] = "txt", n[$++] = r.txt, n[$++] = "opt", n[$++] = r.options, n[$++] = "guardleftpos", n[$++] = 7, n[$++] = "guardleftypos", n[$++] = -5, n[$++] = "guardrightpos", r.addon.length == 0 ? n[$++] = 7 : n[$++] = 5, n[$++] = "guardrightypos", n[$++] = r.guardrightypos, n[$++] = "borderleft", n[$++] = 7, n[$++] = "borderright", r.addon.length == 0 ? n[$++] = 7 : n[$++] = 5, n[$++] = "bordertop", n[$++] = 0, n[$++] = "borderbottom", n[$++] = 5 + r.guarddescent * r.modunit;
	var I = u();
	n[$++] = I, r._render && Z(), r = e;
}
function re() {
	if (!re.globals) {
		var e = r;
		r = re.globals = {}, r.upca_encs = l([
			"3211",
			"2221",
			"2122",
			"1411",
			"1132",
			"1231",
			"1114",
			"1312",
			"1213",
			"3112",
			"111",
			"11111",
			"111"
		]), r.upca_barchars = "0123456789", r = e;
	}
	var e = r;
	r = Object.assign({}, r, re.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 12, r.text1xoffset = -5.75, r.text1yoffset = -5.25, r.height = -1, r.guarddescent = 5, r.addondescent = null, r.width = 0, r.modunit = 1, r.addongap = 12, r.addontextfont = "unset", r.addontextsize = null, r.addontextxoffset = null, r.addontextyoffset = null, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	if (r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), T(r.barcode, " "), n[--$]) {
		var a = n[--$];
		r.barcode = a, $--;
		var o = n[--$];
		r.addon = o;
	} else $--, r.addon = "";
	if (r.barcode.length == 7 || r.barcode.length == 8) {
		E(r.barcode, function() {
			var e = n[--$];
			(e < 48 || e > 57) && (n[$++] = "bwipp.upcAupcEbadCharacter#7417", n[$++] = "UPC-E must contain only digits", V());
		});
		var s = v(r.barcode, 0);
		s != 48 && s != 49 && (n[$++] = "bwipp.upcAupcEbadNumberSystem#7421", n[$++] = "UPC-E must have number system 0 or 1", V());
		for (var c = 0; c < 1; c++) {
			var f = r.barcode.length == 8 ? 12 : 11;
			if (r.upcacode = d(f), v(r.barcode, 6) - 48 <= 2) {
				C(r.upcacode, 0, S(r.barcode, 0, 3)), C(r.upcacode, 3, S(r.barcode, 6, 1)), C(r.upcacode, 4, "0000"), C(r.upcacode, 8, S(r.barcode, 3, 3));
				break;
			}
			if (v(r.barcode, 6) - 48 == 3) {
				C(r.upcacode, 0, S(r.barcode, 0, 4)), C(r.upcacode, 4, "00000"), C(r.upcacode, 9, S(r.barcode, 4, 2));
				break;
			}
			if (v(r.barcode, 6) - 48 == 4) {
				C(r.upcacode, 0, S(r.barcode, 0, 5)), C(r.upcacode, 5, "00000"), C(r.upcacode, 10, S(r.barcode, 5, 1));
				break;
			}
			if (v(r.barcode, 6) - 48 >= 5) {
				C(r.upcacode, 0, S(r.barcode, 0, 6)), C(r.upcacode, 6, "0000"), C(r.upcacode, 10, S(r.barcode, 6, 1));
				break;
			}
		}
		r.barcode.length == 8 && C(r.upcacode, 11, S(r.barcode, 7, 1)), r.barcode = r.upcacode;
	}
	r.barcode.length != 11 && r.barcode.length != 12 && (n[$++] = "bwipp.upcAbadLength#7461", n[$++] = "UPC-A must be 11 or 12 digits", V());
	for (var p = r.barcode, m = 0, h = p.length; m < h; m++) {
		var g = v(p, m);
		(g < 48 || g > 57) && (n[$++] = "bwipp.upcAbadCharacter#7465", n[$++] = "UPC-A must contain only digits", V());
	}
	r.addon.length != 0 && r.addon.length != 2 && r.addon.length != 5 && (n[$++] = "bwipp.upcAbadAddOnLength#7469", n[$++] = "Add-on for UPC-A must be 2 or 5 digits", V()), r.descent = r.guarddescent * r.modunit / 72, r.addondescent ?? (r.addondescent = r.guarddescent), r.pad = d(12), r.checksum = 0;
	for (var _ = 0; _ <= 10; _ += 1) r.i = _, r.barchar = v(r.barcode, r.i) - 48, r.i % 2 == 0 ? r.checksum += r.barchar * 3 : r.checksum += r.barchar;
	r.checksum = (10 - r.checksum % 10) % 10, r.barcode.length == 12 && v(r.barcode, 11) != r.checksum + 48 && (n[$++] = "bwipp.upcAbadCheckDigit#7498", n[$++] = "Incorrect UPC check digit provided", V()), C(r.pad, 0, r.barcode), x(r.pad, 11, r.checksum + 48), r.barcode = r.pad, r.sbs = d(59), r.txt = l(12), C(r.sbs, 0, v(r.upca_encs, 10));
	for (var y = 0; y <= 5; y += 1) {
		r.i = y, T(r.upca_barchars, S(r.barcode, r.i, 1)), $--;
		var b = n[--$];
		r.indx = b.length, $ -= 2, r.enc = v(r.upca_encs, r.indx), C(r.sbs, r.i * 4 + 3, r.enc), r.i == 0 ? x(r.txt, 0, l([
			S(r.barcode, 0, 1),
			r.text1xoffset,
			r.text1yoffset,
			r.text1font,
			r.text1size - 2
		])) : x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B(r.i * 7 + 13 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	C(r.sbs, 27, v(r.upca_encs, 11));
	for (var w = 6; w <= 11; w += 1) {
		r.i = w, T(r.upca_barchars, S(r.barcode, r.i, 1)), $--;
		var D = n[--$];
		r.indx = D.length, $ -= 2, r.enc = v(r.upca_encs, r.indx), C(r.sbs, r.i * 4 + 8, r.enc), r.i == 11 ? x(r.txt, 11, l([
			S(r.barcode, 11, 1),
			r.text1xoffset + 107,
			r.text1yoffset,
			r.text1font,
			r.text1size - 2
		])) : x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B(r.i * 7 + r.text1xoffset) + 17,
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	C(r.sbs, 56, v(r.upca_encs, 12)), n[$++] = 1e400;
	for (var O = r.sbs, A = 0, j = O.length; A < j; A++) n[$++] = v(O, A) - 48;
	if (r.sbs = l(), r.height == -1 && (r.height = 1), r.includetext) {
		r.guardheight = B(r.height + r.descent), n[$++] = 1e400;
		for (var N = 0; N < 4; N++) n[$++] = r.guardheight;
		for (var P = 0; P < 10; P++) n[$++] = r.height;
		n[$++] = r.guardheight, n[$++] = r.guardheight;
		for (var F = 0; F < 10; F++) n[$++] = r.height;
		for (var I = 0; I < 4; I++) n[$++] = r.guardheight;
		r.bhs = l(), n[$++] = 1e400;
		for (var L = 0; L < 4; L++) n[$++] = -r.descent;
		for (var R = 0; R < 10; R++) n[$++] = 0;
		n[$++] = -r.descent, n[$++] = -r.descent;
		for (var z = 0; z < 10; z++) n[$++] = 0;
		for (var H = 0; H < 4; H++) n[$++] = -r.descent;
		r.bbs = l();
	} else {
		n[$++] = 1e400;
		for (var U = 0; U < 30; U++) n[$++] = r.height;
		r.bhs = l(), n[$++] = 1e400;
		for (var W = 0; W < 30; W++) n[$++] = 0;
		r.bbs = l(), r.txt = l([]);
	}
	if (r.guardrightypos = -5, r.addon.length != 0) {
		if (n[$++] = 1e400, n[$++] = "includetext", n[$++] = !0, n[$++] = "height", n[$++] = r.height, r.includetext) {
			var G = n[--$];
			n[$++] = B(G - .15);
		}
		n[$++] = "addondescent", n[$++] = r.addondescent, n[$++] = "text1xoffset", r.addontextxoffset == null ? n[$++] = B(98.25 + r.addongap) : n[$++] = r.addontextxoffset, r.addontextyoffset != null && (n[$++] = "text1yoffset", n[$++] = r.addontextyoffset), n[$++] = "text1size", r.addontextsize == null ? n[$++] = r.text1size : n[$++] = r.addontextsize;
		var q = M(r.addontextfont, "unset") ? r.addontextfont : r.text1font;
		n[$++] = "text1font", n[$++] = q, r.addopts = u(), r.bwipp_dontdraw = !0, r.addon.length == 2 && (n[$++] = r.addon, n[$++] = r.addopts, X()), r.addon.length == 5 && (n[$++] = r.addon, n[$++] = r.addopts, Y());
		var J = n[--$];
		r.addcode = J, n[$++] = 1e400, k(r.sbs);
		var ee = v(r.addcode, "sbs");
		n[$++] = r.addongap, k(ee), r.sbs = l(), n[$++] = 1e400, k(r.bhs), k(v(r.addcode, "bhs")), r.bhs = l(), n[$++] = 1e400, k(r.bbs), k(v(r.addcode, "bbs")), r.bbs = l(), n[$++] = 1e400, k(r.txt), k(v(r.addcode, "txt")), r.txt = l(), r.guardrightypos = v(r.addcode, "guardrightypos");
	}
	n[$++] = 1e400, n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = r.sbs, n[$++] = "bhs", n[$++] = r.bhs, n[$++] = "bbs", n[$++] = r.bbs, n[$++] = "txt", n[$++] = r.txt, n[$++] = "opt", n[$++] = r.options, n[$++] = "guardrightpos", r.addon.length == 0 ? n[$++] = 9 : n[$++] = 5, n[$++] = "guardrightypos", n[$++] = r.guardrightypos, n[$++] = "borderleft", n[$++] = 9, n[$++] = "borderright", r.addon.length == 0 ? n[$++] = 9 : n[$++] = 5, n[$++] = "bordertop", n[$++] = 0, n[$++] = "borderbottom", n[$++] = 5 + r.guarddescent * r.modunit;
	var te = u();
	n[$++] = te, r._render && Z(), r = e;
}
function ie() {
	if (!ie.globals) {
		var e = r;
		r = ie.globals = {}, r.upce_encs = l([
			"3211",
			"2221",
			"2122",
			"1411",
			"1132",
			"1231",
			"1114",
			"1312",
			"1213",
			"3112",
			"111",
			"111111"
		]), r.upce_barchars = "0123456789", r.upce_mirrormaps = l([
			"000111",
			"001011",
			"001101",
			"001110",
			"010011",
			"011001",
			"011100",
			"010101",
			"010110",
			"011010"
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, ie.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 12, r.text1xoffset = -5.75, r.text1yoffset = -5.25, r.height = -1, r.guarddescent = 5, r.addondescent = null, r.width = 0, r.modunit = 1, r.addongap = 12, r.addontextfont = "unset", r.addontextsize = null, r.addontextxoffset = null, r.addontextyoffset = null, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	if (r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), T(r.barcode, " "), n[--$]) {
		var a = n[--$];
		r.barcode = a, $--;
		var o = n[--$];
		r.addon = o;
	} else $--, r.addon = "";
	if (r.barcode.length == 11 || r.barcode.length == 12) {
		E(r.barcode, function() {
			var e = n[--$];
			(e < 48 || e > 57) && (n[$++] = "bwipp.upcEupcAbadCharacter#7734", n[$++] = "UPC-A must contain only digits", V());
		});
		for (var s = 0; s < 1; s++) {
			var c = r.barcode.length == 12 ? 8 : 7;
			if (r.upcecode = d(c), v(r.barcode, 3) - 48 <= 2 && j(S(r.barcode, 4, 4), "0000")) {
				C(r.upcecode, 0, S(r.barcode, 0, 3)), C(r.upcecode, 3, S(r.barcode, 8, 3)), C(r.upcecode, 6, S(r.barcode, 3, 1));
				break;
			}
			if (j(S(r.barcode, 4, 5), "00000")) {
				C(r.upcecode, 0, S(r.barcode, 0, 4)), C(r.upcecode, 4, S(r.barcode, 9, 2)), C(r.upcecode, 6, "3");
				break;
			}
			if (j(S(r.barcode, 5, 5), "00000")) {
				C(r.upcecode, 0, S(r.barcode, 0, 5)), C(r.upcecode, 5, S(r.barcode, 10, 1)), C(r.upcecode, 6, "4");
				break;
			}
			if (v(r.barcode, 10) - 48 >= 5 && j(S(r.barcode, 6, 4), "0000")) {
				C(r.upcecode, 0, S(r.barcode, 0, 6)), C(r.upcecode, 6, S(r.barcode, 10, 1));
				break;
			}
			n[$++] = "bwipp.upcEupcAnotCompressible#7762", n[$++] = "UPC-A cannot be converted to a UPC-E", V();
		}
		r.barcode.length == 12 && C(r.upcecode, 7, S(r.barcode, 11, 1)), r.barcode = r.upcecode;
	}
	r.barcode.length != 7 && r.barcode.length != 8 && (n[$++] = "bwipp.upcEbadLength#7774", n[$++] = "UPC-E must be 7 or 8 digits", V());
	for (var f = r.barcode, p = 0, m = f.length; p < m; p++) {
		var h = v(f, p);
		(h < 48 || h > 57) && (n[$++] = "bwipp.upcEbadCharacter#7778", n[$++] = "UPC-E must contain only digits", V());
	}
	r.addon.length != 0 && r.addon.length != 2 && r.addon.length != 5 && (n[$++] = "bwipp.upcEbadAddOnLength#7782", n[$++] = "Add-on for UPC-E must be 2 or 5 digits", V());
	var g = v(r.barcode, 0);
	g != 48 && g != 49 && (n[$++] = "bwipp.upcEbadNumberSystem#7789", n[$++] = "UPC-E must have number system 0 or 1", V()), r.descent = r.guarddescent * r.modunit / 72, r.addondescent ?? (r.addondescent = r.guarddescent);
	for (var _ = 0; _ < 1; _++) {
		if (r.upcacode = d(11), v(r.barcode, 6) - 48 <= 2) {
			C(r.upcacode, 0, S(r.barcode, 0, 3)), C(r.upcacode, 3, S(r.barcode, 6, 1)), C(r.upcacode, 4, "0000"), C(r.upcacode, 8, S(r.barcode, 3, 3));
			break;
		}
		if (v(r.barcode, 6) - 48 == 3) {
			C(r.upcacode, 0, S(r.barcode, 0, 4)), C(r.upcacode, 4, "00000"), C(r.upcacode, 9, S(r.barcode, 4, 2));
			break;
		}
		if (v(r.barcode, 6) - 48 == 4) {
			C(r.upcacode, 0, S(r.barcode, 0, 5)), C(r.upcacode, 5, "00000"), C(r.upcacode, 10, S(r.barcode, 5, 1));
			break;
		}
		if (v(r.barcode, 6) - 48 >= 5) {
			C(r.upcacode, 0, S(r.barcode, 0, 6)), C(r.upcacode, 6, "0000"), C(r.upcacode, 10, S(r.barcode, 6, 1));
			break;
		}
	}
	r.checksum = 0;
	for (var y = 0; y <= 10; y += 1) r.i = y, r.barchar = v(r.upcacode, r.i) - 48, r.i % 2 == 0 ? r.checksum += r.barchar * 3 : r.checksum += r.barchar;
	if (r.checksum = (10 - r.checksum % 10) % 10, r.barcode.length == 8 && v(r.barcode, 7) != r.checksum + 48 && (n[$++] = "bwipp.upcEbadCheckDigit#7845", n[$++] = "Incorrect UPC check digit provided", V()), r.pad = d(8), C(r.pad, 0, r.barcode), x(r.pad, 7, r.checksum + 48), r.barcode = r.pad, r.txt = l(8), x(r.txt, 0, l([
		S(r.barcode, 0, 1),
		r.text1xoffset,
		r.text1yoffset,
		r.text1font,
		r.text1size - 2
	])), r.mirrormap = v(r.upce_mirrormaps, r.checksum), v(r.barcode, 0) == 48) {
		r.invt = d(r.mirrormap.length);
		for (var b = 0, w = r.mirrormap.length - 1; b <= w; b += 1) r.i = b, v(r.mirrormap, r.i) == 48 ? x(r.invt, r.i, 49) : x(r.invt, r.i, 48);
		r.mirrormap = r.invt;
	}
	r.sbs = d(33), C(r.sbs, 0, v(r.upce_encs, 10));
	for (var D = 1; D <= 6; D += 1) {
		r.i = D, T(r.upce_barchars, S(r.barcode, r.i, 1)), $--;
		var O = n[--$];
		if (r.indx = O.length, $ -= 2, r.enc = v(r.upce_encs, r.indx), v(r.mirrormap, r.i - 1) == 49) {
			r.enclen = r.enc.length, r.revenc = d(r.enclen);
			for (var A = 0, N = r.enclen - 1; A <= N; A += 1) r.j = A, r.char = v(r.enc, r.j), x(r.revenc, r.enclen - r.j - 1, r.char);
			r.enc = r.revenc;
		}
		C(r.sbs, (r.i - 1) * 4 + 3, r.enc), x(r.txt, r.i, l([
			S(r.barcode, r.i, 1),
			B((r.i - 1) * 7 + 13 + r.text1xoffset),
			r.text1yoffset,
			r.text1font,
			r.text1size
		]));
	}
	x(r.txt, 7, l([
		S(r.barcode, 7, 1),
		B(63 + r.text1xoffset),
		r.text1yoffset,
		r.text1font,
		r.text1size - 2
	])), C(r.sbs, 27, v(r.upce_encs, 11)), n[$++] = 1e400;
	for (var P = r.sbs, F = 0, I = P.length; F < I; F++) n[$++] = v(P, F) - 48;
	if (r.sbs = l(), r.height == -1 && (r.height = 1), r.includetext) {
		r.guardheight = B(r.height + r.descent), n[$++] = 1e400, n[$++] = r.guardheight, n[$++] = r.guardheight;
		for (var L = 0; L < 12; L++) n[$++] = r.height;
		n[$++] = r.guardheight, n[$++] = r.guardheight, n[$++] = r.guardheight, r.bhs = l(), n[$++] = 1e400, n[$++] = -r.descent, n[$++] = -r.descent;
		for (var R = 0; R < 12; R++) n[$++] = 0;
		n[$++] = -r.descent, n[$++] = -r.descent, n[$++] = -r.descent, r.bbs = l();
	} else {
		n[$++] = 1e400;
		for (var z = 0; z < 17; z++) n[$++] = r.height;
		r.bhs = l(), n[$++] = 1e400;
		for (var H = 0; H < 17; H++) n[$++] = 0;
		r.bbs = l(), r.txt = l([]);
	}
	if (r.guardrightypos = -5, r.addon.length != 0) {
		if (n[$++] = 1e400, n[$++] = "includetext", n[$++] = !0, n[$++] = "height", n[$++] = r.height, r.includetext) {
			var U = n[--$];
			n[$++] = B(U - .15);
		}
		n[$++] = "addondescent", n[$++] = r.addondescent, n[$++] = "text1xoffset", r.addontextxoffset == null ? n[$++] = B(54.25 + r.addongap) : n[$++] = r.addontextxoffset, r.addontextyoffset != null && (n[$++] = "text1yoffset", n[$++] = r.addontextyoffset), n[$++] = "text1size", r.addontextsize == null ? n[$++] = r.text1size : n[$++] = r.addontextsize;
		var W = M(r.addontextfont, "unset") ? r.addontextfont : r.text1font;
		n[$++] = "text1font", n[$++] = W, r.addopts = u(), r.bwipp_dontdraw = !0, r.addon.length == 2 && (n[$++] = r.addon, n[$++] = r.addopts, X()), r.addon.length == 5 && (n[$++] = r.addon, n[$++] = r.addopts, Y());
		var G = n[--$];
		r.addcode = G, n[$++] = 1e400, k(r.sbs);
		var q = v(r.addcode, "sbs");
		n[$++] = r.addongap, k(q), r.sbs = l(), n[$++] = 1e400, k(r.bhs), k(v(r.addcode, "bhs")), r.bhs = l(), n[$++] = 1e400, k(r.bbs), k(v(r.addcode, "bbs")), r.bbs = l(), n[$++] = 1e400, k(r.txt), k(v(r.addcode, "txt")), r.txt = l(), r.guardrightypos = v(r.addcode, "guardrightypos");
	}
	n[$++] = 1e400, n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = r.sbs, n[$++] = "bhs", n[$++] = r.bhs, n[$++] = "bbs", n[$++] = r.bbs, n[$++] = "txt", n[$++] = r.txt, n[$++] = "opt", n[$++] = r.options, n[$++] = "guardrightpos", r.addon.length == 0 ? n[$++] = 9 : n[$++] = 5, n[$++] = "guardrightypos", n[$++] = r.guardrightypos, n[$++] = "borderleft", n[$++] = 9, n[$++] = "borderright", r.addon.length == 0 ? n[$++] = 9 : n[$++] = 5, n[$++] = "bordertop", n[$++] = 0, n[$++] = "borderbottom", n[$++] = 5 + r.guarddescent * r.modunit;
	var J = u();
	n[$++] = J, r._render && Z(), r = e;
}
function ae() {
	if (!ae.globals) {
		var e = r;
		r = ae.globals = {}, r.code128_sta = -1, r.code128_stb = -2, r.code128_stc = -3, r.code128_swa = -4, r.code128_swb = -5, r.code128_swc = -6, r.code128_fn1 = -7, r.code128_fn2 = -8, r.code128_fn3 = -9, r.code128_fn4 = -10, r.code128_sft = -11, r.code128_stp = -12, r.code128_lka = -13, r.code128_lkc = -14, r.sta = r.code128_sta, r.stb = r.code128_stb, r.stc = r.code128_stc, r.swa = r.code128_swa, r.swb = r.code128_swb, r.swc = r.code128_swc, r.fn1 = r.code128_fn1, r.fn2 = r.code128_fn2, r.fn3 = r.code128_fn3, r.fn4 = r.code128_fn4, r.sft = r.code128_sft, r.stp = r.code128_stp, r.lka = r.code128_lka, r.lkc = r.code128_lkc, r.code128_charmaps = l([
			l([
				32,
				32,
				"00"
			]),
			l([
				"!",
				"!",
				"01"
			]),
			l([
				"\"",
				"\"",
				"02"
			]),
			l([
				"#",
				"#",
				"03"
			]),
			l([
				"$",
				"$",
				"04"
			]),
			l([
				"%",
				"%",
				"05"
			]),
			l([
				"&",
				"&",
				"06"
			]),
			l([
				"'",
				"'",
				"07"
			]),
			l([
				40,
				40,
				"08"
			]),
			l([
				41,
				41,
				"09"
			]),
			l([
				"*",
				"*",
				"10"
			]),
			l([
				"+",
				"+",
				"11"
			]),
			l([
				",",
				",",
				"12"
			]),
			l([
				"-",
				"-",
				"13"
			]),
			l([
				".",
				".",
				"14"
			]),
			l([
				"/",
				"/",
				"15"
			]),
			l([
				"0",
				"0",
				"16"
			]),
			l([
				"1",
				"1",
				"17"
			]),
			l([
				"2",
				"2",
				"18"
			]),
			l([
				"3",
				"3",
				"19"
			]),
			l([
				"4",
				"4",
				"20"
			]),
			l([
				"5",
				"5",
				"21"
			]),
			l([
				"6",
				"6",
				"22"
			]),
			l([
				"7",
				"7",
				"23"
			]),
			l([
				"8",
				"8",
				"24"
			]),
			l([
				"9",
				"9",
				"25"
			]),
			l([
				":",
				":",
				"26"
			]),
			l([
				";",
				";",
				"27"
			]),
			l([
				"<",
				"<",
				"28"
			]),
			l([
				"=",
				"=",
				"29"
			]),
			l([
				">",
				">",
				"30"
			]),
			l([
				"?",
				"?",
				"31"
			]),
			l([
				"@",
				"@",
				"32"
			]),
			l([
				"A",
				"A",
				"33"
			]),
			l([
				"B",
				"B",
				"34"
			]),
			l([
				"C",
				"C",
				"35"
			]),
			l([
				"D",
				"D",
				"36"
			]),
			l([
				"E",
				"E",
				"37"
			]),
			l([
				"F",
				"F",
				"38"
			]),
			l([
				"G",
				"G",
				"39"
			]),
			l([
				"H",
				"H",
				"40"
			]),
			l([
				"I",
				"I",
				"41"
			]),
			l([
				"J",
				"J",
				"42"
			]),
			l([
				"K",
				"K",
				"43"
			]),
			l([
				"L",
				"L",
				"44"
			]),
			l([
				"M",
				"M",
				"45"
			]),
			l([
				"N",
				"N",
				"46"
			]),
			l([
				"O",
				"O",
				"47"
			]),
			l([
				"P",
				"P",
				"48"
			]),
			l([
				"Q",
				"Q",
				"49"
			]),
			l([
				"R",
				"R",
				"50"
			]),
			l([
				"S",
				"S",
				"51"
			]),
			l([
				"T",
				"T",
				"52"
			]),
			l([
				"U",
				"U",
				"53"
			]),
			l([
				"V",
				"V",
				"54"
			]),
			l([
				"W",
				"W",
				"55"
			]),
			l([
				"X",
				"X",
				"56"
			]),
			l([
				"Y",
				"Y",
				"57"
			]),
			l([
				"Z",
				"Z",
				"58"
			]),
			l([
				"[",
				"[",
				"59"
			]),
			l([
				92,
				92,
				"60"
			]),
			l([
				"]",
				"]",
				"61"
			]),
			l([
				"^",
				"^",
				"62"
			]),
			l([
				"_",
				"_",
				"63"
			]),
			l([
				0,
				"`",
				"64"
			]),
			l([
				1,
				"a",
				"65"
			]),
			l([
				2,
				"b",
				"66"
			]),
			l([
				3,
				"c",
				"67"
			]),
			l([
				4,
				"d",
				"68"
			]),
			l([
				5,
				"e",
				"69"
			]),
			l([
				6,
				"f",
				"70"
			]),
			l([
				7,
				"g",
				"71"
			]),
			l([
				8,
				"h",
				"72"
			]),
			l([
				9,
				"i",
				"73"
			]),
			l([
				10,
				"j",
				"74"
			]),
			l([
				11,
				"k",
				"75"
			]),
			l([
				12,
				"l",
				"76"
			]),
			l([
				13,
				"m",
				"77"
			]),
			l([
				14,
				"n",
				"78"
			]),
			l([
				15,
				"o",
				"79"
			]),
			l([
				16,
				"p",
				"80"
			]),
			l([
				17,
				"q",
				"81"
			]),
			l([
				18,
				"r",
				"82"
			]),
			l([
				19,
				"s",
				"83"
			]),
			l([
				20,
				"t",
				"84"
			]),
			l([
				21,
				"u",
				"85"
			]),
			l([
				22,
				"v",
				"86"
			]),
			l([
				23,
				"w",
				"87"
			]),
			l([
				24,
				"x",
				"88"
			]),
			l([
				25,
				"y",
				"89"
			]),
			l([
				26,
				"z",
				"90"
			]),
			l([
				27,
				"{",
				"91"
			]),
			l([
				28,
				"|",
				"92"
			]),
			l([
				29,
				"}",
				"93"
			]),
			l([
				30,
				"~",
				"94"
			]),
			l([
				31,
				127,
				"95"
			]),
			l([
				r.fn3,
				r.fn3,
				"96"
			]),
			l([
				r.fn2,
				r.fn2,
				"97"
			]),
			l([
				r.sft,
				r.sft,
				"98"
			]),
			l([
				r.swc,
				r.swc,
				"99"
			]),
			l([
				r.swb,
				r.fn4,
				r.swb
			]),
			l([
				r.fn4,
				r.swa,
				r.swa
			]),
			l([
				r.fn1,
				r.fn1,
				r.fn1
			]),
			l([
				r.sta,
				r.sta,
				r.sta
			]),
			l([
				r.stb,
				r.stb,
				r.stb
			]),
			l([
				r.stc,
				r.stc,
				r.stc
			]),
			l([
				r.stp,
				r.stp,
				r.stp
			])
		]), r.code128_latch_a0 = l([
			"",
			"e",
			"e",
			"ee",
			"eee",
			"eee"
		]), r.code128_latch_b0 = l([
			"d",
			"",
			"d",
			"ddd",
			"dd",
			"ddd"
		]), r.code128_latch_c0 = l([
			"c",
			"c",
			"",
			"eec",
			"ddc",
			"dddc"
		]), r.code128_latch_a1 = l([
			"ee",
			"eee",
			"eee",
			"",
			"e",
			"e"
		]), r.code128_latch_b1 = l([
			"ddd",
			"dd",
			"ddd",
			"d",
			"",
			"d"
		]), r.code128_latch_c1 = l([
			"eec",
			"ddc",
			"dddc",
			"c",
			"c",
			""
		]);
		for (var t = [], i = r.code128_latch_a0, a = 0, o = i.length; a < o; a++) t[a] = v(i, a).length;
		t = l(t), r.code128_latch_length_a0 = t;
		for (var s = [], c = r.code128_latch_b0, f = 0, p = c.length; f < p; f++) s[f] = v(c, f).length;
		s = l(s), r.code128_latch_length_b0 = s;
		for (var m = [], h = r.code128_latch_c0, _ = 0, b = h.length; _ < b; _++) m[_] = v(h, _).length;
		m = l(m), r.code128_latch_length_c0 = m;
		for (var T = [], D = r.code128_latch_a1, P = 0, F = D.length; P < F; P++) T[P] = v(D, P).length;
		T = l(T), r.code128_latch_length_a1 = T;
		for (var I = [], L = r.code128_latch_b1, R = 0, z = L.length; R < z; R++) I[R] = v(L, R).length;
		I = l(I), r.code128_latch_length_b1 = I;
		for (var H = [], U = r.code128_latch_c1, W = 0, G = U.length; W < G; W++) H[W] = v(U, W).length;
		H = l(H), r.code128_latch_length_c1 = H, r.code128_latch_sequence = l([
			r.code128_latch_a0,
			r.code128_latch_b0,
			r.code128_latch_c0,
			r.code128_latch_a1,
			r.code128_latch_b1,
			r.code128_latch_c1
		]), r.code128_start_code = l([
			103,
			104,
			105
		]), r.code128_state_priority = l([
			1,
			0,
			2,
			4,
			3,
			5
		]), r.code128_start_state = l([
			0,
			1,
			2,
			0,
			1,
			2
		]), r.code128_start_length = l([
			1,
			1,
			1,
			1,
			1,
			1
		]);
		for (var q = [], ee = l([
			5,
			4,
			3,
			2,
			1,
			0
		]), Y = 0, X = ee.length; Y < X; Y++) q[Y] = v(r.code128_state_priority, v(ee, Y));
		q = l(q), r.code128_reverse_priority = q, n[$++] = 1e400;
		for (var te = r.code128_reverse_priority, ne = 0, re = te.length; ne < re; ne++) {
			var ie = v(te, ne), oe = v(r.code128_latch_length_a0, ie);
			n[$++] = ie, n[$++] = oe, n[$++] = ie;
		}
		var se = l();
		r.code128_prioritized_latch_length_a0 = se, n[$++] = 1e400;
		for (var ce = r.code128_reverse_priority, le = 0, ue = ce.length; le < ue; le++) {
			var de = v(ce, le), fe = v(r.code128_latch_length_a1, de);
			n[$++] = de, n[$++] = fe, n[$++] = de;
		}
		var pe = l();
		r.code128_prioritized_latch_length_a1 = pe, n[$++] = 1e400;
		for (var me = r.code128_reverse_priority, he = 0, ge = me.length; he < ge; he++) {
			var _e = v(me, he), et = v(r.code128_latch_length_b0, _e);
			n[$++] = _e, n[$++] = et, n[$++] = _e;
		}
		var tt = l();
		r.code128_prioritized_latch_length_b0 = tt, n[$++] = 1e400;
		for (var nt = r.code128_reverse_priority, rt = 0, it = nt.length; rt < it; rt++) {
			var at = v(nt, rt), Q = v(r.code128_latch_length_b1, at);
			n[$++] = at, n[$++] = Q, n[$++] = at;
		}
		var ot = l();
		r.code128_prioritized_latch_length_b1 = ot, n[$++] = 1e400;
		for (var st = r.code128_reverse_priority, ct = 0, lt = st.length; ct < lt; ct++) {
			var ut = v(st, ct), dt = v(r.code128_latch_length_c0, ut);
			n[$++] = ut, n[$++] = dt, n[$++] = ut;
		}
		var ft = l();
		r.code128_prioritized_latch_length_c0 = ft, n[$++] = 1e400;
		for (var pt = r.code128_reverse_priority, mt = 0, ht = pt.length; mt < ht; mt++) {
			var gt = v(pt, mt), _t = v(r.code128_latch_length_c1, gt);
			n[$++] = gt, n[$++] = _t, n[$++] = gt;
		}
		var en = l();
		r.code128_prioritized_latch_length_c1 = en, n[$++] = 1e400, n[$++] = r.fn3, n[$++] = 96, n[$++] = r.fn2, n[$++] = 97, n[$++] = r.fn1, n[$++] = 102, n[$++] = r.stp, n[$++] = 106, n[$++] = r.lka, n[$++] = 100, n[$++] = r.lkc, n[$++] = 99;
		var tn = u();
		r.code128_seta_new = tn, n[$++] = 1e400, n[$++] = r.fn3, n[$++] = 96, n[$++] = r.fn2, n[$++] = 97, n[$++] = r.fn1, n[$++] = 102, n[$++] = r.stp, n[$++] = 106, n[$++] = r.lka, n[$++] = 99, n[$++] = r.lkc, n[$++] = 101;
		var nn = u();
		r.code128_setb_new = nn, n[$++] = 1e400, n[$++] = r.fn1, n[$++] = 102, n[$++] = r.stp, n[$++] = 106, n[$++] = r.lka, n[$++] = 101, n[$++] = r.lkc, n[$++] = 100;
		var rn = u();
		r.code128_setc_new = rn, r.code128_encs = l(/* @__PURE__ */ "212222.222122.222221.121223.121322.131222.122213.122312.132212.221213.221312.231212.112232.122132.122231.113222.123122.123221.223211.221132.221231.213212.223112.312131.311222.321122.321221.312212.322112.322211.212123.212321.232121.111323.131123.131321.112313.132113.132311.211313.231113.231311.112133.112331.132131.113123.113321.133121.313121.211331.231131.213113.213311.213131.311123.311321.331121.312113.312311.332111.314111.221411.431111.111224.111422.121124.121421.141122.141221.112214.112412.122114.122411.142112.142211.241211.221114.413111.241112.134111.111242.121142.121241.114212.124112.124211.411212.421112.421211.212141.214121.412121.111143.111341.131141.114113.114311.411113.411311.113141.114131.311141.411131.211412.211214.211232.2331112".split(".")), r.code128_max_int = 0x7fffffff, r.charvals_legacy = l([
			/* @__PURE__ */ new Map(),
			/* @__PURE__ */ new Map(),
			/* @__PURE__ */ new Map()
		]);
		for (var an = 0, on = r.code128_charmaps.length - 1; an <= on; an += 1) {
			r.i = an, r.encs = v(r.code128_charmaps, r.i);
			for (var sn = 0; sn <= 2; sn += 1) {
				r.j = sn;
				var cn = v(r.encs, r.j), ln = w(cn);
				if (n[$++] = cn, j(ln, "stringtype")) {
					var un = n[--$];
					n[$++] = v(un, 0);
				}
				x(v(r.charvals_legacy, r.j), n[--$], r.i);
			}
		}
		r.charvals_legacy = r.charvals_legacy;
		var dn = v(r.charvals_legacy, 0);
		x(dn, r.code128_lka, v(dn, r.code128_swb)), x(dn, r.code128_lkc, v(dn, r.code128_swc)), r.seta_legacy = dn;
		var fn = v(r.charvals_legacy, 1);
		x(fn, r.code128_lka, v(fn, r.code128_swc)), x(fn, r.code128_lkc, v(fn, r.code128_swa)), r.setb_legacy = fn;
		var pn = v(r.charvals_legacy, 2);
		x(pn, r.code128_lka, v(pn, r.code128_swa)), x(pn, r.code128_lkc, v(pn, r.code128_swb)), r.setc_legacy = pn, r = e;
	}
	var e = r;
	r = Object.assign({}, r, ae.globals), r.dontdraw = !1, r.includetext = !1, r.text1font = "OCR-B", r.text1size = 10, r.text1xoffset = 0, r.textyoffset = -8, r.height = -1, r.width = 0, r.raw = !1, r.newencoder = !1, r.parse = !1, r.parsefnc = !1, r.suppressc = !1, r.unlatchextbeforec = !1, r.modunit = 1, n[$++] = null, K();
	var mn = n[--$];
	r.options = mn;
	var hn = n[--$];
	r.barcode = hn, r.barcode.length > 500 && (n[$++] = "bwipp.code128inputTooLong#9205", n[$++] = "The input data is too long", V()), r._render = !(r.dontdraw || r.bwipp_dontdraw), r.fncvals = /* @__PURE__ */ new Map([
		["parse", r.parse],
		["parsefnc", r.parsefnc],
		["FNC1", r.code128_fn1],
		["FNC2", r.code128_fn2],
		["FNC3", r.code128_fn3],
		["LNKA", r.code128_lka],
		["LNKC", r.code128_lkc]
	]), n[$++] = r.barcode, n[$++] = r.fncvals, J();
	var gn = n[--$];
	if (r.msg = gn, r.msglen = r.msg.length, r.encoding = "legacy", r.newencoder && (r.encoding = "new"), r.raw && (r.encoding = "raw"), j(r.encoding, "raw")) {
		for (r.cws = l(r.barcode.length), r.i = 0, r.j = 0; !(r.i >= r.barcode.length - 3 || v(r.barcode, r.i) != 94);) {
			var _n = S(r.barcode, r.i + 1, 3);
			n[$++] = _n, n[$++] = !1;
			for (var er = 0, tr = _n.length; er < tr; er++) {
				var nr = v(_n, er);
				(nr < 48 || nr > 57) && (n[$ - 1] = !0);
			}
			if (n[--$]) {
				$--;
				break;
			}
			var rr = n[--$];
			r.cw = g(rr), r.cw > 106 && (n[$++] = "bwipp.code128BadRawCodeword#9252", n[$++] = "Raw codewords must be 0 to 106", V()), x(r.cws, r.j, r.cw), r.i += 4, r.j += 1;
		}
		r.i != r.barcode.length && (n[$++] = "bwipp.code128BadRawFormat#9259", n[$++] = "Raw codewords must be formatted as ^NNN", V()), r.cws = S(r.cws, 0, r.j), r.text = "";
	} else {
		r.text = d(r.msglen);
		for (var ir = 0, ar = r.msglen - 1; ir <= ar; ir += 1) {
			r.i = ir;
			var or = v(r.msg, r.i), sr = r.text, cr = r.i;
			or < 0 && (or = 32), x(sr, cr, or);
		}
	}
	if (j(r.encoding, "legacy")) {
		r.seta = r.seta_legacy, r.setb = r.setb_legacy, r.setc = r.setc_legacy, n[$++] = 1e400;
		for (var lr = 0, ur = r.msglen; lr < ur; lr++) n[$++] = 0;
		n[$++] = 0, r.numSA = l(), n[$++] = 1e400;
		for (var dr = 0, fr = r.msglen; dr < fr; dr++) n[$++] = 0;
		n[$++] = 0, r.numEA = l();
		for (var pr = r.msglen - 1; pr >= 0; --pr) r.i = pr, v(r.msg, r.i) >= 0 && (v(r.msg, r.i) >= 128 ? x(r.numEA, r.i, v(r.numEA, r.i + 1) + 1) : x(r.numSA, r.i, v(r.numSA, r.i + 1) + 1));
		r.ea = !1, n[$++] = 1e400;
		for (var mr = 0, hr = r.msglen - 1; mr <= hr; mr += 1) {
			if (r.i = mr, r.c = v(r.msg, r.i), r.ea == r.c < 128 && r.c >= 0) {
				var gr = v(r.ea ? r.numSA : r.numEA, r.i);
				gr < (B(gr + r.i) == r.msglen ? 3 : 5) || (r.ea = !r.ea, n[$++] = r.code128_fn4), n[$++] = r.code128_fn4;
			}
			r.c >= 0 ? n[$++] = r.c & 127 : n[$++] = r.c;
		}
		A(l(O()));
		var _r = n[--$];
		r.msg = _r, $--, r.msglen = r.msg.length, n[$++] = 1e400;
		for (var ei = 0, ti = r.msglen + 1; ei < ti; ei++) n[$++] = 0;
		r.numsAtEven = l(), n[$++] = 1e400;
		for (var ni = 0, ri = r.msglen + 1; ni < ri; ni++) n[$++] = 0;
		r.numsAtOdd = l();
		for (var ii = r.msglen - 1; ii >= 0; --ii) r.i = ii, r.c = v(r.msg, r.i), r.c == r.code128_fn1 ? (x(r.numsAtEven, r.i, 2 + v(r.numsAtEven, r.i + 1)), x(r.numsAtOdd, r.i, 0)) : r.c >= 48 && r.c <= 57 ? (x(r.numsAtEven, r.i, 1 + v(r.numsAtOdd, r.i + 1)), x(r.numsAtOdd, r.i, 1 + v(r.numsAtEven, r.i + 1))) : (x(r.numsAtEven, r.i, 0), x(r.numsAtOdd, r.i, 0));
		r.numsscr = function() {
			var e = n[--$];
			n[$++] = v(r.numsAtEven, e);
		}, r.enca = function() {
			var e = n[--$];
			x(r.cws, r.j, v(r.seta, e)), r.j += 1;
		}, r.encb = function() {
			var e = n[--$];
			x(r.cws, r.j, v(r.setb, e)), r.j += 1;
		}, r.encc = function() {
			if (M(w(n[$ - 1]), "arraytype")) {
				var e = n[--$];
				n[$++] = v(r.setc, e);
			} else {
				k(n[--$]);
				var t = n[--$], i = n[--$];
				n[$++] = B(t - 48 + (i - 48) * 10);
			}
			var a = n[--$];
			x(r.cws, r.j, a), r.j += 1;
		}, r.anotb = function() {
			var e = n[--$];
			n[$++] = y(r.seta, e) && !y(r.setb, e);
		}, r.bnota = function() {
			var e = n[--$];
			n[$++] = y(r.setb, e) && !y(r.seta, e);
		}, n[$++] = 1e400;
		for (var ai = 0, oi = r.msg.length; ai < oi; ai++) n[$++] = 0;
		n[$++] = 9999, r.nextanotb = l(), n[$++] = 1e400;
		for (var si = 0, ci = r.msg.length; si < ci; si++) n[$++] = 0;
		n[$++] = 9999, r.nextbnota = l();
		for (var li = r.msg.length - 1; li >= 0; --li) r.i = li, n[$++] = v(r.msg, r.i), r.anotb(), n[--$] ? x(r.nextanotb, r.i, 0) : x(r.nextanotb, r.i, v(r.nextanotb, r.i + 1) + 1), n[$++] = v(r.msg, r.i), r.bnota(), n[--$] ? x(r.nextbnota, r.i, 0) : x(r.nextbnota, r.i, v(r.nextbnota, r.i + 1) + 1);
		r.abeforeb = function() {
			var e = n[--$];
			n[$++] = N(v(r.nextanotb, e), v(r.nextbnota, e));
		}, r.bbeforea = function() {
			var e = n[--$];
			n[$++] = N(v(r.nextbnota, e), v(r.nextanotb, e));
		}, r.cws = l(r.barcode.length * 2 + 3), r.j = 0, r.msglen > 0 ? (n[$++] = 0, r.numsscr()) : n[$++] = -1;
		var ui = n[--$];
		for (r.nums = ui;;) {
			if (r.msglen == 0) {
				n[$++] = r.code128_stb, r.enca(), r.cset = "setb";
				break;
			}
			if (r.msglen == 2 && r.nums == 2 || r.nums >= 4) {
				n[$++] = r.code128_stc, r.enca(), r.cset = "setc";
				break;
			}
			if (n[$++] = 0, r.abeforeb(), n[--$]) {
				n[$++] = r.code128_sta, r.enca(), r.cset = "seta";
				break;
			}
			n[$++] = r.code128_stb, r.enca(), r.cset = "setb";
			break;
		}
		for (r.i = 0; r.i != r.msglen;) {
			n[$++] = r.i, r.numsscr();
			var di = n[--$];
			for (r.nums = di;;) {
				if ((j(r.cset, "seta") || j(r.cset, "setb")) && r.nums >= 4 && v(r.msg, r.i) != r.code128_fn1 && (r.nums % 2 == 0 || (n[$++] = v(r.msg, r.i), j(r.cset, "seta") ? r.enca() : r.encb(), r.i += 1, n[$++] = r.i, r.numsscr(), n[--$] >= 4))) {
					n[$++] = r.code128_swc, j(r.cset, "seta") ? r.enca() : r.encb(), r.cset = "setc";
					break;
				}
				var fi = v(r.msg, r.i);
				n[$++] = j(r.cset, "setb"), n[$++] = fi, r.anotb();
				var pi = n[--$];
				if (n[--$] && pi) {
					if (r.i < r.msglen - 1 && (n[$++] = r.i + 1, r.bbeforea(), n[--$])) {
						n[$++] = r.code128_sft, r.encb(), n[$++] = v(r.msg, r.i), r.enca(), r.i += 1;
						break;
					}
					n[$++] = r.code128_swa, r.encb(), r.cset = "seta";
					break;
				}
				var mi = v(r.msg, r.i);
				n[$++] = j(r.cset, "seta"), n[$++] = mi, r.bnota();
				var hi = n[--$];
				if (n[--$] && hi) {
					if (r.i < r.msglen - 1 && (n[$++] = r.i + 1, r.abeforeb(), n[--$])) {
						n[$++] = r.code128_sft, r.enca(), n[$++] = v(r.msg, r.i), r.encb(), r.i += 1;
						break;
					}
					n[$++] = r.code128_swb, r.enca(), r.cset = "setb";
					break;
				}
				if (j(r.cset, "setc") && r.nums < 2 && (v(r.msg, r.i) > -1 || v(r.msg, r.i) == r.code128_fn4)) {
					if (n[$++] = r.i, r.abeforeb(), n[--$]) {
						n[$++] = r.code128_swa, r.encc(), r.cset = "seta";
						break;
					}
					n[$++] = r.code128_swb, r.encc(), r.cset = "setb";
					break;
				}
				if (j(r.cset, "seta")) {
					n[$++] = v(r.msg, r.i), r.enca(), r.i += 1;
					break;
				}
				if (j(r.cset, "setb")) {
					n[$++] = v(r.msg, r.i), r.encb(), r.i += 1;
					break;
				}
				j(r.cset, "setc") && (v(r.msg, r.i) <= -1 ? (n[$++] = v(r.msg, r.i), r.encc(), r.i += 1) : (n[$++] = S(r.msg, r.i, 2), r.encc(), r.i += 2));
				break;
			}
		}
		r.cws = S(r.cws, 0, r.j);
	}
	if (j(r.encoding, "new")) {
		r.seta = r.code128_seta_new, r.setb = r.code128_setb_new, r.setc = r.code128_setc_new, r.encode = l([
			function() {
				r.enc_a0();
			},
			function() {
				r.enc_b0();
			},
			function() {
				r.enc_c();
			},
			function() {
				r.enc_a1();
			},
			function() {
				r.enc_b1();
			},
			function() {
				r.enc_c();
			}
		]), r.can_a = function() {
			r.c >= 0 ? n[$++] = !0 : n[$++] = y(r.seta, r.c);
		}, r.can_b = function() {
			r.c >= 0 ? n[$++] = !0 : n[$++] = y(r.setb, r.c);
		}, r.can_c0 = function() {
			r.num_digits >= 2 ? n[$++] = !0 : n[$++] = y(r.setc, r.c);
		}, r.can_c1 = function() {
			r.num_digits >= 2 ? n[$++] = !0 : n[$++] = y(r.setc, r.c);
		}, r.suppressc && (r.can_c0 = function() {
			n[$++] = !1;
		}), (r.suppressc || r.unlatchextbeforec) && (r.can_c1 = function() {
			n[$++] = !1;
		}), r.out_a0 = function() {
			n[$++] = 1, r.c >= 0 && (r.c >= 128 && (n[$ - 1] += 1), (r.c & 127) >= 96 && (n[$ - 1] += 1));
		}, r.out_a1 = function() {
			n[$++] = 1, r.c >= 0 && (r.c < 128 && (n[$ - 1] += 1), (r.c & 127) >= 96 && (n[$ - 1] += 1));
		}, r.out_b0 = function() {
			n[$++] = 1, r.c >= 0 && (r.c >= 128 && (n[$ - 1] += 1), (r.c & 127) < 32 && (n[$ - 1] += 1));
		}, r.out_b1 = function() {
			n[$++] = 1, r.c >= 0 && (r.c < 128 && (n[$ - 1] += 1), (r.c & 127) < 32 && (n[$ - 1] += 1));
		}, r.map_ab = function() {
			n[$ - 1] < 32 ? n[$ - 1] += 64 : n[$ - 1] -= 32;
		}, r.enc_a0 = function() {
			if (n[$++] = 1e400, r.c < 0) n[$++] = v(r.seta, r.c);
			else {
				r.c >= 128 && (n[$++] = 101);
				var e = r.c & 127;
				if (n[$++] = e, e >= 96) {
					var t = n[--$];
					n[$++] = 98, n[$++] = t;
				}
				r.map_ab();
			}
			var i = l();
			n[$++] = i;
		}, r.enc_a1 = function() {
			if (n[$++] = 1e400, r.c < 0) n[$++] = v(r.seta, r.c);
			else {
				r.c < 128 && (n[$++] = 101);
				var e = r.c & 127;
				if (n[$++] = e, e >= 96) {
					var t = n[--$];
					n[$++] = 98, n[$++] = t;
				}
				r.map_ab();
			}
			var i = l();
			n[$++] = i;
		}, r.enc_b0 = function() {
			if (n[$++] = 1e400, r.c < 0) n[$++] = v(r.setb, r.c);
			else {
				r.c >= 128 && (n[$++] = 100);
				var e = r.c & 127;
				if (n[$++] = e, e < 32) {
					var t = n[--$];
					n[$++] = 98, n[$++] = t;
				}
				r.map_ab();
			}
			var i = l();
			n[$++] = i;
		}, r.enc_b1 = function() {
			if (n[$++] = 1e400, r.c < 0) n[$++] = v(r.setb, r.c);
			else {
				r.c < 128 && (n[$++] = 100);
				var e = r.c & 127;
				if (n[$++] = e, e < 32) {
					var t = n[--$];
					n[$++] = 98, n[$++] = t;
				}
				r.map_ab();
			}
			var i = l();
			n[$++] = i;
		}, r.enc_c = function() {
			n[$++] = 1e400, r.c < 0 ? n[$++] = v(r.setc, r.c) : n[$++] = B((v(r.msg, r.n) - 48) * 10 + (v(r.msg, r.n + 1) - 48));
			var e = l();
			n[$++] = e;
		}, r.get_best_prior_state = function() {
			var e = n[--$], t = v(r.bln_0, e), i = n[--$];
			r.len = B(i + t);
			var a = n[--$];
			r.o = a;
			var o = n[--$], s = v(r.bln_0, o), c = B(n[--$] + s);
			if (n[$++] = c, c < r.len) {
				var l = n[--$];
				r.len = l;
				var u = n[--$];
				r.o = u;
			} else $ -= 2;
			var d = n[--$], f = v(r.bln_0, d), p = B(n[--$] + f);
			if (n[$++] = p, p < r.len) {
				var m = n[--$];
				r.len = m;
				var h = n[--$];
				r.o = h;
			} else $ -= 2;
			var g = n[--$], _ = v(r.bln_0, g), y = B(n[--$] + _);
			if (n[$++] = y, y < r.len) {
				var b = n[--$];
				r.len = b;
				var x = n[--$];
				r.o = x;
			} else $ -= 2;
			var S = n[--$], C = v(r.bln_0, S), w = B(n[--$] + C);
			if (n[$++] = w, w < r.len) {
				var T = n[--$];
				r.len = T;
				var E = n[--$];
				r.o = E;
			} else $ -= 2;
			var D = n[--$], O = v(r.bln_0, D);
			if (B(n[--$] + O) < r.len) {
				var k = n[--$];
				r.o = k;
			} else $--;
			n[$++] = r.o;
		}, r.bln_0 = r.code128_start_length, r.bln_1 = r.code128_start_length, n[$++] = 1e400;
		for (var gi = 0; gi < 4; gi++) n[$++] = l([
			0,
			0,
			0,
			0,
			0,
			0
		]);
		r.bln = l(), r.bps_0 = r.code128_start_state, r.bps_1 = r.code128_start_state, n[$++] = 1e400;
		for (var _i = 0; _i < 4; _i++) n[$++] = l([
			0,
			0,
			0,
			0,
			0,
			0
		]);
		r.bps = l(), n[$++] = 1e400;
		for (var ea = 0, ta = r.msg.length; ea < ta; ea++) n[$++] = l([
			0,
			0,
			0,
			0,
			0,
			0
		]);
		r.path = l(), r.make_tables = function() {
			r.num_digits = 0;
			for (var e = 0, t = r.msg.length - 1; e <= t; e += 1) {
				r.n = e, r.c = v(r.msg, r.n);
				var i = r.c >= 48 && r.c < 58 ? r.num_digits + 1 : 0;
				r.num_digits = i, r.bln_2 = r.bln_1, r.bln_1 = r.bln_0, r.bln_0 = v(r.bln, r.n & 3), r.bps_2 = r.bps_1, r.bps_1 = r.bps_0, r.bps_0 = v(r.bps, r.n & 3);
				var a = r.num_digits >= 2 ? r.bps_2 : r.bps_1;
				r.bps_c = a;
				var o = r.num_digits >= 2 ? r.bln_2 : r.bln_1;
				if (r.bln_c = o, n[$++] = r.bln_0, n[$++] = 0, r.can_a(), n[--$]) {
					r.p = v(r.bps_1, 0), x(v(r.path, r.n), 0, r.p), n[$++] = B(v(r.bln_1, r.p) + v(r.code128_latch_length_a0, r.p)), r.out_a0();
					var s = n[--$], c = n[--$];
					n[$++] = B(c + s);
				} else n[$++] = r.code128_max_int;
				var l = n[--$], u = n[--$];
				if (x(n[--$], u, l), n[$++] = r.bln_0, n[$++] = 3, r.can_a(), n[--$]) {
					r.p = v(r.bps_1, 3), x(v(r.path, r.n), 3, r.p), n[$++] = B(v(r.bln_1, r.p) + v(r.code128_latch_length_a1, r.p)), r.out_a1();
					var d = n[--$], f = n[--$];
					n[$++] = B(f + d);
				} else n[$++] = r.code128_max_int;
				var p = n[--$], m = n[--$];
				if (x(n[--$], m, p), n[$++] = r.bln_0, n[$++] = 1, r.can_b(), n[--$]) {
					r.p = v(r.bps_1, 1), x(v(r.path, r.n), 1, r.p), n[$++] = B(v(r.bln_1, r.p) + v(r.code128_latch_length_b0, r.p)), r.out_b0();
					var h = n[--$], g = n[--$];
					n[$++] = B(g + h);
				} else n[$++] = r.code128_max_int;
				var _ = n[--$], y = n[--$];
				if (x(n[--$], y, _), n[$++] = r.bln_0, n[$++] = 4, r.can_b(), n[--$]) {
					r.p = v(r.bps_1, 4), x(v(r.path, r.n), 4, r.p), n[$++] = B(v(r.bln_1, r.p) + v(r.code128_latch_length_b1, r.p)), r.out_b1();
					var b = n[--$], S = n[--$];
					n[$++] = B(S + b);
				} else n[$++] = r.code128_max_int;
				var C = n[--$], w = n[--$];
				x(n[--$], w, C), n[$++] = r.bln_0, n[$++] = 2, r.can_c0(), n[--$] ? (r.p = v(r.bps_c, 2), x(v(r.path, r.n), 2, r.p), n[$++] = B(v(r.bln_c, r.p) + v(r.code128_latch_length_c0, r.p)) + 1) : n[$++] = r.code128_max_int;
				var T = n[--$], E = n[--$];
				x(n[--$], E, T), n[$++] = r.bln_0, n[$++] = 5, r.can_c1(), n[--$] ? (r.p = v(r.bps_c, 5), x(v(r.path, r.n), 5, r.p), n[$++] = B(v(r.bln_c, r.p) + v(r.code128_latch_length_c1, r.p)) + 1) : n[$++] = r.code128_max_int;
				var D = n[--$], O = n[--$];
				x(n[--$], O, D), n[$++] = r.bps_0, n[$++] = 0, k(r.code128_prioritized_latch_length_a0), r.get_best_prior_state();
				var A = n[--$], j = n[--$];
				x(n[--$], j, A), n[$++] = r.bps_0, n[$++] = 3, k(r.code128_prioritized_latch_length_a1), r.get_best_prior_state();
				var M = n[--$], N = n[--$];
				x(n[--$], N, M), n[$++] = r.bps_0, n[$++] = 1, k(r.code128_prioritized_latch_length_b0), r.get_best_prior_state();
				var P = n[--$], F = n[--$];
				x(n[--$], F, P), n[$++] = r.bps_0, n[$++] = 4, k(r.code128_prioritized_latch_length_b1), r.get_best_prior_state();
				var I = n[--$], L = n[--$];
				x(n[--$], L, I), n[$++] = r.bps_0, n[$++] = 2, k(r.code128_prioritized_latch_length_c0), r.get_best_prior_state();
				var R = n[--$], z = n[--$];
				x(n[--$], z, R), n[$++] = r.bps_0, n[$++] = 5, k(r.code128_prioritized_latch_length_c1), r.get_best_prior_state();
				var V = n[--$], H = n[--$];
				x(n[--$], H, V);
			}
		}, r.backtrack = function() {
			r.n = r.msg.length;
			for (var e = 0, t = r.code128_reverse_priority.length; e < t; e++) {
				var i = v(r.code128_reverse_priority, e), a = v(r.bln_0, i);
				n[$++] = i, n[$++] = a, n[$++] = a;
			}
			$--;
			var o = n[--$];
			r.len = o;
			var s = n[--$];
			r.state = s;
			for (var c = 0; c < 5; c++) if (N(n[--$], r.len)) {
				var u = n[--$];
				r.len = u;
				var d = n[--$];
				r.state = d;
			} else $ -= 2;
			for (n[$++] = l(r.len); !(r.n <= 0);) {
				r.prior_state = v(v(r.path, r.n - 1), r.state), n[$++] = 1e400, E(v(v(r.code128_latch_sequence, r.state), r.prior_state)), r.latch = l();
				var f = (r.state == 2 || r.state == 5) && v(r.msg, r.n - 1) >= 48 ? 2 : 1;
				r.n -= f, r.c = v(r.msg, r.n);
				var p = v(r.encode, r.state);
				if (n[$++] = "enc", p() === !0) break;
				var m = n[--$], h = n[--$];
				r[h] = m, r.len = B(r.len - r.latch.length - r.enc.length);
				var g = n[--$], _ = r.len, y = r.latch;
				C(g, _, y), C(g, B(_ + y.length), r.enc), r.state = r.prior_state, n[$++] = g;
			}
			x(n[$ - 1], 0, v(r.code128_start_code, r.state));
		}, r.make_tables(), r.backtrack();
		var na = n[--$];
		r.cws = na;
	}
	r.j = r.cws.length;
	var ra = l(r.j + 2);
	C(ra, 0, r.cws), r.cws = ra, r.csum = v(r.cws, 0);
	for (var ia = 1, aa = r.j - 1; ia <= aa; ia += 1) r.i = ia, r.csum = B(r.csum + v(r.cws, r.i) * r.i);
	r.csum %= 103, x(r.cws, r.j, r.csum), x(r.cws, r.j + 1, 106), y(r.options, "debugcws") && (n[$++] = "bwipp.debugcws#9686", n[$++] = r.cws, V()), r.sbs = d(r.cws.length * 6 + 1);
	for (var oa = 0, sa = r.cws.length - 1; oa <= sa; oa += 1) r.i = oa, C(r.sbs, r.i * 6, v(r.code128_encs, v(r.cws, r.i)));
	n[$++] = 1e400;
	for (var ca = r.sbs, la = 0, ua = ca.length; la < ua; la++) n[$++] = v(ca, la) - 48;
	r.sbs = l(), r.height == -1 && (r.height = 1), n[$++] = 1e400;
	for (var da = r.sbs, fa = [], pa = 0, ma = ~~((r.sbs.length + 1) / 2); pa < ma; pa++) fa[pa] = r.height;
	fa = l(fa);
	for (var ha = [], ga = 0, _a = ~~((r.sbs.length + 1) / 2); ga < _a; ga++) ha[ga] = 0;
	ha = l(ha);
	var eo = l([l([
		r.text,
		r.text1xoffset,
		r.text1yoffset,
		r.text1font,
		r.text1size
	])]);
	n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = da, n[$++] = "bhs", n[$++] = fa, n[$++] = "bbs", n[$++] = ha, n[$++] = "txt", n[$++] = eo, n[$++] = "text1xalign", n[$++] = "center", n[$++] = "opt", n[$++] = r.options;
	var to = u();
	n[$++] = to, r._render && Z(), r = e;
}
function oe() {
	if (!oe.globals) {
		var e = r;
		r = oe.globals = {}, r.code39_encs = l(/* @__PURE__ */ "1113313111.3113111131.1133111131.3133111111.1113311131.3113311111.1133311111.1113113131.3113113111.1133113111.3111131131.1131131131.3131131111.1111331131.3111331111.1131331111.1111133131.3111133111.1131133111.1111333111.3111111331.1131111331.3131111311.1111311331.3111311311.1131311311.1111113331.3111113311.1131113311.1111313311.3311111131.1331111131.3331111111.1311311131.3311311111.1331311111.1311113131.3311113111.1331113111.1313131111.1313111311.1311131311.1113131311.1311313111".split(".")), r.code39_barchars = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%", r.charvals = /* @__PURE__ */ new Map();
		for (var t = 0; t <= 42; t += 1) x(r.charvals, S(r.code39_barchars, t, 1), t);
		r.charvals = r.charvals, r = e;
	}
	var e = r;
	r = Object.assign({}, r, oe.globals), r.dontdraw = !1, r.includecheck = !1, r.validatecheck = !1, r.includetext = !1, r.includecheckintext = !1, r.hidestars = !1, r.text1font = "OCR-B", r.text1size = 10, r.textyoffset = -8, r.height = -1, r.width = 0, r.modunit = 1, n[$++] = null, K();
	var i = n[--$];
	r.options = i;
	var a = n[--$];
	r.barcode = a, r._render = !(r.dontdraw || r.bwipp_dontdraw), r.barcode.length == 0 && (n[$++] = "bwipp.code39emptyData#10245", n[$++] = "The data must not be empty", V()), r.barcode.length > 500 && (n[$++] = "bwipp.code39inputTooLong#10249", n[$++] = "The input data is too long", V());
	for (var o = 0, s = r.barcode.length - 1; o <= s; o += 1) y(r.charvals, S(r.barcode, o, 1)) || (n[$++] = "bwipp.code39badCharacter#10257", n[$++] = "Code 39 must contain only digits, capital letters, spaces and the symbols -.$/+%", V());
	var c = r.barcode.length;
	r.validatecheck && --c, r.barlen = c, r.checksum = 0;
	for (var f = 0, p = r.barlen - 1; f <= p; f += 1) r.checksum = B(v(r.charvals, S(r.barcode, f, 1)) + r.checksum);
	r.checksum %= 43, r.validatecheck && (v(r.barcode, r.barlen) != v(r.code39_barchars, r.checksum) && (n[$++] = "bwipp.code39badCheckDigit#10277", n[$++] = "Incorrect Code 39 check digit provided", V()), r.barcode = S(r.barcode, 0, r.barlen), r.includecheck = !0);
	var m = r.includecheck ? 3 : 2;
	r.sbs = d(B(r.barlen + m) * 10), C(r.sbs, 0, v(r.code39_encs, 43));
	for (var h = 0, g = r.barlen - 1; h <= g; h += 1) r.i = h, r.indx = v(r.charvals, S(r.barcode, r.i, 1)), C(r.sbs, r.i * 10 + 10, v(r.code39_encs, r.indx));
	r.includecheck ? (C(r.sbs, r.barlen * 10 + 10, v(r.code39_encs, r.checksum)), C(r.sbs, r.barlen * 10 + 20, v(r.code39_encs, 43))) : C(r.sbs, r.barlen * 10 + 10, v(r.code39_encs, 43));
	var _ = B((r.hidestars ? 0 : 2) + r.barlen);
	r.includecheck && r.includecheckintext && (_ += 1), r.slen = _, r.text = d(r.slen), r.tpos = 0, r.hidestars || (C(r.text, r.tpos, "*"), r.tpos += 1), C(r.text, r.tpos, r.barcode), r.tpos = B(r.tpos + r.barlen), r.includecheck && r.includecheckintext && (C(r.text, r.tpos, S(r.code39_barchars, r.checksum, 1)), r.tpos += 1), r.hidestars || C(r.text, r.tpos, "*"), n[$++] = 1e400;
	for (var b = r.sbs, w = 0, T = b.length; w < T; w++) n[$++] = v(b, w) - 48;
	r.sbs = l(), r.height == -1 && (r.height = 1), n[$++] = 1e400;
	for (var E = r.sbs, D = [], O = 0, k = ~~((r.sbs.length + 1) / 2); O < k; O++) D[O] = r.height;
	D = l(D);
	for (var A = [], j = 0, M = ~~((r.sbs.length + 1) / 2); j < M; j++) A[j] = 0;
	if (A = l(A), n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = E, n[$++] = "bhs", n[$++] = D, n[$++] = "bbs", n[$++] = A, r.includetext) {
		var N = l([l([
			r.text,
			0,
			0,
			r.text1font,
			r.text1size
		])]);
		n[$++] = "txt", n[$++] = N, n[$++] = "text1xalign", n[$++] = "center";
	}
	n[$++] = "opt", n[$++] = r.options;
	var P = u();
	n[$++] = P, r._render && Z(), r = e;
}
function se() {
	if (!se.globals) {
		var e = r;
		r = se.globals = {}, r.interleaved2of5_encs = l([
			"11221",
			"21112",
			"12112",
			"22111",
			"11212",
			"21211",
			"12211",
			"11122",
			"21121",
			"12121",
			"1111",
			"2111"
		]), r.interleaved2of5_barchars = "0123456789", r = e;
	}
	var e = r;
	r = Object.assign({}, r, se.globals), r.dontdraw = !1, r.includecheck = !1, r.includetext = !1, r.includecheckintext = !1, r.text1font = "OCR-B", r.text1size = 10, r.textyoffset = -8, r.height = -1, r.width = 0, r.modunit = 1, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	if (r.barcode = i, r.barcode.length > 500 && (n[$++] = "bwipp.interleaved2of5inputTooLong#11123", n[$++] = "The input data is too long", V()), r._render = !(r.dontdraw || r.bwipp_dontdraw), E(r.barcode, function() {
		var e = n[--$];
		(e < 48 || e > 57) && (n[$++] = "bwipp.interleaved2of5badCharacter#11136", n[$++] = "Interleaved 2 of 5 must contain only digits", V());
	}), r.barlen = r.barcode.length, (r.barlen % 2 == 0 && r.includecheck || r.barlen % 2 != 0 && !r.includecheck) && (r.pad = d(r.barlen + 1), x(r.pad, 0, 48), C(r.pad, 1, r.barcode), r.barcode = r.pad, r.barlen += 1), r.includecheck) {
		r.checksum = 0;
		for (var a = 0, o = r.barlen - 1; a <= o; a += 1) r.i = a, r.i % 2 == 0 ? r.checksum += (v(r.barcode, r.i) - 48) * 3 : r.checksum += v(r.barcode, r.i) - 48;
		r.checksum = (10 - r.checksum % 10) % 10, r.pad = d(r.barlen + 1), C(r.pad, 0, r.barcode), x(r.pad, r.barlen, r.checksum + 48), r.barcode = r.pad, r.barlen += 1;
	}
	r.sbs = d(r.barlen * 5 + 8), C(r.sbs, 0, v(r.interleaved2of5_encs, 10));
	for (var s = 0, c = r.barlen - 1; s <= c; s += 2) {
		r.i = s, T(r.interleaved2of5_barchars, S(r.barcode, r.i, 1)), $--;
		var f = n[--$];
		r.indx = f.length, $ -= 2, r.enca = v(r.interleaved2of5_encs, r.indx), T(r.interleaved2of5_barchars, S(r.barcode, r.i + 1, 1)), $--;
		var p = n[--$];
		r.indx = p.length, $ -= 2, r.encb = v(r.interleaved2of5_encs, r.indx), r.intl = d(r.enca.length * 2);
		for (var m = 0, h = r.enca.length - 1; m <= h; m += 1) r.j = m, r.achar = v(r.enca, r.j), r.bchar = v(r.encb, r.j), x(r.intl, r.j * 2, r.achar), x(r.intl, r.j * 2 + 1, r.bchar);
		C(r.sbs, r.i * 5 + 4, r.intl);
	}
	C(r.sbs, r.barlen * 5 + 4, v(r.interleaved2of5_encs, 11));
	var g = S(r.barcode, 0, r.includecheck && !r.includecheckintext ? r.barlen - 1 : r.barlen);
	r.text = g, n[$++] = 1e400;
	for (var _ = r.sbs, y = 0, b = _.length; y < b; y++) n[$++] = v(_, y) - 48;
	r.sbs = l(), r.height == -1 && (r.height = 1), n[$++] = 1e400;
	for (var w = r.sbs, D = [], O = 0, k = ~~((r.sbs.length + 1) / 2); O < k; O++) D[O] = r.height;
	D = l(D);
	for (var A = [], j = 0, M = ~~((r.sbs.length + 1) / 2); j < M; j++) A[j] = 0;
	if (A = l(A), n[$++] = "ren", n[$++] = "renlinear", n[$++] = "sbs", n[$++] = w, n[$++] = "bhs", n[$++] = D, n[$++] = "bbs", n[$++] = A, r.includetext) {
		var N = l([l([
			r.text,
			0,
			0,
			r.text1font,
			r.text1size
		])]);
		n[$++] = "txt", n[$++] = N, n[$++] = "text1xalign", n[$++] = "center";
	}
	n[$++] = "barratio", n[$++] = 2, n[$++] = "spaceratio", n[$++] = 2, n[$++] = "opt", n[$++] = r.options;
	var P = u();
	n[$++] = P, r._render && Z(), r = e;
}
function ce() {
	var e = r;
	r = Object.assign({}, r, ce.globals), r.dontdraw = !1, r.includetext = !1, r.includecheckintext = !0, r.text1font = "OCR-B", r.text1size = 10, r.text1xoffset = 0, r.text1yoffset = -3.5, r.height = -1, r.width = 0, r.modunit = 1, r.showborder = !0, r.borderwidth = 4, r.borderleft = 10, r.borderright = 10, r.bordertop = -.55, r.borderbottom = -.55, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), r.text = r.barcode;
	var a = r.barcode;
	n[$++] = d(a.length), n[$++] = 0, E(a, function() {
		if (n[$ - 1] != 32) {
			var e = n[--$], t = n[--$];
			x(n[$ - 1], t, e), n[$++] = t + 1;
		} else $--;
	});
	var o = n[--$], s = n[--$];
	r.barcode = S(s, 0, o), r.hasspace = r.text.length != r.barcode.length, r.barcode.length != 13 && r.barcode.length != 14 && (n[$++] = "bwipp.itf14badLength#11342", n[$++] = "ITF-14 must be 13 or 14 digits", V());
	for (var c = r.barcode, u = 0, f = c.length; u < f; u++) {
		var p = v(c, u);
		(p < 48 || p > 57) && (n[$++] = "bwipp.itf14badCharacter#11346", n[$++] = "ITF-14 must contain only digits", V());
	}
	r.checksum = 0;
	for (var m = 0; m <= 12; m += 1) {
		r.i = m;
		var h = v(r.barcode, r.i), g = r.checksum, _ = h - 48;
		r.i % 2 == 0 && (_ *= 3), r.checksum = B(g + _);
	}
	if (r.checksum = (10 - r.checksum % 10) % 10, r.barcode.length == 14) v(r.barcode, 13) != r.checksum + 48 && (n[$++] = "bwipp.itf14badCheckDigit#11361", n[$++] = "Incorrect ITF-14 check digit provided", V());
	else {
		var y = d(14);
		C(y, 0, r.barcode), x(y, 13, r.checksum + 48), r.barcode = y;
		var b = r.hasspace ? 2 : 1, w = d(r.text.length + b);
		C(w, w.length - 2, " "), x(w, w.length - 1, r.checksum + 48), C(w, 0, r.text), r.text = w;
	}
	r.height == -1 && (r.propspec && r.hnom != -1 || (r.height = .5)), x(r.options, "showborder", r.showborder), x(r.options, "borderwidth", r.borderwidth), x(r.options, "borderleft", r.borderleft), x(r.options, "borderright", r.borderright), x(r.options, "bordertop", r.bordertop), x(r.options, "borderbottom", r.borderbottom), x(r.options, "height", r.height), x(r.options, "text1yoffset", r.text1yoffset), r.bwipp_dontdraw = !0, n[$++] = r.barcode, n[$++] = r.options, se();
	var T = n[--$];
	r.args = T, x(r.args, "txt", l([l([
		r.text,
		r.text1xoffset,
		r.text1yoffset,
		r.text1font,
		r.text1size
	])])), x(r.args, "text1xalign", "center"), x(r.args, "opt", r.options), n[$++] = r.args, r._render && Z(), r = e;
}
function le() {
	if (!le.globals) {
		var e = r;
		r = le.globals = {}, r.pharmacode2_base3sub = l([
			3,
			1,
			2
		]), r.pharmacode2_base3map = l([
			2,
			0,
			1
		]), r.pharmacode2_htmult = l([
			1,
			1,
			2
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, le.globals), r.dontdraw = !1, r.includetext = !1, r.height = -1, r.width = 0, r.modunit = 1, n[$++] = null, K();
	var t = n[--$];
	r.options = t;
	var i = n[--$];
	r.barcode = i, r._render = !(r.dontdraw || r.bwipp_dontdraw), (r.barcode.length < 1 || r.barcode.length > 8) && (n[$++] = "bwipp.pharmacode2BadLength#14329", n[$++] = "Two-track Pharmacode must be 1 to 6 digits", V()), E(r.barcode, function() {
		var e = n[--$];
		(e < 48 || e > 57) && (n[$++] = "bwipp.pharmacode2badCharacter#14333", n[$++] = "Two-track Pharmacode must contain only digits", V());
	});
	var a = g(r.barcode);
	(a < 4 || a > 64570080) && (n[$++] = "bwipp.pharmacode2badValue#14337", n[$++] = "Two-track Pharmacode value must be between 4 and 64570080", V()), r.height == -1 && (r.height = 4), r.txt = l(r.barcode.length);
	for (var o = 0, s = r.barcode.length - 1; o <= s; o += 1) r.i = o, x(r.txt, r.i, l([
		S(r.barcode, r.i, 1),
		0,
		0,
		"",
		0
	]));
	for (r.encstr = d(16), r.sbs = l(32), r.bar = 1 / 25.4 * r.height, r.spc = 1 / 25.4 * 72, r.i = 15, r.val = g(r.barcode); r.val != 0;) {
		var c = r.val % 3;
		r.val = ~~(B(r.val - v(r.pharmacode2_base3sub, c)) / 3), x(r.encstr, r.i, v(r.pharmacode2_base3map, c)), --r.i;
	}
	r.encstr = S(r.encstr, r.i + 1, 15 - r.i), r.bhs = l(r.encstr.length), r.bbs = l(r.encstr.length);
	for (var f = 0, p = r.encstr.length - 1; f <= p; f += 1) {
		r.i = f;
		var m = v(r.encstr, r.i);
		x(r.bhs, r.i, r.bar * v(r.pharmacode2_htmult, m)), x(r.bbs, r.i, v(l([
			0,
			r.bar,
			0
		]), m));
	}
	n[$++] = 1e400;
	for (var h = r.bhs, _ = r.bbs, y = [], b = 0, C = r.encstr.length * 2; b < C; b++) y[b] = r.spc;
	y = l(y), n[$++] = "ren", n[$++] = "renlinear", n[$++] = "bhs", n[$++] = h, n[$++] = "bbs", n[$++] = _, n[$++] = "sbs", n[$++] = y, n[$++] = "txt", n[$++] = r.txt, n[$++] = "text1xalign", n[$++] = "center", n[$++] = "text1yoffset", n[$++] = -4, n[$++] = "opt", n[$++] = r.options;
	var w = u();
	n[$++] = w, r._render && Z(), r = e;
}
function ue() {
	if (!ue.globals) {
		var e = r;
		r = ue.globals = {}, r.datamatrix_metrics = l([
			l([
				10,
				10,
				1,
				1,
				5,
				1,
				0
			]),
			l([
				12,
				12,
				1,
				1,
				7,
				1,
				0
			]),
			l([
				14,
				14,
				1,
				1,
				10,
				1,
				0
			]),
			l([
				16,
				16,
				1,
				1,
				12,
				1,
				0
			]),
			l([
				18,
				18,
				1,
				1,
				14,
				1,
				0
			]),
			l([
				20,
				20,
				1,
				1,
				18,
				1,
				0
			]),
			l([
				22,
				22,
				1,
				1,
				20,
				1,
				0
			]),
			l([
				24,
				24,
				1,
				1,
				24,
				1,
				0
			]),
			l([
				26,
				26,
				1,
				1,
				28,
				1,
				0
			]),
			l([
				32,
				32,
				2,
				2,
				36,
				1,
				0
			]),
			l([
				36,
				36,
				2,
				2,
				42,
				1,
				0
			]),
			l([
				40,
				40,
				2,
				2,
				48,
				1,
				0
			]),
			l([
				44,
				44,
				2,
				2,
				56,
				1,
				0
			]),
			l([
				48,
				48,
				2,
				2,
				68,
				1,
				0
			]),
			l([
				52,
				52,
				2,
				2,
				84,
				2,
				0
			]),
			l([
				64,
				64,
				4,
				4,
				112,
				2,
				0
			]),
			l([
				72,
				72,
				4,
				4,
				144,
				4,
				0
			]),
			l([
				80,
				80,
				4,
				4,
				192,
				4,
				0
			]),
			l([
				88,
				88,
				4,
				4,
				224,
				4,
				0
			]),
			l([
				96,
				96,
				4,
				4,
				272,
				4,
				0
			]),
			l([
				104,
				104,
				4,
				4,
				336,
				6,
				0
			]),
			l([
				120,
				120,
				6,
				6,
				408,
				6,
				0
			]),
			l([
				132,
				132,
				6,
				6,
				496,
				8,
				0
			]),
			l([
				144,
				144,
				6,
				6,
				620,
				10,
				0
			]),
			l([
				8,
				18,
				1,
				1,
				7,
				1,
				0
			]),
			l([
				8,
				32,
				1,
				2,
				11,
				1,
				0
			]),
			l([
				8,
				48,
				1,
				2,
				15,
				1,
				1
			]),
			l([
				8,
				64,
				1,
				4,
				18,
				1,
				1
			]),
			l([
				8,
				80,
				1,
				4,
				22,
				1,
				1
			]),
			l([
				8,
				96,
				1,
				4,
				28,
				1,
				1
			]),
			l([
				8,
				120,
				1,
				6,
				32,
				1,
				1
			]),
			l([
				8,
				144,
				1,
				6,
				36,
				1,
				1
			]),
			l([
				12,
				26,
				1,
				1,
				14,
				1,
				0
			]),
			l([
				12,
				36,
				1,
				2,
				18,
				1,
				0
			]),
			l([
				12,
				64,
				1,
				4,
				27,
				1,
				1
			]),
			l([
				12,
				88,
				1,
				4,
				36,
				1,
				1
			]),
			l([
				16,
				36,
				1,
				2,
				24,
				1,
				0
			]),
			l([
				16,
				48,
				1,
				2,
				28,
				1,
				0
			]),
			l([
				16,
				64,
				1,
				4,
				36,
				1,
				1
			]),
			l([
				20,
				36,
				1,
				2,
				28,
				1,
				1
			]),
			l([
				20,
				44,
				1,
				2,
				34,
				1,
				1
			]),
			l([
				20,
				64,
				1,
				4,
				42,
				1,
				1
			]),
			l([
				22,
				48,
				1,
				2,
				38,
				1,
				1
			]),
			l([
				24,
				48,
				1,
				2,
				41,
				1,
				1
			]),
			l([
				24,
				64,
				1,
				4,
				46,
				1,
				1
			]),
			l([
				26,
				40,
				1,
				2,
				38,
				1,
				1
			]),
			l([
				26,
				48,
				1,
				2,
				42,
				1,
				1
			]),
			l([
				26,
				64,
				1,
				4,
				50,
				1,
				1
			])
		]), r.datamatrix_fnc1 = -1, r.datamatrix_prog = -2, r.datamatrix_m05 = -3, r.datamatrix_m06 = -4, r.datamatrix_lC = -5, r.datamatrix_lB = -6, r.datamatrix_lX = -7, r.datamatrix_lT = -8, r.datamatrix_lE = -9, r.datamatrix_unl = -10, r.datamatrix_sapp = -11, r.datamatrix_usft = -12, r.datamatrix_sft1 = -13, r.datamatrix_sft2 = -14, r.datamatrix_sft3 = -15, r.datamatrix_eci = -16, r.datamatrix_pad = -17, r.datamatrix_unlcw = 254, r.datamatrix_A = 0, r.datamatrix_C = 1, r.datamatrix_T = 2, r.datamatrix_X = 3, r.datamatrix_E = 4, r.datamatrix_B = 5, r.datamatrix_encfuncs = l([
			"encA",
			"encCTX",
			"encCTX",
			"encCTX",
			"encE",
			"encB"
		]);
		var t = l([
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t - 2, n[$++] = e - 2;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t - 2, n[$++] = e - 1;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t - 1, n[$++] = e - 2;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t - 1, n[$++] = e - 1;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t - 1, n[$++] = e;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t, n[$++] = e - 2;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t, n[$++] = e - 1;
			},
			function() {
				var e = n[$ - 1], t = n[$ - 2];
				n[$++] = t, n[$++] = e;
			}
		]);
		r.datamatrix_dmn = t;
		var i = l([
			function() {
				n[$++] = r.mrows - 1, n[$++] = 0;
			},
			function() {
				n[$++] = r.mrows - 1, n[$++] = 1;
			},
			function() {
				n[$++] = r.mrows - 1, n[$++] = 2;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 2;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 1, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 2, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 3, n[$++] = r.mcols - 1;
			}
		]);
		r.datamatrix_dmc1 = i;
		var a = l([
			function() {
				n[$++] = r.mrows - 3, n[$++] = 0;
			},
			function() {
				n[$++] = r.mrows - 2, n[$++] = 0;
			},
			function() {
				n[$++] = r.mrows - 1, n[$++] = 0;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 4;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 3;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 2;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 1, n[$++] = r.mcols - 1;
			}
		]);
		r.datamatrix_dmc2 = a;
		var c = l([
			function() {
				n[$++] = r.mrows - 3, n[$++] = 0;
			},
			function() {
				n[$++] = r.mrows - 2, n[$++] = 0;
			},
			function() {
				n[$++] = r.mrows - 1, n[$++] = 0;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 2;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 1, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 2, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 3, n[$++] = r.mcols - 1;
			}
		]);
		r.datamatrix_dmc3 = c;
		var p = l([
			function() {
				n[$++] = r.mrows - 1, n[$++] = 0;
			},
			function() {
				n[$++] = r.mrows - 1, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 3;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 2;
			},
			function() {
				n[$++] = 0, n[$++] = r.mcols - 1;
			},
			function() {
				n[$++] = 1, n[$++] = r.mcols - 3;
			},
			function() {
				n[$++] = 1, n[$++] = r.mcols - 2;
			},
			function() {
				n[$++] = 1, n[$++] = r.mcols - 1;
			}
		]);
		r.datamatrix_dmc4 = p, n[$++] = 1e400;
		for (var h = 0; h <= 128; h += 1) n[$++] = h, n[$++] = h + 1;
		n[$++] = r.datamatrix_pad, n[$++] = 129;
		for (var b = 0; b <= 99; b += 1) {
			var w = _(d(2), b, 10), D = m(d(2), "00");
			C(D, 2 - w.length, w), n[$++] = D, n[$++] = b + 130;
		}
		var P = l([
			r.datamatrix_lC,
			r.datamatrix_lB,
			r.datamatrix_fnc1,
			r.datamatrix_sapp,
			r.datamatrix_prog,
			r.datamatrix_usft,
			r.datamatrix_m05,
			r.datamatrix_m06,
			r.datamatrix_lX,
			r.datamatrix_lT,
			r.datamatrix_lE,
			r.datamatrix_eci
		]);
		n[$++] = 229;
		for (var F = 0, I = P.length; F < I; F++) {
			var z = v(P, F), H = n[--$] + 1;
			n[$++] = z, n[$++] = H, n[$++] = H;
		}
		$--, r.Avals = u(), n[$++] = 1e400;
		for (var U = r.Avals, W = U.size, G = U.keys(), Y = 0; Y < W; Y++) {
			var X = G.next().value, te = U.get(X);
			n[$++] = X, n[$++] = 1e400, n[$++] = te;
			var ne = l();
			n[$++] = ne;
		}
		r.Avals = u(), n[$++] = 1e400, n[$++] = r.datamatrix_sft1, n[$++] = 0, n[$++] = r.datamatrix_sft2, n[$++] = 1, n[$++] = r.datamatrix_sft3, n[$++] = 2, n[$++] = 32, n[$++] = 3;
		for (var re = 48; re <= 57; re += 1) n[$++] = re, n[$++] = re - 44;
		for (var ie = 65; ie <= 90; ie += 1) n[$++] = ie, n[$++] = ie - 51;
		var ae = u();
		r.CNvals = ae, n[$++] = 1e400;
		for (var oe = 0; oe <= 31; oe += 1) n[$++] = oe, n[$++] = oe;
		var se = u();
		r.C1vals = se, n[$++] = 1e400;
		for (var ce = 33; ce <= 47; ce += 1) n[$++] = ce, n[$++] = ce - 33;
		for (var le = 58; le <= 64; le += 1) n[$++] = le, n[$++] = le - 43;
		for (var de = 91; de <= 95; de += 1) n[$++] = de, n[$++] = de - 69;
		n[$++] = r.datamatrix_fnc1, n[$++] = 27, n[$++] = r.datamatrix_usft, n[$++] = 30;
		var fe = u();
		r.C2vals = fe, n[$++] = 1e400;
		for (var pe = 96; pe <= 127; pe += 1) n[$++] = pe, n[$++] = pe - 96;
		var Z = u();
		r.C3vals = Z, n[$++] = 1e400;
		for (var he = r.CNvals, ge = he.size, _e = he.keys(), et = 0; et < ge; et++) {
			var tt = _e.next().value, nt = he.get(tt);
			n[$++] = tt, n[$++] = 1e400, n[$++] = nt;
			var rt = l();
			n[$++] = rt;
		}
		for (var it = r.C1vals, at = it.size, Q = it.keys(), ot = 0; ot < at; ot++) {
			var st = Q.next().value, ct = it.get(st);
			n[$++] = st;
			var lt = v(r.CNvals, r.datamatrix_sft1);
			n[$++] = 1e400, n[$++] = lt, n[$++] = ct;
			var ut = l();
			n[$++] = ut;
		}
		for (var dt = r.C2vals, ft = dt.size, pt = dt.keys(), mt = 0; mt < ft; mt++) {
			var ht = pt.next().value, gt = dt.get(ht);
			n[$++] = ht;
			var _t = v(r.CNvals, r.datamatrix_sft2);
			n[$++] = 1e400, n[$++] = _t, n[$++] = gt;
			var en = l();
			n[$++] = en;
		}
		for (var tn = r.C3vals, nn = tn.size, rn = tn.keys(), an = 0; an < nn; an++) {
			var on = rn.next().value, sn = tn.get(on);
			n[$++] = on;
			var cn = v(r.CNvals, r.datamatrix_sft3);
			n[$++] = 1e400, n[$++] = cn, n[$++] = sn;
			var ln = l();
			n[$++] = ln;
		}
		r.Cvals = u(), n[$++] = 1e400, n[$++] = r.datamatrix_sft1, n[$++] = 0, n[$++] = r.datamatrix_sft2, n[$++] = 1, n[$++] = r.datamatrix_sft3, n[$++] = 2, n[$++] = 32, n[$++] = 3;
		for (var un = 48; un <= 57; un += 1) n[$++] = un, n[$++] = un - 44;
		for (var dn = 97; dn <= 122; dn += 1) n[$++] = dn, n[$++] = dn - 83;
		var fn = u();
		r.TNvals = fn, n[$++] = 1e400;
		for (var pn = 0; pn <= 31; pn += 1) n[$++] = pn, n[$++] = pn;
		var mn = u();
		r.T1vals = mn, n[$++] = 1e400;
		for (var hn = 33; hn <= 47; hn += 1) n[$++] = hn, n[$++] = hn - 33;
		for (var gn = 58; gn <= 64; gn += 1) n[$++] = gn, n[$++] = gn - 43;
		for (var _n = 91; _n <= 95; _n += 1) n[$++] = _n, n[$++] = _n - 69;
		n[$++] = r.datamatrix_fnc1, n[$++] = 27, n[$++] = r.datamatrix_usft, n[$++] = 30;
		var er = u();
		r.T2vals = er, n[$++] = 1e400, n[$++] = 96, n[$++] = 0;
		for (var tr = 65; tr <= 90; tr += 1) n[$++] = tr, n[$++] = tr - 64;
		for (var nr = 123; nr <= 127; nr += 1) n[$++] = nr, n[$++] = nr - 96;
		var rr = u();
		r.T3vals = rr, n[$++] = 1e400;
		for (var ir = r.TNvals, ar = ir.size, or = ir.keys(), sr = 0; sr < ar; sr++) {
			var cr = or.next().value, lr = ir.get(cr);
			n[$++] = cr, n[$++] = 1e400, n[$++] = lr;
			var ur = l();
			n[$++] = ur;
		}
		for (var dr = r.T1vals, fr = dr.size, pr = dr.keys(), mr = 0; mr < fr; mr++) {
			var hr = pr.next().value, gr = dr.get(hr);
			n[$++] = hr;
			var _r = v(r.TNvals, r.datamatrix_sft1);
			n[$++] = 1e400, n[$++] = _r, n[$++] = gr;
			var ei = l();
			n[$++] = ei;
		}
		for (var ti = r.T2vals, ni = ti.size, ri = ti.keys(), ii = 0; ii < ni; ii++) {
			var ai = ri.next().value, oi = ti.get(ai);
			n[$++] = ai;
			var si = v(r.TNvals, r.datamatrix_sft2);
			n[$++] = 1e400, n[$++] = si, n[$++] = oi;
			var ci = l();
			n[$++] = ci;
		}
		for (var li = r.T3vals, ui = li.size, di = li.keys(), fi = 0; fi < ui; fi++) {
			var pi = di.next().value, mi = li.get(pi);
			n[$++] = pi;
			var hi = v(r.TNvals, r.datamatrix_sft3);
			n[$++] = 1e400, n[$++] = hi, n[$++] = mi;
			var gi = l();
			n[$++] = gi;
		}
		r.Tvals = u();
		for (var _i = 128; _i <= 255; _i += 1) {
			r.i = _i;
			var ea = r.Avals, ta = r.i;
			n[$++] = 1e400, k(v(r.Avals, r.datamatrix_usft)), k(v(r.Avals, r.i - 128)), x(ea, ta, l());
			var na = r.Cvals, ra = r.i;
			n[$++] = 1e400, k(v(r.Cvals, r.datamatrix_usft)), k(v(r.Cvals, r.i - 128)), x(na, ra, l());
			var ia = r.Tvals, aa = r.i;
			n[$++] = 1e400, k(v(r.Tvals, r.datamatrix_usft)), k(v(r.Tvals, r.i - 128)), x(ia, aa, l());
		}
		r.Avals = r.Avals, r.Cvals = r.Cvals, r.Tvals = r.Tvals, n[$++] = 1e400, n[$++] = 13, n[$++] = 0, n[$++] = 42, n[$++] = 1, n[$++] = 62, n[$++] = 2, n[$++] = 32, n[$++] = 3;
		for (var oa = 48; oa <= 57; oa += 1) n[$++] = oa, n[$++] = oa - 44;
		for (var sa = 65; sa <= 90; sa += 1) n[$++] = sa, n[$++] = sa - 51;
		var ca = u();
		r.Xvals = ca, n[$++] = 1e400;
		for (var la = r.Xvals, ua = la.size, da = la.keys(), fa = 0; fa < ua; fa++) {
			var pa = da.next().value, ma = la.get(pa);
			n[$++] = pa, n[$++] = 1e400, n[$++] = ma;
			var ha = l();
			n[$++] = ha;
		}
		var ga = u();
		r.Xvals = ga, n[$++] = 1e400;
		for (var _a = 64; _a <= 94; _a += 1) n[$++] = _a, n[$++] = _a - 64;
		n[$++] = r.datamatrix_unl, n[$++] = 31;
		for (var eo = 32; eo <= 63; eo += 1) n[$++] = eo, n[$++] = eo;
		var to = u();
		r.Evals = to, n[$++] = 1e400;
		for (var no = r.Evals, ro = no.size, io = no.keys(), ao = 0; ao < ro; ao++) {
			var oo = io.next().value, so = no.get(oo);
			n[$++] = oo, n[$++] = 1e400, n[$++] = so;
			var co = l();
			n[$++] = co;
		}
		var lo = u();
		r.Evals = lo, n[$++] = 1e400;
		for (var uo = 0; uo <= 255; uo += 1) n[$++] = uo, n[$++] = uo;
		var fo = u();
		r.Bvals = fo, n[$++] = 1e400;
		for (var po = r.Bvals, mo = po.size, ho = po.keys(), go = 0; go < mo; go++) {
			var _o = ho.next().value, es = po.get(_o);
			n[$++] = _o, n[$++] = 1e400, n[$++] = es;
			var ts = l();
			n[$++] = ts;
		}
		var ns = u();
		r.Bvals = ns, r.encvals = l([
			r.Avals,
			r.Cvals,
			r.Tvals,
			r.Xvals,
			r.Evals,
			r.Bvals
		]), n[$++] = 1e400, n[$++] = 1;
		for (var rs = 0; rs < 255; rs++) {
			var is = n[$ - 1] * 2;
			if (n[$++] = is, is >= 256) {
				var as = n[--$];
				n[$++] = as ^ 301;
			}
		}
		var os = l();
		r.rsalog = os, r.rslog = l(256);
		for (var ss = 1; ss <= 255; ss += 1) x(r.rslog, v(r.rsalog, ss), ss);
		r.rslog = r.rslog, r.datamatrix_rsprod = function() {
			if (n[$ - 1] != 0) {
				if (n[$ - 2] != 0) {
					var e = n[--$], t = v(r.rslog, e), i = n[--$];
					n[$++] = v(r.rsalog, B(t + v(r.rslog, i)) % 255);
				} else $ -= 2, n[$++] = 0;
			} else $ -= 2, n[$++] = 0;
		}, r.datamatrix_gencoeffs = function() {
			n[$++] = 1e400, n[$++] = 1;
			for (var e = 0, t = r.k; e < t; e++) n[$++] = 0;
			r.coeffs = l();
			for (var i = 1, a = r.k; i <= a; i += 1) {
				var o = r.coeffs;
				x(o, i, v(o, i - 1)), n[$++] = v(r.rsalog, i);
				for (var s = i - 1; s >= 1; --s) {
					var c = r.coeffs, u = v(c, s), d = n[$ - 1];
					n[$++] = c, n[$++] = s, n[$++] = u, n[$++] = d, r.datamatrix_rsprod();
					var f = n[--$], p = n[--$], m = v(r.coeffs, p - 1);
					x(n[--$], p, R(f, m));
				}
				var h = r.coeffs, g = v(h, 0), _ = n[$ - 1];
				n[$++] = h, n[$++] = 0, n[$++] = g, n[$++] = _, r.datamatrix_rsprod();
				var y = n[--$], b = n[--$];
				x(n[--$], b, y), $--;
			}
			n[$++] = S(r.coeffs, 0, r.coeffs.length - 1);
		}, r.datamatrix_coeffscachemax = 25, r.datamatrix_coeffscachelimit = 766, n[$++] = r.datamatrix_coeffscachemax, n[$++] = r.datamatrix_coeffscachelimit, q();
		var cs = n[--$];
		r.datamatrix_coeffscache = cs, r.datamatrix_coeffscachefetch = function() {
			var e = n[--$];
			r.k = e;
			var t = v(r.datamatrix_coeffscache, "fetch");
			if (n[$++] = r.k, n[$++] = function() {
				r.datamatrix_gencoeffs();
			}, n[$++] = function() {
				var e = n[--$];
				n[$++] = e.length;
			}, t() === !0) return !0;
		}, r = e;
	}
	var e = r;
	r = Object.assign({}, r, ue.globals), r.dontdraw = !1, r.columns = 0, r.rows = 0, r.format = "unset", r.version = "unset", r.parse = !1, r.parsefnc = !1, r.c40headerlength = -1, r.raw = !1, r.dmre = !1, n[$++] = null, K();
	var ls = n[--$];
	r.options = ls;
	var us = n[--$];
	if (r.barcode = us, r._render = !(r.dontdraw || r.bwipp_dontdraw), r.modunit = 2, r.barcode.length == 0 && (n[$++] = "bwipp.datamatrixEmptyData#25284", n[$++] = "The data must not be empty", V()), r.barcode.length > 15e3 && (n[$++] = "bwipp.datamatrixInputTooLong#25288", n[$++] = "The input data is too long", V()), M(r.version, "unset") && (r.rows != 0 || r.columns != 0) && (n[$++] = "bwipp.datamatrixVersionRowsCols#25292", n[$++] = "rows and columns must not be given if version is specified", V()), M(r.version, "unset")) {
		if (T(r.version, "x"), n[--$]) {
			var ds = n[--$];
			n[$ - 1] = ds;
			var fs = n[$ - 1], ps = n[$ - 2], ms = l(2);
			n[$++] = ps, n[$++] = fs, A(ms), E(n[--$], function() {
				var e = n[$ - 1], t = !0;
				e.length == 0 && (t = !1);
				var r = n[--$];
				n[$++] = t, E(r, function() {
					var e = n[--$];
					(e < 48 || e > 57) && (n[$ - 1] = !1);
				}), n[--$] || ($ -= 2, n[$++] = "bwipp.datamatrixVersionBadRowOrColumn#25308", n[$++] = "version must be formatted as RxC", V());
			});
			var hs = n[--$];
			r.rows = g(hs);
			var gs = n[--$];
			r.columns = g(gs);
			var _s = r.rows == r.columns ? "square" : "rectangle";
			r.format = _s;
		} else n[$ - 1] = "bwipp.datamatrixVersionFormat#25315", n[$++] = "version must be formatted as RxC", V();
	} else if (j(r.format, "unset")) {
		var ec = r.dmre ? "rectangle" : "square";
		r.format = ec;
	}
	M(r.format, "square") && M(r.format, "rectangle") && (n[$++] = "bwipp.datamatrixInvalidFormat#25324", n[$++] = "The format must be either square or rectangle", V()), r.urows = r.rows, r.ucols = r.columns, n[$++] = 1e400;
	for (var tc = 0, nc = r.datamatrix_metrics.length; tc < nc; tc++) r.m = v(r.datamatrix_metrics, tc), r.rows = v(r.m, 0), r.cols = v(r.m, 1), r.regh = v(r.m, 2), r.regv = v(r.m, 3), r.rscw = v(r.m, 4), r.rsbl = v(r.m, 5), r.doly = v(r.m, 6), r.mrows = B(r.rows - 2 * r.regh), r.mcols = B(r.cols - 2 * r.regv), r.ncws = B(~~(r.mrows * r.mcols / 8) - r.rscw), r.okay = !0, r.urows != 0 && r.urows != r.rows && (r.okay = !1), r.ucols != 0 && r.ucols != r.cols && (r.okay = !1), j(r.format, "square") && M(r.rows, r.cols) && (r.okay = !1), j(r.format, "rectangle") && j(r.rows, r.cols) && (r.okay = !1), !r.dmre && r.doly == 1 && (r.okay = !1), r.okay && (n[$++] = r.ncws);
	A(l(O()));
	var rc = n[--$];
	r.fullcws = rc, n[$ - 1] = 1e400;
	for (var ic = 0; ic < 1558; ic++) n[$++] = 1e4;
	r.numremcws = l(), E(r.fullcws, function() {
		var e = n[--$];
		x(r.numremcws, e - 1, 1);
	});
	for (var ac = 1556; ac >= 0; --ac) r.i = ac, v(r.numremcws, r.i) != 1 && x(r.numremcws, r.i, v(r.numremcws, r.i + 1) + 1);
	if (r.getnumremcws = function() {
		n[$ - 1] >= r.numremcws.length && (n[$ - 1] = "bwipp.datamatrixTooMuchData#25367", n[$++] = "The input data exceeds the symbol capacity", V());
		var e = n[--$];
		n[$++] = v(r.numremcws, e);
	}, r.raw) {
		for (r.cws = l(r.barcode.length), r.i = 0, r.j = 0; !(r.i >= r.barcode.length - 3 || v(r.barcode, r.i) != 94);) {
			var oc = S(r.barcode, r.i + 1, 3);
			n[$++] = oc, n[$++] = !1;
			for (var sc = 0, cc = oc.length; sc < cc; sc++) {
				var lc = v(oc, sc);
				(lc < 48 || lc > 57) && (n[$ - 1] = !0);
			}
			if (n[--$]) {
				$--;
				break;
			}
			var uc = n[--$];
			r.cw = g(uc), r.cw > 255 && (n[$++] = "bwipp.datamatrixBadRawCodeword#25384", n[$++] = "Raw codewords must be 0 to 255", V()), x(r.cws, r.j, r.cw), r.i += 4, r.j += 1;
		}
		r.i != r.barcode.length && (n[$++] = "bwipp.datamatrixBadRawFormat#25391", n[$++] = "Raw codewords must be formatted as ^NNN", V()), r.cws = S(r.cws, 0, r.j);
	} else {
		r.fncvals = /* @__PURE__ */ new Map([
			["parse", r.parse],
			["parsefnc", r.parsefnc],
			["eci", !0],
			["FNC1", r.datamatrix_fnc1],
			["PROG", r.datamatrix_prog]
		]), n[$++] = r.barcode, n[$++] = r.fncvals, J();
		var dc = n[--$];
		if (r.msg = dc, r.msglen = r.msg.length, r.msglen >= 9) {
			k(S(r.msg, 0, 7));
			var fc = n[--$];
			$--;
			var pc = fc == 29, mc = n[--$], hc = n[--$], gc = n[--$], _c = n[--$], el = n[--$];
			if (pc && mc == 48 && hc == 30 && gc == 62 && _c == 41 && el == 91) {
				k(S(r.msg, r.msglen - 2, 2));
				var tl = n[--$], nl = n[--$];
				if (tl == 4 && nl == 30) {
					if (v(r.msg, 5) == 53) {
						n[$++] = 1e400;
						var rl = S(r.msg, 7, r.msg.length - 9);
						n[$++] = r.datamatrix_m05, k(rl), r.msg = l();
					} else if (v(r.msg, 5) == 54) {
						n[$++] = 1e400;
						var il = S(r.msg, 7, r.msg.length - 9);
						n[$++] = r.datamatrix_m06, k(il), r.msg = l();
					}
				}
			}
		}
		r.msglen = r.msg.length, r.msglen > 3116 && (n[$++] = "bwipp.datamatrixInputTooLong#25437", n[$++] = "The input data is too long", V()), r.c40headerlength > r.msglen && (r.c40headerlength = r.msglen), n[$++] = 1e400;
		for (var al = 0, ol = r.msglen; al < ol; al++) n[$++] = 0;
		n[$++] = 0, r.numD = l(), n[$++] = 1e400;
		for (var sl = 0, cl = r.msglen; sl < cl; sl++) n[$++] = 0;
		n[$++] = 9999, r.nextXterm = l(), n[$++] = 1e400;
		for (var ll = 0, ul = r.msglen; ll < ul; ll++) n[$++] = 0;
		n[$++] = 9999, r.nextNonX = l(), n[$++] = 1e400;
		for (var dl = 0, fl = r.msglen; dl < fl; dl++) n[$++] = !1;
		n[$++] = !1, r.isECI = l();
		for (var pl = r.msglen - 1; pl >= 0; --pl) r.i = pl, r.barchar = v(r.msg, r.i), r.barchar >= 48 && r.barchar <= 57 && x(r.numD, r.i, v(r.numD, r.i + 1) + 1), r.barchar == 13 || r.barchar == 42 || r.barchar == 62 ? x(r.nextXterm, r.i, 0) : x(r.nextXterm, r.i, v(r.nextXterm, r.i + 1) + 1), y(r.Xvals, r.barchar) ? x(r.nextNonX, r.i, v(r.nextNonX, r.i + 1) + 1) : x(r.nextNonX, r.i, 0), x(r.isECI, r.i, r.barchar <= -1e6);
		n[$++] = 1e400;
		for (var ml = r.nextXterm, hl = 0, gl = ml.length; hl < gl; hl++) {
			var _l = v(ml, hl);
			n[$++] = _l, _l > 1e4 && (n[$ - 1] = 1e4);
		}
		r.nextXterm = l(), n[$++] = 1e400;
		for (var eu = r.nextNonX, tu = 0, nu = eu.length; tu < nu; tu++) {
			var ru = v(eu, tu);
			n[$++] = ru, ru > 1e4 && (n[$ - 1] = 1e4);
		}
		for (r.nextNonX = l(), r.isD = function() {
			n[$++] = r.char >= 48 && r.char <= 57;
		}, r.isC = function() {
			n[$++] = y(r.CNvals, r.char);
		}, r.isT = function() {
			n[$++] = y(r.TNvals, r.char);
		}, r.isX = function() {
			n[$++] = y(r.Xvals, r.char);
		}, r.isE = function() {
			n[$++] = y(r.Evals, r.char);
		}, r.isEA = function() {
			n[$++] = r.char > 127;
		}, r.isFN = function() {
			n[$++] = r.char < 0;
		}, r.XtermFirst = function() {
			var e = n[--$];
			n[$++] = N(v(r.nextXterm, e), v(r.nextNonX, e));
		}, r.lookup = function() {
			r.ac = 1, r.cc = 2, r.tc = 2, r.xc = 2, r.ec = 2, r.bc = 2.25, r.mode == r.datamatrix_A && (r.ac = 0, r.cc = 1, r.tc = 1, r.xc = 1, r.ec = 1, r.bc = 1.25), r.mode == r.datamatrix_C && (r.cc = 0), r.mode == r.datamatrix_T && (r.tc = 0), r.mode == r.datamatrix_X && (r.xc = 0), r.mode == r.datamatrix_E && (r.ec = 0), r.mode == r.datamatrix_B && (r.bc = 0);
			for (var e = 0; e < 1; e++) {
				if (v(r.isECI, r.i)) {
					n[$++] = r.datamatrix_A;
					break;
				}
				if (r.i < r.c40headerlength) {
					n[$++] = r.datamatrix_C;
					break;
				}
				for (r.isfnc1 = v(r.msg, r.i) == r.datamatrix_fnc1, r.k = 0;;) {
					if (r.i + r.k == r.msglen) {
						for (var t = l([
							"ac",
							"cc",
							"tc",
							"xc",
							"ec",
							"bc"
						]), i = 0, a = t.length; i < a; i++) {
							var s = v(t, i), c = r[s];
							r[s] = o(c);
						}
						for (var u = l([
							r.cc,
							r.tc,
							r.xc,
							r.ec,
							r.bc
						]), d = !0, f = 0, p = u.length; f < p; f++) {
							var m = v(u, f);
							d &&= r.ac <= m;
						}
						if (d) {
							n[$++] = r.datamatrix_A;
							break;
						}
						for (var h = l([
							r.ac,
							r.cc,
							r.tc,
							r.xc,
							r.ec
						]), g = !0, _ = 0, y = h.length; _ < y; _++) {
							var b = v(h, _);
							g &&= r.bc < b;
						}
						if (g) {
							r.isfnc1 ? n[$++] = r.datamatrix_A : n[$++] = r.datamatrix_B;
							break;
						}
						for (var x = l([
							r.ac,
							r.cc,
							r.tc,
							r.xc,
							r.bc
						]), S = !0, C = 0, w = x.length; C < w; C++) {
							var T = v(x, C);
							S &&= r.ec < T;
						}
						if (S) {
							n[$++] = r.datamatrix_E;
							break;
						}
						for (var E = l([
							r.ac,
							r.cc,
							r.xc,
							r.ec,
							r.bc
						]), D = !0, O = 0, k = E.length; O < k; O++) {
							var A = v(E, O);
							D &&= r.tc < A;
						}
						if (D) {
							n[$++] = r.datamatrix_T;
							break;
						}
						for (var j = l([
							r.ac,
							r.cc,
							r.tc,
							r.ec,
							r.bc
						]), M = !0, N = 0, P = j.length; N < P; N++) {
							var F = v(j, N);
							M &&= r.xc < F;
						}
						if (M) {
							n[$++] = r.datamatrix_X;
							break;
						}
						n[$++] = r.datamatrix_C;
						break;
					}
					if (r.char = v(r.msg, r.i + r.k), n[$++] = "ac", n[$++] = r.ac, r.isD(), n[--$]) {
						var I = n[--$];
						n[$++] = B(I + .5);
					} else if (r.isEA(), n[--$]) {
						var L = n[--$];
						n[$++] = o(L) + 2;
					} else {
						var R = n[--$];
						n[$++] = o(R) + 1;
					}
					var z = n[--$], V = n[--$];
					if (r[V] = z, n[$++] = "cc", n[$++] = r.cc, r.isC(), n[--$]) {
						var H = n[--$];
						n[$++] = B(H + .6666667);
					} else if (r.isEA(), n[--$]) {
						var U = n[--$];
						n[$++] = B(U + 2.6666667);
					} else {
						var W = n[--$];
						n[$++] = B(W + 1.3333334);
					}
					var G = n[--$], K = n[--$];
					if (r[K] = G, n[$++] = "tc", n[$++] = r.tc, r.isT(), n[--$]) {
						var q = n[--$];
						n[$++] = B(q + .6666667);
					} else if (r.isEA(), n[--$]) {
						var J = n[--$];
						n[$++] = B(J + 2.6666667);
					} else {
						var ee = n[--$];
						n[$++] = B(ee + 1.3333334);
					}
					var Y = n[--$], X = n[--$];
					if (r[X] = Y, n[$++] = "xc", n[$++] = r.xc, r.isX(), n[--$]) {
						var te = n[--$];
						n[$++] = B(te + .6666667);
					} else if (r.isEA(), n[--$]) {
						var ne = n[--$];
						n[$++] = B(ne + 4.3333334);
					} else {
						var re = n[--$];
						n[$++] = B(re + 3.3333334);
					}
					var ie = n[--$], ae = n[--$];
					if (r[ae] = ie, n[$++] = "ec", n[$++] = r.ec, r.isE(), n[--$]) {
						var oe = n[--$];
						n[$++] = B(oe + .75);
					} else if (r.isEA(), n[--$]) {
						var se = n[--$];
						n[$++] = B(se + 4.25);
					} else {
						var ce = n[--$];
						n[$++] = B(ce + 3.25);
					}
					var le = n[--$], ue = n[--$];
					r[ue] = le, n[$++] = "bc", n[$++] = r.bc, r.isFN(), n[--$] ? n[$ - 1] += 4 : n[$ - 1] += 1;
					var de = n[--$], fe = n[--$];
					if (r[fe] = de, r.k >= 4) {
						for (var pe = l([
							r.cc,
							r.tc,
							r.xc,
							r.ec,
							r.bc
						]), Z = !0, me = 0, he = pe.length; me < he; me++) {
							var ge = v(pe, me);
							Z &&= r.ac + 1 <= ge;
						}
						if (Z) {
							n[$++] = r.datamatrix_A;
							break;
						}
						if (r.bc + 1 <= r.ac) {
							r.isfnc1 ? n[$++] = r.datamatrix_A : n[$++] = r.datamatrix_B;
							break;
						}
						for (var _e = l([
							r.cc,
							r.tc,
							r.xc,
							r.ec
						]), et = !0, tt = 0, nt = _e.length; tt < nt; tt++) {
							var rt = v(_e, tt);
							et &&= r.bc + 1 < rt;
						}
						if (et) {
							r.isfnc1 ? n[$++] = r.datamatrix_A : n[$++] = r.datamatrix_B;
							break;
						}
						for (var it = l([
							r.ac,
							r.cc,
							r.tc,
							r.xc,
							r.bc
						]), at = !0, Q = 0, ot = it.length; Q < ot; Q++) {
							var st = v(it, Q);
							at &&= r.ec + 1 < st;
						}
						if (at) {
							n[$++] = r.datamatrix_E;
							break;
						}
						for (var ct = l([
							r.ac,
							r.cc,
							r.xc,
							r.ec,
							r.bc
						]), lt = !0, ut = 0, dt = ct.length; ut < dt; ut++) {
							var ft = v(ct, ut);
							lt &&= r.tc + 1 < ft;
						}
						if (lt) {
							n[$++] = r.datamatrix_T;
							break;
						}
						for (var pt = l([
							r.ac,
							r.cc,
							r.tc,
							r.ec,
							r.bc
						]), mt = !0, ht = 0, gt = pt.length; ht < gt; ht++) {
							var _t = v(pt, ht);
							mt &&= r.xc + 1 < _t;
						}
						if (mt) {
							n[$++] = r.datamatrix_X;
							break;
						}
						for (var en = l([
							r.ac,
							r.tc,
							r.ec,
							r.bc
						]), tn = !0, nn = 0, rn = en.length; nn < rn; nn++) {
							var an = v(en, nn);
							tn &&= r.cc + 1 < an;
						}
						if (tn) {
							if (r.cc < r.xc) {
								n[$++] = r.datamatrix_C;
								break;
							}
							if (r.cc == r.xc) {
								n[$++] = r.i + r.k + 1, r.XtermFirst(), n[--$] ? n[$++] = r.datamatrix_X : n[$++] = r.datamatrix_C;
								break;
							}
						}
					}
					r.k += 1;
				}
			}
		}, r.addtocws = function() {
			n[$ - 1].length + r.j > r.cws.length && (n[$ - 1] = "bwipp.datamatrixTooMuchData#25534", n[$++] = "The input data exceeds the symbol capacity", V());
			var e = n[--$];
			C(r.cws, r.j, e), r.j = e.length + r.j;
		}, r.ECItocws = function() {
			var e = -n[--$] - 1e6;
			if (n[$++] = e, e <= 126) {
				var t = n[--$], r = l(1);
				n[$++] = t + 1, A(r);
			} else if (n[$ - 1] <= 16382) {
				var i = n[--$] - 127, a = l(2);
				n[$++] = ~~(i / 254) + 128, n[$++] = i % 254 + 1, A(a);
			} else {
				var o = n[--$] - 16383, s = l(3);
				n[$++] = ~~(o / 64516) + 192, n[$++] = ~~(o / 254) % 254 + 1, n[$++] = o % 254 + 1, A(s);
			}
		}, r.encA = function() {
			for (var e = 0; e < 1; e++) {
				if (v(r.isECI, r.i)) {
					n[$++] = v(r.Avals, r.datamatrix_eci), r.addtocws(), n[$++] = v(r.msg, r.i), r.ECItocws(), r.addtocws(), r.i += 1;
					break;
				}
				if (r.i >= r.c40headerlength && v(r.numD, r.i) >= 2) {
					var t = d(2);
					x(t, 0, v(r.msg, r.i)), x(t, 1, v(r.msg, r.i + 1)), n[$++] = v(r.Avals, t), r.addtocws(), r.i += 2;
					break;
				}
				n[$++] = "newmode", r.lookup();
				var i = n[--$], a = n[--$];
				if (r[a] = i, r.newmode != r.mode) {
					n[$++] = v(r.Avals, v(l([
						-1,
						r.datamatrix_lC,
						r.datamatrix_lT,
						r.datamatrix_lX,
						r.datamatrix_lE,
						r.datamatrix_lB
					]), r.newmode)), r.addtocws(), r.mode = r.newmode;
					break;
				}
				n[$++] = v(r.Avals, v(r.msg, r.i)), r.addtocws(), r.i += 1;
				break;
			}
		}, r.CTXvalstocws = function() {
			var e = n[--$];
			r.in = e, n[$++] = 1e400;
			for (var t = 0, i = r.in.length - 1; t <= i; t += 3) {
				for (var a = S(r.in, t, 3), o = 0, s = 0, c = a.length; s < c; s++) {
					var u = v(a, s);
					o = B(o + u) * 40;
				}
				var d = ~~(o / 40) + 1;
				n[$++] = ~~(d / 256), n[$++] = d % 256;
			}
			A(l(O()));
			var f = n[--$];
			n[$ - 1] = f;
		}, r.encCTX = function() {
			for (r.p = 0, r.ctxvals = l(2500), r.done = !1; r.i != r.msglen && y(v(r.encvals, r.mode), v(r.msg, r.i));) {
				if (r.p % 3 == 0) {
					if (r.p > 0) {
						n[$++] = "newmode", r.lookup();
						var e = n[--$], t = n[--$];
						if (r[t] = e, M(r.newmode, r.mode)) {
							n[$++] = S(r.ctxvals, 0, r.p), r.CTXvalstocws(), r.addtocws(), n[$++] = l([r.datamatrix_unlcw]), r.addtocws(), r.newmode != r.datamatrix_A && (n[$++] = v(r.Avals, v(l([
								-1,
								r.datamatrix_lC,
								r.datamatrix_lT,
								r.datamatrix_lX,
								r.datamatrix_lE,
								r.datamatrix_lB
							]), r.newmode)), r.addtocws()), r.mode = r.newmode, r.done = !0;
							break;
						}
					}
					if (r.msglen - r.i <= 3) {
						n[$++] = r.j + ~~(r.p / 3) * 2, r.getnumremcws();
						var i = n[--$];
						r.remcws = i, n[$++] = 1e400;
						for (var a = S(r.msg, r.i, r.msglen - r.i), o = 0, s = a.length; o < s; o++) {
							var c = v(a, o), u = y(v(r.encvals, r.mode), c);
							n[$++] = c, u ? k(v(v(r.encvals, r.mode), n[--$])) : (n[$ - 1] = -1, n[$++] = -1, n[$++] = -1, n[$++] = -1);
						}
						if (r.remvals = l(), r.remcws == 2 && r.remvals.length == 3) {
							n[$++] = 1e400, k(S(r.ctxvals, 0, r.p)), k(r.remvals);
							var f = l();
							n[$++] = f, r.CTXvalstocws(), r.addtocws(), r.mode = r.datamatrix_A, r.i = r.msglen, r.done = !0;
							break;
						}
						if (r.remcws == 2 && r.remvals.length == 2 && r.mode != r.datamatrix_X) {
							n[$++] = 1e400, k(S(r.ctxvals, 0, r.p)), k(r.remvals), k(v(v(r.encvals, r.mode), r.datamatrix_sft1));
							var p = l();
							n[$++] = p, r.CTXvalstocws(), r.addtocws(), r.mode = r.datamatrix_A, r.i = r.msglen, r.done = !0;
							break;
						}
						if (r.remcws == 2 && r.remvals.length == 1) {
							n[$++] = S(r.ctxvals, 0, r.p), r.CTXvalstocws(), r.addtocws(), n[$++] = l([r.datamatrix_unlcw]), r.addtocws(), n[$++] = v(r.Avals, v(r.msg, r.i)), r.addtocws(), r.mode = r.datamatrix_A, r.i = r.msglen, r.done = !0;
							break;
						}
						if (r.remcws == 1 && r.remvals.length == 1) {
							n[$++] = S(r.ctxvals, 0, r.p), r.CTXvalstocws(), r.addtocws(), n[$++] = v(r.Avals, v(r.msg, r.i)), r.addtocws(), r.mode = r.datamatrix_A, r.i = r.msglen, r.done = !0;
							break;
						}
					}
				}
				var m = v(v(r.encvals, r.mode), v(r.msg, r.i));
				n[$++] = m, m.length + r.p > r.ctxvals.length && (n[$ - 1] = "bwipp.datamatrixTooMuchData#25674", n[$++] = "The input data exceeds the symbol capacity", V());
				var h = n[--$];
				C(r.ctxvals, r.p, h), r.p = h.length + r.p, r.i += 1;
			}
			if (!r.done) {
				for (; r.p % 3 != 0;) --r.i, r.p -= v(v(r.encvals, r.mode), v(r.msg, r.i)).length;
				n[$++] = 1e400, k(S(r.ctxvals, 0, r.p));
				var g = l();
				if (n[$++] = g, r.CTXvalstocws(), r.addtocws(), n[$++] = l([r.datamatrix_unlcw]), r.addtocws(), r.mode = r.datamatrix_A, r.c40headerlength = -1, r.i != r.msglen && !v(r.isECI, r.i)) {
					if (v(r.numD, r.i) >= 2) {
						var _ = d(2);
						x(_, 0, v(r.msg, r.i)), x(_, 1, v(r.msg, r.i + 1)), n[$++] = v(r.Avals, _), r.addtocws(), r.i += 2;
					} else n[$++] = v(r.Avals, v(r.msg, r.i)), r.addtocws(), r.i += 1;
				}
			}
		}, r.Evalstocws = function() {
			var e = n[--$];
			r.in = e, r.inlen = r.in.length, r.outlen = o(r.in.length / 4 * 3), n[$++] = 1e400, k(r.in), n[$++] = 0, n[$++] = 0, n[$++] = 0, r.in = l(), n[$++] = 1e400;
			for (var t = 0, i = r.inlen - 1; t <= i; t += 4) {
				for (var a = S(r.in, t, 4), c = 0, u = 0, d = a.length; u < d; u++) {
					var f = v(a, u);
					c = L(c, f) * 64;
				}
				var p = s(c / 64);
				n[$++] = s(p / 65536) & 255, n[$++] = s(p / 256) & 255, n[$++] = p & 255;
			}
			A(l(O()));
			var m = n[--$];
			n[$ - 1] = S(m, 0, r.outlen);
		}, r.encE = function() {
			for (r.p = 0, r.edifactvals = l(2100); r.i != r.msglen && y(r.Evals, v(r.msg, r.i));) {
				if (r.p >= r.edifactvals.length && (n[$++] = "bwipp.datamatrixTooMuchData#25737", n[$++] = "The input data exceeds the symbol capacity", V()), r.p % 4 == 0) {
					if (r.msglen - r.i <= 2) {
						n[$++] = r.j + ~~(r.p / 4) * 3, r.getnumremcws();
						var e = n[--$];
						r.remcws = e, n[$++] = 1e400;
						for (var t = S(r.msg, r.i, r.msglen - r.i), i = 0, a = t.length; i < a; i++) k(v(r.Avals, v(t, i)));
						if (r.remvals = l(), (r.remcws == 1 || r.remcws == 2) && r.remvals.length <= r.remcws) {
							n[$++] = S(r.edifactvals, 0, r.p), r.Evalstocws(), r.addtocws(), n[$++] = r.remvals, r.addtocws(), r.mode = r.datamatrix_A, r.i = r.msglen;
							break;
						}
					}
					if (r.lookup(), n[--$] != r.mode) break;
				}
				var o = v(r.Evals, v(r.msg, r.i));
				C(r.edifactvals, r.p, o), r.p = o.length + r.p, r.i += 1;
			}
			if (r.mode != r.datamatrix_A) {
				n[$++] = r.j + ~~(r.p / 4) * 3 - 1, r.getnumremcws();
				var s = n[--$];
				if (r.remcws = s - 1, r.p % 4 != 0 || r.i != r.msglen || r.remcws >= 3) {
					var c = v(r.Evals, r.datamatrix_unl);
					C(r.edifactvals, r.p, c), r.p = c.length + r.p;
				}
				if (n[$++] = S(r.edifactvals, 0, r.p), r.Evalstocws(), r.addtocws(), r.mode = r.datamatrix_A, r.c40headerlength = -1, r.i != r.msglen && !v(r.isECI, r.i)) {
					if (v(r.numD, r.i) >= 2) {
						var u = d(2);
						x(u, 0, v(r.msg, r.i)), x(u, 1, v(r.msg, r.i + 1)), n[$++] = v(r.Avals, u), r.addtocws(), r.i += 2;
					} else n[$++] = v(r.Avals, v(r.msg, r.i)), r.addtocws(), r.i += 1;
				}
			}
		}, r.encB = function() {
			for (r.p = 0, r.bvals = l(1558); !(r.i == r.msglen || (r.lookup(), n[--$] != r.mode));) r.p >= r.bvals.length && (n[$++] = "bwipp.datamatrixTooMuchData#25796", n[$++] = "The input data exceeds the symbol capacity", V()), x(r.bvals, r.p, v(r.msg, r.i)), r.p += 1, r.i += 1;
			n[$++] = r.j + r.p, r.getnumremcws();
			var e = n[--$];
			r.remcws = e - 1, n[$++] = 1e400, r.remcws == 0 && r.i == r.msglen ? n[$++] = 0 : r.p < 250 ? n[$++] = r.p : (n[$++] = ~~(r.p / 250) + 249, n[$++] = r.p % 250), k(S(r.bvals, 0, r.p)), r.bvals = l();
			for (var t = 0, i = r.bvals.length - 1; t <= i; t += 1) {
				r.p = t;
				var a = B((r.j + r.p + 1) * 149 % 255 + 1 + v(r.bvals, r.p));
				a >= 256 && (a -= 256), x(r.bvals, r.p, a);
			}
			n[$++] = r.bvals, r.addtocws(), r.mode = r.datamatrix_A;
		}, r.cws = l(1558), r.mode = r.datamatrix_A, r.i = 0, r.j = 0, v(r.msg, 0) == r.datamatrix_fnc1 && (n[$++] = v(r.Avals, r.datamatrix_fnc1), r.addtocws(), r.i = 1, r.c40headerlength > 0 && (r.c40headerlength += 1)); !(r.i >= r.msglen || (0, r[v(r.datamatrix_encfuncs, r.mode)])() === !0););
		r.cws = S(r.cws, 0, r.j);
	}
	r.datlen = r.cws.length, n[$++] = r.j - 1, r.getnumremcws();
	var iu = n[--$];
	if (r.remcws = iu - 1, r.remcws > 0) {
		n[$++] = 1e400, k(r.cws);
		for (var au = 0, ou = r.remcws; au < ou; au++) n[$++] = 129;
		r.cws = l();
		for (var su = r.datlen + 1, cu = B(r.datlen + r.remcws) - 1; su <= cu; su += 1) {
			r.i = su;
			var lu = (r.i + 1) * 149 % 253 + 1 + 129;
			lu > 254 && (lu -= 254), x(r.cws, r.i, lu);
		}
	}
	y(r.options, "debugcws") && (n[$++] = "bwipp.debugcws#25858", n[$++] = r.cws, V());
	for (var uu = 0, du = r.datamatrix_metrics.length; uu < du && (r.m = v(r.datamatrix_metrics, uu), r.rows = v(r.m, 0), r.cols = v(r.m, 1), r.regh = v(r.m, 2), r.regv = v(r.m, 3), r.rscw = v(r.m, 4), r.rsbl = v(r.m, 5), r.doly = v(r.m, 6), r.mrows = B(r.rows - 2 * r.regh), r.mcols = B(r.cols - 2 * r.regv), r.rrows = ~~(r.mrows / r.regh), r.rcols = ~~(r.mcols / r.regv), r.ncws = B(~~(r.mrows * r.mcols / 8) - r.rscw), r.okay = !0, r.cws.length != r.ncws && (r.okay = !1), r.urows != 0 && r.urows != r.rows && (r.okay = !1), r.ucols != 0 && r.ucols != r.cols && (r.okay = !1), j(r.format, "square") && M(r.rows, r.cols) && (r.okay = !1), j(r.format, "rectangle") && j(r.rows, r.cols) && (r.okay = !1), !r.dmre && r.doly == 1 && (r.okay = !1), !r.okay); uu++);
	r.okay || (n[$++] = "bwipp.datamatrixNoValidSymbol#25890", n[$++] = "Maximum length exceeded or invalid size", V()), n[$++] = "coeffs", n[$++] = ~~(r.rscw / r.rsbl), r.datamatrix_coeffscachefetch();
	var fu = n[--$], pu = n[--$];
	r[pu] = fu, r.ecbs = l(r.rsbl), r.ecpb = ~~(r.rscw / r.rsbl);
	for (var mu = 0, hu = r.rsbl - 1; mu <= hu; mu += 1) {
		r.blk = mu, r.cws.length == 1558 ? r.blk <= 7 ? r.cwbsize = 156 : r.cwbsize = 155 : r.cwbsize = ~~(r.cws.length / r.rsbl), r.lfsr = l(r.ecpb);
		var gu = r.cwbsize, _u = r.coeffs, ed = r.ecpb, td = r.lfsr;
		n[$++] = r.ecbs, n[$++] = r.blk, n[$++] = function() {
			var e = n[--$];
			n[$++] = v(r.cws, B(e * r.rsbl + r.blk));
		}, n[$++] = gu, n[$++] = _u, n[$++] = ed, n[$++] = td, n[$++] = r.datamatrix_rsprod, ee();
		var nd = n[--$];
		x(n[--$], nd, r.lfsr);
	}
	if (r.ncws == 1558 && (n[$++] = 1e400, k(S(r.ecbs, 8, 2)), k(S(r.ecbs, 0, 8)), r.ecbs = l()), y(r.options, "debugecc")) {
		n[$++] = "bwipp.debugecc#25934", n[$++] = 1e400;
		for (var rd = r.ecbs, id = 0, ad = rd.length; id < ad; id++) k(v(rd, id));
		var od = l();
		n[$++] = od, V();
	}
	var sd = l(B(r.cws.length + r.rscw));
	C(sd, 0, r.cws), r.cws = sd;
	for (var cd = 0, ld = r.rscw - 1; cd <= ld; cd += 1) r.i = cd, x(r.cws, B(r.ncws + r.i), v(v(r.ecbs, r.i % r.rsbl), ~~(r.i / r.rsbl)));
	r.module = function() {
		f(4, -1);
		var e = m(d(8), "00000000");
		n[$++] = e, n[$++] = e;
		var t = _(d(8), n[$ - 3], 2), i = n[$ - 1];
		n[$ - 3] = n[$ - 2], $ -= 2, C(i, 8 - t.length, t);
		for (var a = 7; a >= 0; --a) {
			var o = n[--$];
			n[$++] = v(o, a) - 48, n[$++] = o;
		}
		$--, f(11, -3), E(n[--$], function() {
			if ((0, n[--$])() === !0) return !0;
			if (n[$ - 2] < 0) {
				var e = n[--$], t = n[--$];
				n[$++] = B(t + r.mrows), n[$++] = B(e + (4 - (r.mrows + 4) % 8));
			}
			if (n[$ - 1] < 0) {
				var i = n[--$], a = n[--$];
				n[$++] = B(a + (4 - (r.mcols + 4) % 8)), n[$++] = B(i + r.mcols);
			}
			if (n[$ - 2] >= r.mrows) {
				var o = n[--$], s = n[--$];
				n[$++] = B(s - r.mrows), n[$++] = o;
			}
			var c = n[--$], l = n[--$];
			n[$++] = r.mmat, n[$++] = B(c + l * r.mcols), f(5, -1);
			var u = n[--$], d = n[--$];
			x(n[--$], d, u);
		});
	}, n[$++] = 1e400;
	for (var ud = 0, dd = r.mrows * r.mcols; ud < dd; ud++) n[$++] = -1;
	r.mmat = l();
	for (var fd = r.cws.length - 1; fd >= 0; --fd) n[$++] = v(r.cws, fd);
	for (n[$++] = 4, n[$++] = 0;;) {
		var pd = n[$ - 1], md = n[$ - 2];
		pd == 0 && md == r.mrows && (n[$++] = r.datamatrix_dmc1, r.module());
		var hd = n[$ - 1], gd = n[$ - 2];
		hd == 0 && gd == r.mrows - 2 && r.mcols % 4 != 0 && (n[$++] = r.datamatrix_dmc2, r.module());
		var _d = n[$ - 1], ef = n[$ - 2];
		_d == 0 && ef == r.mrows - 2 && r.mcols % 8 == 4 && (n[$++] = r.datamatrix_dmc3, r.module());
		var tf = n[$ - 1], nf = n[$ - 2];
		for (tf == 2 && nf == r.mrows + 4 && r.mcols % 8 == 0 && (n[$++] = r.datamatrix_dmc4, r.module());;) {
			var rf = n[$ - 1], af = n[$ - 2];
			if (rf >= 0 && af < r.mrows) {
				var of = n[$ - 1], sf = n[$ - 2];
				v(r.mmat, B(of + sf * r.mcols)) == -1 && (n[$++] = r.datamatrix_dmn, r.module());
			}
			var cf = n[--$], lf = n[--$];
			if (n[$++] = lf - 2, n[$++] = cf + 2, !(cf + 2 < r.mcols && lf - 2 >= 0)) break;
		}
		var uf = n[--$];
		for (n[$ - 1] += 1, n[$++] = uf + 3;;) {
			var df = n[$ - 1], ff = n[$ - 2];
			if (df < r.mcols && ff >= 0) {
				var pf = n[$ - 1], mf = n[$ - 2];
				v(r.mmat, B(pf + mf * r.mcols)) == -1 && (n[$++] = r.datamatrix_dmn, r.module());
			}
			var hf = n[--$], gf = n[--$];
			if (n[$++] = gf + 2, n[$++] = hf - 2, !(hf - 2 >= 0 && gf + 2 < r.mrows)) break;
		}
		var _f = n[--$], ep = n[--$];
		if (n[$++] = ep + 3, n[$++] = _f + 1, !(_f + 1 < r.mcols || ep + 3 < r.mrows)) {
			$ -= 2;
			break;
		}
	}
	v(r.mmat, r.mrows * r.mcols - 1) == -1 && (C(r.mmat, r.mrows * (r.mcols - 1) - 2, l([1, 0])), C(r.mmat, r.mrows * r.mcols - 2, l([0, 1]))), r.pixs = l(r.rows * r.cols), r.cwpos = 0;
	for (var tp = 0, np = r.rows - 1; tp <= np; tp += 1) {
		if (r.i = tp, r.i % (r.rrows + 2) == 0) {
			var rp = r.pixs, ip = r.i * r.cols;
			n[$++] = 1e400;
			for (var ap = 0, op = ~~(r.cols / 2); ap < op; ap++) n[$++] = 1, n[$++] = 0;
			C(rp, ip, l());
		}
		if (r.i % (r.rrows + 2) == r.rrows + 1) {
			for (var sp = r.pixs, cp = r.i * r.cols, lp = [], up = 0, dp = r.cols; up < dp; up++) lp[up] = 1;
			lp = l(lp), C(sp, cp, lp);
		}
		if (r.i % (r.rrows + 2) != 0 && r.i % (r.rrows + 2) != r.rrows + 1) for (var fp = 0, pp = r.cols - 1; fp <= pp; fp += 1) r.j = fp, r.j % (r.rcols + 2) == 0 && x(r.pixs, B(r.i * r.cols + r.j), 1), r.j % (r.rcols + 2) == r.rcols + 1 && x(r.pixs, B(r.i * r.cols + r.j), r.i % 2), r.j % (r.rcols + 2) != 0 && r.j % (r.rcols + 2) != r.rcols + 1 && (x(r.pixs, B(r.i * r.cols + r.j), v(r.mmat, r.cwpos)), r.cwpos += 1);
	}
	n[$++] = /* @__PURE__ */ new Map([
		["ren", "renmatrix"],
		["pixs", r.pixs],
		["pixx", r.cols],
		["pixy", r.rows],
		["height", r.rows * r.modunit / 72],
		["width", r.cols * r.modunit / 72],
		["borderleft", 1],
		["borderright", 1],
		["bordertop", 1],
		["borderbottom", 1],
		["opt", r.options]
	]), r._render && me(), r = e;
}
function de() {
	if (!de.globals) {
		var e = r;
		r = de.globals = {}, r.qrcode_v1to9 = 0, r.qrcode_v10to26 = 1, r.qrcode_v27to40 = 2, r.qrcode_vM1 = 3, r.qrcode_vM2 = 4, r.qrcode_vM3 = 5, r.qrcode_vM4 = 6, r.qrcode_vR7x43 = 7, r.qrcode_vR7x59 = 8, r.qrcode_vR7x77 = 9, r.qrcode_vR7x99 = 10, r.qrcode_vR7x139 = 11, r.qrcode_vR9x43 = 12, r.qrcode_vR9x59 = 13, r.qrcode_vR9x77 = 14, r.qrcode_vR9x99 = 15, r.qrcode_vR9x139 = 16, r.qrcode_vR11x27 = 17, r.qrcode_vR11x43 = 18, r.qrcode_vR11x59 = 19, r.qrcode_vR11x77 = 20, r.qrcode_vR11x99 = 21, r.qrcode_vR11x139 = 22, r.qrcode_vR13x27 = 23, r.qrcode_vR13x43 = 24, r.qrcode_vR13x59 = 25, r.qrcode_vR13x77 = 26, r.qrcode_vR13x99 = 27, r.qrcode_vR13x139 = 28, r.qrcode_vR15x43 = 29, r.qrcode_vR15x59 = 30, r.qrcode_vR15x77 = 31, r.qrcode_vR15x99 = 32, r.qrcode_vR15x139 = 33, r.qrcode_vR17x43 = 34, r.qrcode_vR17x59 = 35, r.qrcode_vR17x77 = 36, r.qrcode_vR17x99 = 37, r.qrcode_vR17x139 = 38, r.qrcode_N = 0, r.qrcode_A = 1, r.qrcode_B = 2, r.qrcode_K = 3, r.qrcode_E = 4, r.qrcode_encfuncs = l([
			"encN",
			"encA",
			"encB",
			"encK",
			"encE"
		]), r.qrcode_fn1 = -1, n[$++] = 1e400, n[$++] = 1e400;
		for (var t = 48; t <= 57; t += 1) n[$++] = t;
		for (var i = l(), p = 0, m = i.length; p < m; p++) n[$++] = v(i, p), n[$++] = -1;
		var h = u();
		r.qrcode_Nexcl = h, n[$++] = 1e400, n[$++] = 1e400, n[$++] = 32, n[$++] = 36, n[$++] = 37, n[$++] = 42, n[$++] = 43, n[$++] = 45, n[$++] = 46, n[$++] = 47, n[$++] = 58;
		for (var b = 65; b <= 90; b += 1) n[$++] = b;
		n[$++] = r.qrcode_fn1;
		for (var w = l(), L = 0, H = w.length; L < H; L++) n[$++] = v(w, L), n[$++] = -1;
		var U = u();
		r.qrcode_Aexcl = U, n[$++] = 1e400, n[$++] = 1e400;
		for (var W = 129; W <= 159; W += 1) n[$++] = W;
		for (var G = 224; G <= 235; G += 1) n[$++] = G;
		for (var Y = l(), X = 0, te = Y.length; X < te; X++) n[$++] = v(Y, X), n[$++] = -1;
		var ne = u();
		r.qrcode_Kexcl = ne, n[$++] = 1e400;
		var re = l([
			"0001",
			"0010",
			"0100",
			"1000",
			"0111"
		]), ie = l([
			"",
			-1,
			-1,
			-1,
			-1
		]), ae = l([
			"0",
			"1",
			-1,
			-1,
			-1
		]), oe = l([
			"00",
			"01",
			"10",
			"11",
			-1
		]), se = l([
			"000",
			"001",
			"010",
			"011",
			-1
		]), ce = l([
			"001",
			"010",
			"011",
			"100",
			"111"
		]);
		n[$++] = re, n[$++] = re, n[$++] = re, n[$++] = ie, n[$++] = ae, n[$++] = oe, n[$++] = se, n[$++] = ce;
		for (var le = 0; le < 31; le++) {
			var ue = n[$ - 1];
			n[$++] = ue;
		}
		var fe = l();
		r.qrcode_mids = fe, r.qrcode_cclens = l([
			l([
				10,
				9,
				8,
				8
			]),
			l([
				12,
				11,
				16,
				10
			]),
			l([
				14,
				13,
				16,
				12
			]),
			l([
				3,
				-1,
				-1,
				-1
			]),
			l([
				4,
				3,
				-1,
				-1
			]),
			l([
				5,
				4,
				4,
				3
			]),
			l([
				6,
				5,
				5,
				4
			]),
			l([
				4,
				3,
				3,
				2
			]),
			l([
				5,
				5,
				4,
				3
			]),
			l([
				6,
				5,
				5,
				4
			]),
			l([
				7,
				6,
				5,
				5
			]),
			l([
				7,
				6,
				6,
				5
			]),
			l([
				5,
				5,
				4,
				3
			]),
			l([
				6,
				5,
				5,
				4
			]),
			l([
				7,
				6,
				5,
				5
			]),
			l([
				7,
				6,
				6,
				5
			]),
			l([
				8,
				7,
				6,
				6
			]),
			l([
				4,
				4,
				3,
				2
			]),
			l([
				6,
				5,
				5,
				4
			]),
			l([
				7,
				6,
				5,
				5
			]),
			l([
				7,
				6,
				6,
				5
			]),
			l([
				8,
				7,
				6,
				6
			]),
			l([
				8,
				7,
				7,
				6
			]),
			l([
				5,
				5,
				4,
				3
			]),
			l([
				6,
				6,
				5,
				5
			]),
			l([
				7,
				6,
				6,
				5
			]),
			l([
				7,
				7,
				6,
				6
			]),
			l([
				8,
				7,
				7,
				6
			]),
			l([
				8,
				8,
				7,
				7
			]),
			l([
				7,
				6,
				6,
				5
			]),
			l([
				7,
				7,
				6,
				5
			]),
			l([
				8,
				7,
				7,
				6
			]),
			l([
				8,
				7,
				7,
				6
			]),
			l([
				9,
				8,
				7,
				7
			]),
			l([
				7,
				6,
				6,
				5
			]),
			l([
				8,
				7,
				6,
				6
			]),
			l([
				8,
				7,
				7,
				6
			]),
			l([
				8,
				8,
				7,
				6
			]),
			l([
				9,
				8,
				8,
				7
			])
		]), n[$++] = 1e400;
		for (var pe = 0; pe < 3; pe++) n[$++] = 4;
		n[$++] = 3, n[$++] = 5, n[$++] = 7, n[$++] = 9;
		for (var Z = 0; Z < 32; Z++) n[$++] = 3;
		var he = l();
		r.qrcode_termlens = he, r.qrcode_padstrs = l(["11101100", "00010001"]), r.qrcode_charmap = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:", n[$++] = 1e400, n[$++] = "full", n[$++] = 1e400;
		for (var ge = 0; ge <= 9; ge += 1) n[$++] = _(d(2), ge, 10), n[$++] = r.qrcode_v1to9;
		for (var _e = 10; _e <= 26; _e += 1) n[$++] = _(d(2), _e, 10), n[$++] = r.qrcode_v10to26;
		for (var et = 27; et <= 40; et += 1) n[$++] = _(d(2), et, 10), n[$++] = r.qrcode_v27to40;
		var tt = u(), nt = /* @__PURE__ */ new Map([
			["M1", r.qrcode_vM1],
			["M2", r.qrcode_vM2],
			["M3", r.qrcode_vM3],
			["M4", r.qrcode_vM4]
		]), rt = /* @__PURE__ */ new Map([
			["R7x43", r.qrcode_vR7x43],
			["R7x59", r.qrcode_vR7x59],
			["R7x77", r.qrcode_vR7x77],
			["R7x99", r.qrcode_vR7x99],
			["R7x139", r.qrcode_vR7x139],
			["R9x43", r.qrcode_vR9x43],
			["R9x59", r.qrcode_vR9x59],
			["R9x77", r.qrcode_vR9x77],
			["R9x99", r.qrcode_vR9x99],
			["R9x139", r.qrcode_vR9x139],
			["R11x27", r.qrcode_vR11x27],
			["R11x43", r.qrcode_vR11x43],
			["R11x59", r.qrcode_vR11x59],
			["R11x77", r.qrcode_vR11x77],
			["R11x99", r.qrcode_vR11x99],
			["R11x139", r.qrcode_vR11x139],
			["R13x27", r.qrcode_vR13x27],
			["R13x43", r.qrcode_vR13x43],
			["R13x59", r.qrcode_vR13x59],
			["R13x77", r.qrcode_vR13x77],
			["R13x99", r.qrcode_vR13x99],
			["R13x139", r.qrcode_vR13x139],
			["R15x43", r.qrcode_vR15x43],
			["R15x59", r.qrcode_vR15x59],
			["R15x77", r.qrcode_vR15x77],
			["R15x99", r.qrcode_vR15x99],
			["R15x139", r.qrcode_vR15x139],
			["R17x43", r.qrcode_vR17x43],
			["R17x59", r.qrcode_vR17x59],
			["R17x77", r.qrcode_vR17x77],
			["R17x99", r.qrcode_vR17x99],
			["R17x139", r.qrcode_vR17x139]
		]);
		n[$++] = tt, n[$++] = "micro", n[$++] = nt, n[$++] = "rmqr", n[$++] = rt;
		var it = u();
		r.qrcode_versetmap = it, r.qrcode_versetfull = l([
			r.qrcode_v1to9,
			r.qrcode_v10to26,
			r.qrcode_v27to40
		]), r.qrcode_versetmicro = l([
			r.qrcode_vM1,
			r.qrcode_vM2,
			r.qrcode_vM3,
			r.qrcode_vM4
		]), r.qrcode_metrics = l([
			l([
				"micro",
				"M1",
				r.qrcode_vM1,
				11,
				11,
				98,
				99,
				36,
				l([
					2,
					99,
					99,
					99
				]),
				l([
					1,
					0,
					-1,
					-1,
					-1,
					-1,
					-1,
					-1
				])
			]),
			l([
				"micro",
				"M2",
				r.qrcode_vM2,
				13,
				13,
				98,
				99,
				80,
				l([
					5,
					6,
					99,
					99
				]),
				l([
					1,
					0,
					1,
					0,
					-1,
					-1,
					-1,
					-1
				])
			]),
			l([
				"micro",
				"M3",
				r.qrcode_vM3,
				15,
				15,
				98,
				99,
				132,
				l([
					6,
					8,
					99,
					99
				]),
				l([
					1,
					0,
					1,
					0,
					-1,
					-1,
					-1,
					-1
				])
			]),
			l([
				"micro",
				"M4",
				r.qrcode_vM4,
				17,
				17,
				98,
				99,
				192,
				l([
					8,
					10,
					14,
					99
				]),
				l([
					1,
					0,
					1,
					0,
					1,
					0,
					-1,
					-1
				])
			]),
			l([
				"full",
				"1",
				r.qrcode_v1to9,
				21,
				21,
				98,
				99,
				208,
				l([
					7,
					10,
					13,
					17
				]),
				l([
					1,
					0,
					1,
					0,
					1,
					0,
					1,
					0
				])
			]),
			l([
				"full",
				"2",
				r.qrcode_v1to9,
				25,
				25,
				18,
				99,
				359,
				l([
					10,
					16,
					22,
					28
				]),
				l([
					1,
					0,
					1,
					0,
					1,
					0,
					1,
					0
				])
			]),
			l([
				"full",
				"3",
				r.qrcode_v1to9,
				29,
				29,
				22,
				99,
				567,
				l([
					15,
					26,
					36,
					44
				]),
				l([
					1,
					0,
					1,
					0,
					2,
					0,
					2,
					0
				])
			]),
			l([
				"full",
				"4",
				r.qrcode_v1to9,
				33,
				33,
				26,
				99,
				807,
				l([
					20,
					36,
					52,
					64
				]),
				l([
					1,
					0,
					2,
					0,
					2,
					0,
					4,
					0
				])
			]),
			l([
				"full",
				"5",
				r.qrcode_v1to9,
				37,
				37,
				30,
				99,
				1079,
				l([
					26,
					48,
					72,
					88
				]),
				l([
					1,
					0,
					2,
					0,
					2,
					2,
					2,
					2
				])
			]),
			l([
				"full",
				"6",
				r.qrcode_v1to9,
				41,
				41,
				34,
				99,
				1383,
				l([
					36,
					64,
					96,
					112
				]),
				l([
					2,
					0,
					4,
					0,
					4,
					0,
					4,
					0
				])
			]),
			l([
				"full",
				"7",
				r.qrcode_v1to9,
				45,
				45,
				22,
				38,
				1568,
				l([
					40,
					72,
					108,
					130
				]),
				l([
					2,
					0,
					4,
					0,
					2,
					4,
					4,
					1
				])
			]),
			l([
				"full",
				"8",
				r.qrcode_v1to9,
				49,
				49,
				24,
				42,
				1936,
				l([
					48,
					88,
					132,
					156
				]),
				l([
					2,
					0,
					2,
					2,
					4,
					2,
					4,
					2
				])
			]),
			l([
				"full",
				"9",
				r.qrcode_v1to9,
				53,
				53,
				26,
				46,
				2336,
				l([
					60,
					110,
					160,
					192
				]),
				l([
					2,
					0,
					3,
					2,
					4,
					4,
					4,
					4
				])
			]),
			l([
				"full",
				"10",
				r.qrcode_v10to26,
				57,
				57,
				28,
				50,
				2768,
				l([
					72,
					130,
					192,
					224
				]),
				l([
					2,
					2,
					4,
					1,
					6,
					2,
					6,
					2
				])
			]),
			l([
				"full",
				"11",
				r.qrcode_v10to26,
				61,
				61,
				30,
				54,
				3232,
				l([
					80,
					150,
					224,
					264
				]),
				l([
					4,
					0,
					1,
					4,
					4,
					4,
					3,
					8
				])
			]),
			l([
				"full",
				"12",
				r.qrcode_v10to26,
				65,
				65,
				32,
				58,
				3728,
				l([
					96,
					176,
					260,
					308
				]),
				l([
					2,
					2,
					6,
					2,
					4,
					6,
					7,
					4
				])
			]),
			l([
				"full",
				"13",
				r.qrcode_v10to26,
				69,
				69,
				34,
				62,
				4256,
				l([
					104,
					198,
					288,
					352
				]),
				l([
					4,
					0,
					8,
					1,
					8,
					4,
					12,
					4
				])
			]),
			l([
				"full",
				"14",
				r.qrcode_v10to26,
				73,
				73,
				26,
				46,
				4651,
				l([
					120,
					216,
					320,
					384
				]),
				l([
					3,
					1,
					4,
					5,
					11,
					5,
					11,
					5
				])
			]),
			l([
				"full",
				"15",
				r.qrcode_v10to26,
				77,
				77,
				26,
				48,
				5243,
				l([
					132,
					240,
					360,
					432
				]),
				l([
					5,
					1,
					5,
					5,
					5,
					7,
					11,
					7
				])
			]),
			l([
				"full",
				"16",
				r.qrcode_v10to26,
				81,
				81,
				26,
				50,
				5867,
				l([
					144,
					280,
					408,
					480
				]),
				l([
					5,
					1,
					7,
					3,
					15,
					2,
					3,
					13
				])
			]),
			l([
				"full",
				"17",
				r.qrcode_v10to26,
				85,
				85,
				30,
				54,
				6523,
				l([
					168,
					308,
					448,
					532
				]),
				l([
					1,
					5,
					10,
					1,
					1,
					15,
					2,
					17
				])
			]),
			l([
				"full",
				"18",
				r.qrcode_v10to26,
				89,
				89,
				30,
				56,
				7211,
				l([
					180,
					338,
					504,
					588
				]),
				l([
					5,
					1,
					9,
					4,
					17,
					1,
					2,
					19
				])
			]),
			l([
				"full",
				"19",
				r.qrcode_v10to26,
				93,
				93,
				30,
				58,
				7931,
				l([
					196,
					364,
					546,
					650
				]),
				l([
					3,
					4,
					3,
					11,
					17,
					4,
					9,
					16
				])
			]),
			l([
				"full",
				"20",
				r.qrcode_v10to26,
				97,
				97,
				34,
				62,
				8683,
				l([
					224,
					416,
					600,
					700
				]),
				l([
					3,
					5,
					3,
					13,
					15,
					5,
					15,
					10
				])
			]),
			l([
				"full",
				"21",
				r.qrcode_v10to26,
				101,
				101,
				28,
				50,
				9252,
				l([
					224,
					442,
					644,
					750
				]),
				l([
					4,
					4,
					17,
					0,
					17,
					6,
					19,
					6
				])
			]),
			l([
				"full",
				"22",
				r.qrcode_v10to26,
				105,
				105,
				26,
				50,
				10068,
				l([
					252,
					476,
					690,
					816
				]),
				l([
					2,
					7,
					17,
					0,
					7,
					16,
					34,
					0
				])
			]),
			l([
				"full",
				"23",
				r.qrcode_v10to26,
				109,
				109,
				30,
				54,
				10916,
				l([
					270,
					504,
					750,
					900
				]),
				l([
					4,
					5,
					4,
					14,
					11,
					14,
					16,
					14
				])
			]),
			l([
				"full",
				"24",
				r.qrcode_v10to26,
				113,
				113,
				28,
				54,
				11796,
				l([
					300,
					560,
					810,
					960
				]),
				l([
					6,
					4,
					6,
					14,
					11,
					16,
					30,
					2
				])
			]),
			l([
				"full",
				"25",
				r.qrcode_v10to26,
				117,
				117,
				32,
				58,
				12708,
				l([
					312,
					588,
					870,
					1050
				]),
				l([
					8,
					4,
					8,
					13,
					7,
					22,
					22,
					13
				])
			]),
			l([
				"full",
				"26",
				r.qrcode_v10to26,
				121,
				121,
				30,
				58,
				13652,
				l([
					336,
					644,
					952,
					1110
				]),
				l([
					10,
					2,
					19,
					4,
					28,
					6,
					33,
					4
				])
			]),
			l([
				"full",
				"27",
				r.qrcode_v27to40,
				125,
				125,
				34,
				62,
				14628,
				l([
					360,
					700,
					1020,
					1200
				]),
				l([
					8,
					4,
					22,
					3,
					8,
					26,
					12,
					28
				])
			]),
			l([
				"full",
				"28",
				r.qrcode_v27to40,
				129,
				129,
				26,
				50,
				15371,
				l([
					390,
					728,
					1050,
					1260
				]),
				l([
					3,
					10,
					3,
					23,
					4,
					31,
					11,
					31
				])
			]),
			l([
				"full",
				"29",
				r.qrcode_v27to40,
				133,
				133,
				30,
				54,
				16411,
				l([
					420,
					784,
					1140,
					1350
				]),
				l([
					7,
					7,
					21,
					7,
					1,
					37,
					19,
					26
				])
			]),
			l([
				"full",
				"30",
				r.qrcode_v27to40,
				137,
				137,
				26,
				52,
				17483,
				l([
					450,
					812,
					1200,
					1440
				]),
				l([
					5,
					10,
					19,
					10,
					15,
					25,
					23,
					25
				])
			]),
			l([
				"full",
				"31",
				r.qrcode_v27to40,
				141,
				141,
				30,
				56,
				18587,
				l([
					480,
					868,
					1290,
					1530
				]),
				l([
					13,
					3,
					2,
					29,
					42,
					1,
					23,
					28
				])
			]),
			l([
				"full",
				"32",
				r.qrcode_v27to40,
				145,
				145,
				34,
				60,
				19723,
				l([
					510,
					924,
					1350,
					1620
				]),
				l([
					17,
					0,
					10,
					23,
					10,
					35,
					19,
					35
				])
			]),
			l([
				"full",
				"33",
				r.qrcode_v27to40,
				149,
				149,
				30,
				58,
				20891,
				l([
					540,
					980,
					1440,
					1710
				]),
				l([
					17,
					1,
					14,
					21,
					29,
					19,
					11,
					46
				])
			]),
			l([
				"full",
				"34",
				r.qrcode_v27to40,
				153,
				153,
				34,
				62,
				22091,
				l([
					570,
					1036,
					1530,
					1800
				]),
				l([
					13,
					6,
					14,
					23,
					44,
					7,
					59,
					1
				])
			]),
			l([
				"full",
				"35",
				r.qrcode_v27to40,
				157,
				157,
				30,
				54,
				23008,
				l([
					570,
					1064,
					1590,
					1890
				]),
				l([
					12,
					7,
					12,
					26,
					39,
					14,
					22,
					41
				])
			]),
			l([
				"full",
				"36",
				r.qrcode_v27to40,
				161,
				161,
				24,
				50,
				24272,
				l([
					600,
					1120,
					1680,
					1980
				]),
				l([
					6,
					14,
					6,
					34,
					46,
					10,
					2,
					64
				])
			]),
			l([
				"full",
				"37",
				r.qrcode_v27to40,
				165,
				165,
				28,
				54,
				25568,
				l([
					630,
					1204,
					1770,
					2100
				]),
				l([
					17,
					4,
					29,
					14,
					49,
					10,
					24,
					46
				])
			]),
			l([
				"full",
				"38",
				r.qrcode_v27to40,
				169,
				169,
				32,
				58,
				26896,
				l([
					660,
					1260,
					1860,
					2220
				]),
				l([
					4,
					18,
					13,
					32,
					48,
					14,
					42,
					32
				])
			]),
			l([
				"full",
				"39",
				r.qrcode_v27to40,
				173,
				173,
				26,
				54,
				28256,
				l([
					720,
					1316,
					1950,
					2310
				]),
				l([
					20,
					4,
					40,
					7,
					43,
					22,
					10,
					67
				])
			]),
			l([
				"full",
				"40",
				r.qrcode_v27to40,
				177,
				177,
				30,
				58,
				29648,
				l([
					750,
					1372,
					2040,
					2430
				]),
				l([
					19,
					6,
					18,
					31,
					34,
					34,
					20,
					61
				])
			]),
			l([
				"rmqr",
				"R7x43",
				r.qrcode_vR7x43,
				7,
				43,
				22,
				99,
				104,
				l([
					99,
					7,
					99,
					10
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R7x59",
				r.qrcode_vR7x59,
				7,
				59,
				20,
				40,
				171,
				l([
					99,
					9,
					99,
					14
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R7x77",
				r.qrcode_vR7x77,
				7,
				77,
				26,
				52,
				261,
				l([
					99,
					12,
					99,
					22
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R7x99",
				r.qrcode_vR7x99,
				7,
				99,
				24,
				50,
				358,
				l([
					99,
					16,
					99,
					30
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R7x139",
				r.qrcode_vR7x139,
				7,
				139,
				28,
				56,
				545,
				l([
					99,
					24,
					99,
					44
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					2,
					0
				])
			]),
			l([
				"rmqr",
				"R9x43",
				r.qrcode_vR9x43,
				9,
				43,
				22,
				99,
				170,
				l([
					99,
					9,
					99,
					14
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R9x59",
				r.qrcode_vR9x59,
				9,
				59,
				20,
				40,
				267,
				l([
					99,
					12,
					99,
					22
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R9x77",
				r.qrcode_vR9x77,
				9,
				77,
				26,
				52,
				393,
				l([
					99,
					18,
					99,
					32
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R9x99",
				r.qrcode_vR9x99,
				9,
				99,
				24,
				50,
				532,
				l([
					99,
					24,
					99,
					44
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					2,
					0
				])
			]),
			l([
				"rmqr",
				"R9x139",
				r.qrcode_vR9x139,
				9,
				139,
				28,
				56,
				797,
				l([
					99,
					36,
					99,
					66
				]),
				l([
					-1,
					-1,
					1,
					1,
					-1,
					-1,
					3,
					0
				])
			]),
			l([
				"rmqr",
				"R11x27",
				r.qrcode_vR11x27,
				11,
				27,
				98,
				99,
				122,
				l([
					99,
					8,
					99,
					10
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R11x43",
				r.qrcode_vR11x43,
				11,
				43,
				22,
				99,
				249,
				l([
					99,
					12,
					99,
					20
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R11x59",
				r.qrcode_vR11x59,
				11,
				59,
				20,
				40,
				376,
				l([
					99,
					16,
					99,
					32
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R11x77",
				r.qrcode_vR11x77,
				11,
				77,
				26,
				52,
				538,
				l([
					99,
					24,
					99,
					44
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R11x99",
				r.qrcode_vR11x99,
				11,
				99,
				24,
				50,
				719,
				l([
					99,
					32,
					99,
					60
				]),
				l([
					-1,
					-1,
					1,
					1,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R11x139",
				r.qrcode_vR11x139,
				11,
				139,
				28,
				56,
				1062,
				l([
					99,
					48,
					99,
					90
				]),
				l([
					-1,
					-1,
					2,
					0,
					-1,
					-1,
					3,
					0
				])
			]),
			l([
				"rmqr",
				"R13x27",
				r.qrcode_vR13x27,
				13,
				27,
				98,
				99,
				172,
				l([
					99,
					9,
					99,
					14
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R13x43",
				r.qrcode_vR13x43,
				13,
				43,
				22,
				99,
				329,
				l([
					99,
					14,
					99,
					28
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					0
				])
			]),
			l([
				"rmqr",
				"R13x59",
				r.qrcode_vR13x59,
				13,
				59,
				20,
				40,
				486,
				l([
					99,
					22,
					99,
					40
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					2,
					0
				])
			]),
			l([
				"rmqr",
				"R13x77",
				r.qrcode_vR13x77,
				13,
				77,
				26,
				52,
				684,
				l([
					99,
					32,
					99,
					56
				]),
				l([
					-1,
					-1,
					1,
					1,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R13x99",
				r.qrcode_vR13x99,
				13,
				99,
				24,
				50,
				907,
				l([
					99,
					40,
					99,
					78
				]),
				l([
					-1,
					-1,
					1,
					1,
					-1,
					-1,
					1,
					2
				])
			]),
			l([
				"rmqr",
				"R13x139",
				r.qrcode_vR13x139,
				13,
				139,
				28,
				56,
				1328,
				l([
					99,
					60,
					99,
					112
				]),
				l([
					-1,
					-1,
					2,
					1,
					-1,
					-1,
					2,
					2
				])
			]),
			l([
				"rmqr",
				"R15x43",
				r.qrcode_vR15x43,
				15,
				43,
				22,
				99,
				409,
				l([
					99,
					18,
					99,
					36
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R15x59",
				r.qrcode_vR15x59,
				15,
				59,
				20,
				40,
				596,
				l([
					99,
					26,
					99,
					48
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					2,
					0
				])
			]),
			l([
				"rmqr",
				"R15x77",
				r.qrcode_vR15x77,
				15,
				77,
				26,
				52,
				830,
				l([
					99,
					36,
					99,
					72
				]),
				l([
					-1,
					-1,
					1,
					1,
					-1,
					-1,
					2,
					1
				])
			]),
			l([
				"rmqr",
				"R15x99",
				r.qrcode_vR15x99,
				15,
				99,
				24,
				50,
				1095,
				l([
					99,
					48,
					99,
					88
				]),
				l([
					-1,
					-1,
					2,
					0,
					-1,
					-1,
					4,
					0
				])
			]),
			l([
				"rmqr",
				"R15x139",
				r.qrcode_vR15x139,
				15,
				139,
				28,
				56,
				1594,
				l([
					99,
					72,
					99,
					130
				]),
				l([
					-1,
					-1,
					2,
					1,
					-1,
					-1,
					1,
					4
				])
			]),
			l([
				"rmqr",
				"R17x43",
				r.qrcode_vR17x43,
				17,
				43,
				22,
				99,
				489,
				l([
					99,
					22,
					99,
					40
				]),
				l([
					-1,
					-1,
					1,
					0,
					-1,
					-1,
					1,
					1
				])
			]),
			l([
				"rmqr",
				"R17x59",
				r.qrcode_vR17x59,
				17,
				59,
				20,
				40,
				706,
				l([
					99,
					32,
					99,
					60
				]),
				l([
					-1,
					-1,
					2,
					0,
					-1,
					-1,
					2,
					0
				])
			]),
			l([
				"rmqr",
				"R17x77",
				r.qrcode_vR17x77,
				17,
				77,
				26,
				52,
				976,
				l([
					99,
					44,
					99,
					84
				]),
				l([
					-1,
					-1,
					2,
					0,
					-1,
					-1,
					1,
					2
				])
			]),
			l([
				"rmqr",
				"R17x99",
				r.qrcode_vR17x99,
				17,
				99,
				24,
				50,
				1283,
				l([
					99,
					60,
					99,
					104
				]),
				l([
					-1,
					-1,
					2,
					1,
					-1,
					-1,
					4,
					0
				])
			]),
			l([
				"rmqr",
				"R17x139",
				r.qrcode_vR17x139,
				17,
				139,
				28,
				56,
				1860,
				l([
					99,
					80,
					99,
					156
				]),
				l([
					-1,
					-1,
					4,
					0,
					-1,
					-1,
					2,
					4
				])
			])
		]);
		var at = l([
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			0
		]), Q = l([
			1,
			0,
			0,
			0,
			0,
			0,
			1,
			0
		]), ot = l([
			1,
			0,
			1,
			1,
			1,
			0,
			1,
			0
		]);
		r.qrcode_fpat = l([
			at,
			Q,
			ot,
			ot,
			ot,
			Q,
			at,
			l([
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0
			])
		]);
		var st = l([
			1,
			1,
			1,
			1,
			1,
			9,
			9,
			9
		]), ct = l([
			1,
			0,
			0,
			0,
			1,
			9,
			9,
			9
		]), lt = l([
			1,
			0,
			1,
			0,
			1,
			9,
			9,
			9
		]), ut = l([
			9,
			9,
			9,
			9,
			9,
			9,
			9,
			9
		]);
		r.qrcode_fsubpat = l([
			st,
			ct,
			lt,
			ct,
			st,
			ut,
			ut,
			ut
		]);
		var dt = l([
			1,
			1,
			1,
			9,
			9,
			9,
			9,
			9
		]), ft = l([
			1,
			0,
			9,
			9,
			9,
			9,
			9,
			9
		]), pt = l([
			1,
			9,
			9,
			9,
			9,
			9,
			9,
			9
		]), mt = l([
			9,
			9,
			9,
			9,
			9,
			9,
			9,
			9
		]);
		r.qrcode_fcorpat = l([
			dt,
			ft,
			pt,
			mt,
			mt,
			mt,
			mt,
			mt
		]);
		var ht = l([
			9,
			9,
			9,
			9,
			9,
			9,
			9,
			9
		]);
		r.qrcode_fnullpat = l([
			ht,
			ht,
			ht,
			ht,
			ht,
			ht,
			ht,
			ht
		]);
		var gt = /* @__PURE__ */ new Map([
			["full", l([
				r.qrcode_fpat,
				r.qrcode_fpat,
				r.qrcode_fpat,
				r.qrcode_fnullpat
			])],
			["micro", l([
				r.qrcode_fpat,
				r.qrcode_fnullpat,
				r.qrcode_fnullpat,
				r.qrcode_fnullpat
			])],
			["rmqr", l([
				r.qrcode_fpat,
				r.qrcode_fcorpat,
				r.qrcode_fcorpat,
				r.qrcode_fsubpat
			])]
		]);
		r.qrcode_fpatmap = gt;
		var _t = l([
			1,
			1,
			1,
			1,
			1
		]), en = l([
			1,
			0,
			0,
			0,
			1
		]);
		r.qrcode_algnpatfull = l([
			_t,
			en,
			l([
				1,
				0,
				1,
				0,
				1
			]),
			en,
			_t
		]);
		var tn = l([
			1,
			1,
			1,
			9,
			9
		]), nn = l([
			1,
			0,
			1,
			9,
			9
		]), rn = l([
			9,
			9,
			9,
			9,
			9
		]);
		r.qrcode_algnpatrmqr = l([
			tn,
			nn,
			tn,
			rn,
			rn
		]);
		var an = l([
			l([function() {
				$ -= 2, n[$++] = 0, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 1;
			}]),
			l([function() {
				$ -= 2, n[$++] = 1, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 2;
			}]),
			l([function() {
				$ -= 2, n[$++] = 2, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 3;
			}]),
			l([function() {
				$ -= 2, n[$++] = 3, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 4;
			}]),
			l([function() {
				$ -= 2, n[$++] = 4, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 5;
			}]),
			l([function() {
				$ -= 2, n[$++] = 5, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 6;
			}]),
			l([function() {
				$ -= 2, n[$++] = 7, n[$++] = 8;
			}, function() {
				$--;
				var e = n[--$];
				n[$++] = 8, n[$++] = e - 7;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 8;
			}, function() {
				$--, n[$ - 1] -= 8, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 7;
			}, function() {
				$--, n[$ - 1] -= 7, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 5;
			}, function() {
				$--, n[$ - 1] -= 6, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 4;
			}, function() {
				$--, n[$ - 1] -= 5, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 3;
			}, function() {
				$--, n[$ - 1] -= 4, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 2;
			}, function() {
				$--, n[$ - 1] -= 3, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 1;
			}, function() {
				$--, n[$ - 1] -= 2, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 0;
			}, function() {
				$--, --n[$ - 1], n[$++] = 8;
			}])
		]), on = l([
			l([function() {
				$ -= 2, n[$++] = 1, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 2, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 3, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 4, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 5, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 6, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 7, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 8;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 7;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 6;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 5;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 4;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 3;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 2;
			}]),
			l([function() {
				$ -= 2, n[$++] = 8, n[$++] = 1;
			}])
		]), sn = l([function() {
			$ -= 2, n[$++] = 11, n[$++] = 3;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 3, n[$++] = t - 6;
		}]), cn = l([function() {
			$ -= 2, n[$++] = 11, n[$++] = 2;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 4, n[$++] = t - 6;
		}]), ln = l([function() {
			$ -= 2, n[$++] = 11, n[$++] = 1;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 5, n[$++] = t - 6;
		}]), un = l([function() {
			$ -= 2, n[$++] = 10, n[$++] = 5;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 6, n[$++] = t - 2;
		}]), dn = l([function() {
			$ -= 2, n[$++] = 10, n[$++] = 4;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 6, n[$++] = t - 3;
		}]), fn = l([function() {
			$ -= 2, n[$++] = 10, n[$++] = 3;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 6, n[$++] = t - 4;
		}]), pn = l([function() {
			$ -= 2, n[$++] = 10, n[$++] = 2;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 6, n[$++] = t - 5;
		}]), mn = l([function() {
			$ -= 2, n[$++] = 10, n[$++] = 1;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 6, n[$++] = t - 6;
		}]), hn = l([function() {
			$ -= 2, n[$++] = 9, n[$++] = 5;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 7, n[$++] = t - 2;
		}]), gn = l([function() {
			$ -= 2, n[$++] = 9, n[$++] = 4;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 7, n[$++] = t - 3;
		}]), _n = l([function() {
			$ -= 2, n[$++] = 9, n[$++] = 3;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 7, n[$++] = t - 4;
		}]), er = l([function() {
			$ -= 2, n[$++] = 9, n[$++] = 2;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 7, n[$++] = t - 5;
		}]), tr = l([function() {
			$ -= 2, n[$++] = 9, n[$++] = 1;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 7, n[$++] = t - 6;
		}]), nr = l([function() {
			$ -= 2, n[$++] = 8, n[$++] = 5;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 8, n[$++] = t - 2;
		}]), rr = l([function() {
			$ -= 2, n[$++] = 8, n[$++] = 4;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 8, n[$++] = t - 3;
		}]), ir = l([function() {
			$ -= 2, n[$++] = 8, n[$++] = 3;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 8, n[$++] = t - 4;
		}]), ar = l([function() {
			$ -= 2, n[$++] = 8, n[$++] = 2;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 8, n[$++] = t - 5;
		}]), or = l([function() {
			$ -= 2, n[$++] = 8, n[$++] = 1;
		}, function() {
			var e = n[--$], t = n[--$];
			n[$++] = e - 8, n[$++] = t - 6;
		}]), sr = /* @__PURE__ */ new Map([
			["full", an],
			["micro", on],
			["rmqr", l([
				sn,
				cn,
				ln,
				un,
				dn,
				fn,
				pn,
				mn,
				hn,
				gn,
				_n,
				er,
				tr,
				nr,
				rr,
				ir,
				ar,
				or
			])]
		]);
		r.qrcode_formatfimmap = sr, r.qrcode_ecidfull = l([
			1,
			0,
			3,
			2
		]), r.qrcode_ecidrmqr = l([
			-1,
			0,
			-1,
			1
		]), r.qrcode_ecidmicrosym = l([
			l([0]),
			l([1, 2]),
			l([3, 4]),
			l([
				5,
				6,
				7
			])
		]);
		var cr = l([function() {
			n[$ - 1] -= 9, n[$++] = 5;
		}, function() {
			var e = n[--$];
			n[$++] = 5, n[$++] = e - 9;
		}]), lr = l([function() {
			n[$ - 1] -= 10, n[$++] = 5;
		}, function() {
			var e = n[--$];
			n[$++] = 5, n[$++] = e - 10;
		}]), ur = l([function() {
			n[$ - 1] -= 11, n[$++] = 5;
		}, function() {
			var e = n[--$];
			n[$++] = 5, n[$++] = e - 11;
		}]), dr = l([function() {
			n[$ - 1] -= 9, n[$++] = 4;
		}, function() {
			var e = n[--$];
			n[$++] = 4, n[$++] = e - 9;
		}]), fr = l([function() {
			n[$ - 1] -= 10, n[$++] = 4;
		}, function() {
			var e = n[--$];
			n[$++] = 4, n[$++] = e - 10;
		}]), pr = l([function() {
			n[$ - 1] -= 11, n[$++] = 4;
		}, function() {
			var e = n[--$];
			n[$++] = 4, n[$++] = e - 11;
		}]), mr = l([function() {
			n[$ - 1] -= 9, n[$++] = 3;
		}, function() {
			var e = n[--$];
			n[$++] = 3, n[$++] = e - 9;
		}]), hr = l([function() {
			n[$ - 1] -= 10, n[$++] = 3;
		}, function() {
			var e = n[--$];
			n[$++] = 3, n[$++] = e - 10;
		}]), gr = l([function() {
			n[$ - 1] -= 11, n[$++] = 3;
		}, function() {
			var e = n[--$];
			n[$++] = 3, n[$++] = e - 11;
		}]), _r = l([function() {
			n[$ - 1] -= 9, n[$++] = 2;
		}, function() {
			var e = n[--$];
			n[$++] = 2, n[$++] = e - 9;
		}]), ei = l([function() {
			n[$ - 1] -= 10, n[$++] = 2;
		}, function() {
			var e = n[--$];
			n[$++] = 2, n[$++] = e - 10;
		}]), ti = l([function() {
			n[$ - 1] -= 11, n[$++] = 2;
		}, function() {
			var e = n[--$];
			n[$++] = 2, n[$++] = e - 11;
		}]), ni = l([function() {
			n[$ - 1] -= 9, n[$++] = 1;
		}, function() {
			var e = n[--$];
			n[$++] = 1, n[$++] = e - 9;
		}]), ri = l([function() {
			n[$ - 1] -= 10, n[$++] = 1;
		}, function() {
			var e = n[--$];
			n[$++] = 1, n[$++] = e - 10;
		}]), ii = l([function() {
			n[$ - 1] -= 11, n[$++] = 1;
		}, function() {
			var e = n[--$];
			n[$++] = 1, n[$++] = e - 11;
		}]), ai = l([function() {
			n[$ - 1] -= 9, n[$++] = 0;
		}, function() {
			var e = n[--$];
			n[$++] = 0, n[$++] = e - 9;
		}]), oi = l([function() {
			n[$ - 1] -= 10, n[$++] = 0;
		}, function() {
			var e = n[--$];
			n[$++] = 0, n[$++] = e - 10;
		}]), si = l([function() {
			n[$ - 1] -= 11, n[$++] = 0;
		}, function() {
			var e = n[--$];
			n[$++] = 0, n[$++] = e - 11;
		}]);
		r.qrcode_vimmap = l([
			cr,
			lr,
			ur,
			dr,
			fr,
			pr,
			mr,
			hr,
			gr,
			_r,
			ei,
			ti,
			ni,
			ri,
			ii,
			ai,
			oi,
			si
		]), r.e = 1e4, r.qrcode_mode0forceKB = l([
			1,
			1,
			1,
			r.e,
			r.e,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1
		]), r.qrcode_mode0forceA = l([
			1,
			1,
			1,
			r.e,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1
		]), r.qrcode_mode0forceN = l([
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1,
			1
		]), r.qrcode_mode0NbeforeB = l([
			4,
			4,
			5,
			r.e,
			r.e,
			2,
			3,
			2,
			2,
			3,
			3,
			3,
			2,
			3,
			3,
			3,
			3,
			2,
			3,
			3,
			3,
			3,
			3,
			2,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3
		]), r.qrcode_modeBKbeforeB = l([
			9,
			12,
			13,
			r.e,
			r.e,
			4,
			6,
			4,
			5,
			6,
			6,
			6,
			5,
			6,
			6,
			6,
			7,
			4,
			6,
			6,
			6,
			7,
			7,
			5,
			6,
			6,
			7,
			7,
			7,
			6,
			6,
			7,
			7,
			7,
			6,
			7,
			7,
			7,
			8
		]), r.qrcode_modeBKbeforeA = l([
			8,
			10,
			11,
			r.e,
			r.e,
			4,
			5,
			4,
			5,
			5,
			6,
			6,
			5,
			5,
			6,
			6,
			6,
			4,
			5,
			6,
			6,
			6,
			6,
			5,
			6,
			6,
			6,
			6,
			7,
			6,
			6,
			6,
			6,
			7,
			6,
			6,
			6,
			7,
			7
		]), r.qrcode_modeBKbeforeN = l([
			8,
			9,
			11,
			r.e,
			r.e,
			3,
			5,
			3,
			4,
			5,
			5,
			5,
			4,
			5,
			5,
			5,
			6,
			3,
			5,
			5,
			5,
			6,
			6,
			4,
			5,
			5,
			6,
			6,
			6,
			5,
			5,
			6,
			6,
			7,
			5,
			6,
			6,
			6,
			7
		]), r.qrcode_modeBKbeforeE = l([
			5,
			5,
			6,
			r.e,
			r.e,
			2,
			3,
			2,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			4,
			2,
			3,
			3,
			3,
			4,
			4,
			3,
			3,
			3,
			4,
			4,
			4,
			3,
			3,
			4,
			4,
			4,
			3,
			4,
			4,
			4,
			4
		]), r.qrcode_modeBAbeforeK = l([
			11,
			12,
			14,
			r.e,
			r.e,
			5,
			7,
			5,
			6,
			7,
			8,
			8,
			6,
			7,
			8,
			8,
			8,
			6,
			7,
			8,
			8,
			8,
			8,
			6,
			8,
			8,
			8,
			8,
			9,
			8,
			8,
			8,
			8,
			9,
			8,
			8,
			8,
			9,
			9
		]), r.qrcode_modeBAbeforeB = l([
			11,
			15,
			16,
			r.e,
			r.e,
			6,
			7,
			6,
			7,
			7,
			8,
			8,
			7,
			7,
			8,
			8,
			8,
			6,
			7,
			8,
			8,
			8,
			9,
			7,
			8,
			8,
			8,
			9,
			9,
			8,
			8,
			9,
			9,
			9,
			8,
			8,
			9,
			9,
			10
		]), r.qrcode_modeBAbeforeN = l([
			12,
			13,
			15,
			r.e,
			r.e,
			6,
			8,
			6,
			7,
			8,
			8,
			8,
			7,
			8,
			8,
			8,
			9,
			6,
			8,
			8,
			8,
			9,
			9,
			7,
			8,
			8,
			9,
			9,
			10,
			8,
			9,
			9,
			9,
			10,
			8,
			9,
			9,
			10,
			10
		]), r.qrcode_modeBAbeforeE = l([
			6,
			7,
			8,
			r.e,
			r.e,
			3,
			4,
			3,
			4,
			4,
			4,
			4,
			4,
			4,
			4,
			4,
			5,
			4,
			4,
			4,
			4,
			5,
			5,
			4,
			4,
			4,
			5,
			5,
			5,
			4,
			5,
			5,
			5,
			5,
			4,
			5,
			5,
			5,
			5
		]), r.qrcode_modeBNbeforeK = l([
			6,
			7,
			8,
			r.e,
			r.e,
			3,
			4,
			3,
			4,
			4,
			5,
			5,
			4,
			4,
			5,
			5,
			5,
			3,
			4,
			5,
			5,
			5,
			5,
			4,
			4,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5
		]), r.qrcode_modeBNbeforeB = l([
			6,
			8,
			9,
			r.e,
			r.e,
			3,
			4,
			3,
			4,
			4,
			5,
			5,
			4,
			4,
			5,
			5,
			5,
			3,
			4,
			5,
			5,
			5,
			5,
			4,
			4,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			6
		]), r.qrcode_modeBNbeforeA = l([
			6,
			7,
			8,
			r.e,
			r.e,
			3,
			4,
			3,
			4,
			4,
			5,
			5,
			4,
			4,
			5,
			5,
			5,
			4,
			4,
			5,
			5,
			5,
			5,
			4,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			6,
			5,
			5,
			5,
			5,
			6
		]), r.qrcode_modeBNbeforeE = l([
			3,
			4,
			4,
			r.e,
			r.e,
			2,
			3,
			2,
			2,
			3,
			3,
			3,
			2,
			3,
			3,
			3,
			3,
			2,
			3,
			3,
			3,
			3,
			3,
			2,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3,
			3
		]), r.qrcode_modeANbeforeA = l([
			13,
			15,
			17,
			r.e,
			5,
			7,
			9,
			7,
			8,
			9,
			9,
			9,
			8,
			9,
			9,
			9,
			11,
			7,
			9,
			9,
			9,
			11,
			11,
			8,
			9,
			9,
			10,
			11,
			11,
			9,
			10,
			11,
			11,
			11,
			9,
			11,
			11,
			11,
			11
		]), r.qrcode_modeANbeforeB = l([
			13,
			17,
			18,
			r.e,
			r.e,
			7,
			9,
			7,
			8,
			9,
			9,
			9,
			8,
			9,
			9,
			9,
			10,
			7,
			9,
			9,
			9,
			10,
			11,
			8,
			9,
			9,
			9,
			11,
			11,
			9,
			9,
			11,
			11,
			11,
			9,
			10,
			11,
			11,
			11
		]), r.qrcode_modeANbeforeE = l([
			7,
			8,
			9,
			r.e,
			3,
			4,
			5,
			4,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			5,
			6,
			4,
			5,
			5,
			5,
			6,
			6,
			5,
			5,
			5,
			5,
			6,
			6,
			5,
			5,
			6,
			6,
			6,
			5,
			6,
			6,
			6,
			6
		]);
		var ci = l([
			function() {
				var e = n[--$], t = n[--$];
				n[$++] = B(t + e) % 2;
			},
			function() {
				var e = n[--$];
				n[$ - 1] = e % 2;
			},
			function() {
				$--;
				var e = n[--$];
				n[$++] = e % 3;
			},
			function() {
				var e = n[--$], t = n[--$];
				n[$++] = B(t + e) % 3;
			},
			function() {
				var e = n[--$], t = n[--$];
				n[$++] = (~~(e / 2) + ~~(t / 3)) % 2;
			},
			function() {
				var e = n[--$], t = n[--$] * e;
				n[$++] = B(t % 2 + t % 3);
			},
			function() {
				var e = n[--$], t = n[--$] * e;
				n[$++] = B(t % 2 + t % 3) % 2;
			},
			function() {
				var e = n[--$], t = n[--$];
				n[$++] = B(t * e % 3 + (t + e) % 2) % 2;
			}
		]);
		r.qrcode_maskfuncs = ci;
		var li = /* @__PURE__ */ new Map([
			["full", l([
				0,
				1,
				2,
				3,
				4,
				5,
				6,
				7
			])],
			["micro", l([
				1,
				4,
				6,
				7
			])],
			["rmqr", l([4])]
		]);
		r.qrcode_formatmaskbits = li, r.qrcode_bchrem = function() {
			var e = n[--$], t = n[$ - 1];
			for (n[$++] = z(e, t); n[$ - 1] != 0;) {
				var r = n[$ - 1];
				if (n[$++] = 0, n[$++] = r, r >= 65536) {
					var i = n[--$];
					n[$ - 1] += 16, n[$++] = s(i / 65536);
				}
				if (n[$ - 1] >= 256) {
					var a = n[--$];
					n[$ - 1] += 8, n[$++] = s(a / 256);
				}
				if (n[$ - 1] >= 16) {
					var o = n[--$];
					n[$ - 1] += 4, n[$++] = s(o / 16);
				}
				if (n[$ - 1] >= 4) {
					var c = n[--$];
					n[$ - 1] += 2, n[$++] = s(c / 4);
				}
				if (n[--$] >= 2 && (n[$ - 1] += 1), N(n[$ - 1], n[$ - 3])) {
					$--;
					break;
				}
				var l = n[--$], u = n[--$], d = n[$ - 1], p = n[$ - 2];
				n[$++] = z(p, B(l - d)) ^ u;
			}
			f(3, 1), $ -= 2;
		}, r.charvals = /* @__PURE__ */ new Map();
		for (var ui = 0; ui <= 44; ui += 1) x(r.charvals, v(r.qrcode_charmap, ui), ui);
		r.charvals = r.charvals, n[$++] = 1e400, n[$++] = 1;
		for (var di = 0; di < 255; di++) {
			var fi = n[$ - 1] * 2;
			if (n[$++] = fi, fi >= 256) {
				var pi = n[--$];
				n[$++] = pi ^ 285;
			}
		}
		var mi = l();
		r.rsalog = mi, r.rslog = l(256);
		for (var hi = 1; hi <= 255; hi += 1) x(r.rslog, v(r.rsalog, hi), hi);
		r.rslog = r.rslog, r.funcpatlayers = l(72);
		for (var gi = 0; gi <= 11; gi += 1) {
			r.j = gi;
			for (var _i = 0; _i <= 5; _i += 1) {
				r.i = _i, r.bits = 0;
				for (var ea = 0; ea <= 7; ea += 1) {
					r.m = ea;
					var ta = v(r.qrcode_maskfuncs, r.m);
					if (n[$++] = r.i, n[$++] = r.j, ta() === !0) break;
					n[--$] == 0 && (r.bits |= z(1, r.m));
				}
				x(r.funcpatlayers, r.j * 6 + r.i, r.bits);
			}
		}
		r.funcpatlayers = r.funcpatlayers, r.fmtvalsfull = l(32), r.fmtvalsmicro = l(32);
		for (var na = 0; na <= 31; na += 1) {
			n[$++] = na, n[$++] = 1335, n[$++] = 10, n[$++] = na, r.qrcode_bchrem();
			var ra = n[--$], ia = n[--$], aa = ra | ia * 1024;
			x(r.fmtvalsfull, ia, aa ^ 21522), x(r.fmtvalsmicro, ia, aa ^ 17477);
		}
		r.fmtvalsfull = r.fmtvalsfull, r.fmtvalsmicro = r.fmtvalsmicro, r.fmtvalsrmqr1 = l(64), r.fmtvalsrmqr2 = l(64), r.vervals = l(34);
		for (var oa = 0; oa <= 63; oa += 1) {
			n[$++] = oa, n[$++] = 7973, n[$++] = 12, n[$++] = oa, r.qrcode_bchrem();
			var sa = n[--$], ca = n[--$];
			x(r.fmtvalsrmqr1, ca, (sa | ca * 4096) ^ 129714);
			var la = sa | ca * 4096;
			if (x(r.fmtvalsrmqr2, ca, la ^ 133755), n[$++] = la, n[$++] = ca, ca >= 7 && ca <= 40) {
				var ua = n[--$], da = n[--$];
				x(r.vervals, ua - 7, da);
			} else $ -= 2;
		}
		r.fmtvalsrmqr1 = r.fmtvalsrmqr1, r.fmtvalsrmqr2 = r.fmtvalsrmqr2, r.vervals = r.vervals, r.qrcode_rsprod = function() {
			if (n[$ - 1] != 0) {
				if (n[$ - 2] != 0) {
					var e = n[--$], t = v(r.rslog, e), i = n[--$];
					n[$++] = v(r.rsalog, B(t + v(r.rslog, i)) % 255);
				} else $ -= 2, n[$++] = 0;
			} else $ -= 2, n[$++] = 0;
		}, r.qrcode_gencoeffs = function() {
			n[$++] = 1e400, n[$++] = 1;
			for (var e = 0, t = r.ecpb; e < t; e++) n[$++] = 0;
			r.coeffs = l();
			for (var i = 0, a = r.ecpb - 1; i <= a; i += 1) {
				var o = v(r.rsalog, i), s = r.coeffs;
				x(s, i + 1, v(s, i + 1 - 1)), n[$++] = o;
				for (var c = i; c >= 1; --c) {
					var u = r.coeffs, d = v(u, c), f = n[$ - 1];
					n[$++] = u, n[$++] = c, n[$++] = d, n[$++] = f, r.qrcode_rsprod();
					var p = n[--$], m = n[--$], h = v(r.coeffs, m - 1);
					x(n[--$], m, R(p, h));
				}
				var g = r.coeffs, _ = v(g, 0), y = n[$ - 1];
				n[$++] = g, n[$++] = 0, n[$++] = _, n[$++] = y, r.qrcode_rsprod();
				var b = n[--$], C = n[--$];
				x(n[--$], C, b), $--;
			}
			n[$++] = S(r.coeffs, 0, r.coeffs.length - 1);
		}, r.qrcode_coeffscachemax = 20, r.qrcode_coeffscachelimit = 302, n[$++] = r.qrcode_coeffscachemax, n[$++] = r.qrcode_coeffscachelimit, q();
		var fa = n[--$];
		r.qrcode_coeffscache = fa, r.qrcode_coeffscachefetch = function() {
			var e = n[--$];
			r.ecpb = e;
			var t = v(r.qrcode_coeffscache, "fetch");
			if (n[$++] = r.ecpb, n[$++] = function() {
				r.qrcode_gencoeffs();
			}, n[$++] = function() {
				var e = n[--$];
				n[$++] = e.length;
			}, t() === !0) return !0;
		}, r = e;
	}
	var e = r;
	r = Object.assign({}, r, de.globals), r.dontdraw = !1, r.format = "unset", r.version = "unset", r.eclevel = "unset", r.fixedeclevel = !1, r.parse = !1, r.parsefnc = !1, r.mask = -1, r.suppresskanjimode = !0, n[$++] = null, K();
	var pa = n[--$];
	r.options = pa;
	var ma = n[--$];
	if (r.barcode = ma, r._render = !(r.dontdraw || r.bwipp_dontdraw), r.modunit = 2, r.barcode.length == 0 && (n[$++] = "bwipp.qrcodeEmptyData#27039", n[$++] = "The data must not be empty", V()), r.barcode.length > 3e4 && (n[$++] = "bwipp.qrcodeInputTooLong#27043", n[$++] = "The input data is too long", V()), M(r.version, "unset")) {
		if (j(r.format, "unset")) {
			n[$++] = "full", r.version.length > 0 && (j(S(r.version, 0, 1), "M") && (n[$ - 1] = "micro"), j(S(r.version, 0, 1), "R") && (n[$ - 1] = "rmqr"));
			var ha = n[--$];
			r.format = ha;
		}
	} else j(r.format, "unset") && (r.format = "full");
	if (M(r.format, "full") && M(r.format, "micro") && M(r.format, "rmqr") && (n[$++] = "bwipp.qrcodeInvalidFormat#27063", n[$++] = "The format must be either full, micro or rmqr", V()), j(r.format, "rmqr") && j(r.version, "unset") && (n[$++] = "bwipp.qrcodeRMQRwithoutVersion#27067", n[$++] = "A version must be provided for RMQR", V()), j(r.eclevel, "unset")) {
		var ga = M(r.format, "micro") ? "M" : "L";
		r.eclevel = ga;
	}
	if (M(r.eclevel, "L") && M(r.eclevel, "M") && M(r.eclevel, "Q") && M(r.eclevel, "H") && (n[$++] = "bwipp.qrcodeInvalidEClevel#27076", n[$++] = "Error correction level must be either L, M, Q, or H", V()), r.mask != -1 && j(r.format, "rmqr") && (n[$++] = "bwipp.qrcodeRMQRmask#27080", n[$++] = "A mask cannot be supplied for RMQR", V()), r.mask != -1) {
		var _a = j(r.format, "full") ? 8 : 4;
		(r.mask < 1 || r.mask > _a) && (n[$++] = "bwipp.qrcodeBadMask#27085", n[$++] = "An invalid mask was supplied", V());
	}
	r.fncvals = /* @__PURE__ */ new Map([
		["parse", r.parse],
		["parsefnc", r.parsefnc],
		["eci", !0],
		["FNC1", r.qrcode_fn1]
	]), n[$++] = r.barcode, n[$++] = r.fncvals, J();
	var eo = n[--$];
	if (r.msg = eo, r.msglen = r.msg.length, r.fnc1first = !1, r.msglen > 0 && v(r.msg, 0) == r.qrcode_fn1) {
		r.fnc1first = !0, n[$++] = 1e400;
		for (var to = S(r.msg, 1, r.msglen - 1), no = 0, ro = to.length; no < ro; no++) {
			var io = v(to, no);
			if (n[$++] = io, io == 37) {
				var ao = n[$ - 1];
				n[$++] = ao;
			}
		}
		r.msg = l(), r.msglen = r.msg.length;
	}
	r.msglen > 7089 && (n[$++] = "bwipp.qrcodeInputTooLong#27120", n[$++] = "The input data is too long", V()), r.tobin = function() {
		var e = d(n[--$]);
		n[$++] = e;
		for (var t = 0, r = e.length - 1; t <= r; t += 1) x(n[$ - 1], t, 48);
		var i = n[$ - 1];
		n[$++] = i;
		var a = n[$ - 3], o = n[$ - 1];
		n[$ - 3] = n[$ - 2], $ -= 2;
		var s = _(d(o.length), a, 2);
		C(o, o.length - s.length, s);
	}, r.encA = function() {
		var e = n[--$];
		r.in = e, r.fnc1first && (n[$++] = 1e400, E(r.in, function() {
			n[$ - 1] == r.qrcode_fn1 && (n[$ - 1] = 37);
		}), r.in = l()), n[$++] = ~~(r.in.length * 11 / 2) + 1;
		try {
			var t = n[--$];
			n[$++] = d(t), n[$++] = !1;
		} catch {
			n[$++] = !0;
		}
		n[--$] && (n[$ - 1] = "bwipp.qrcodeInputTooLarge#27145", n[$++] = "The input data exceeds the implementation limits", V());
		var i = n[--$];
		for (r.out = i, r.k = 0, r.m = 0; r.k != r.in.length;) {
			r.k < r.in.length - 1 ? (n[$++] = B(v(r.charvals, v(r.in, r.k)) * 45 + v(r.charvals, v(r.in, r.k + 1))), n[$++] = 11, r.tobin(), r.k += 2) : (n[$++] = v(r.charvals, v(r.in, r.k)), n[$++] = 6, r.tobin(), r.k += 1);
			var a = n[--$];
			C(r.out, r.m, a), r.m = a.length + r.m;
		}
		n[$++] = S(r.out, 0, r.m);
	}, r.encN = function() {
		var e = n[--$];
		r.in = e, n[$++] = ~~(r.in.length * 10 / 3) + 1;
		try {
			var t = n[--$];
			n[$++] = d(t), n[$++] = !1;
		} catch {
			n[$++] = !0;
		}
		n[--$] && (n[$ - 1] = "bwipp.qrcodeInputTooLarge#27166", n[$++] = "The input data exceeds the implementation limits", V());
		var i = n[--$];
		for (r.out = i, r.k = 0, r.m = 0; r.k != r.in.length;) {
			if (r.k < r.in.length - 2) {
				var a = S(r.in, r.k, 3);
				n[$++] = 0;
				for (var o = 0, s = a.length; o < s; o++) {
					var c = v(a, o), l = n[--$];
					n[$++] = B(c + (l * 10 - 48));
				}
				n[$++] = 10, r.tobin(), r.k += 3;
			} else if (r.k == r.in.length - 2) {
				var u = S(r.in, r.k, 2);
				n[$++] = 0;
				for (var f = 0, p = u.length; f < p; f++) {
					var m = v(u, f), h = n[--$];
					n[$++] = B(m + (h * 10 - 48));
				}
				n[$++] = 7, r.tobin(), r.k += 2;
			} else {
				var g = S(r.in, r.k, 1);
				n[$++] = 0;
				for (var _ = 0, y = g.length; _ < y; _++) {
					var b = v(g, _), x = n[--$];
					n[$++] = B(b + (x * 10 - 48));
				}
				n[$++] = 4, r.tobin(), r.k += 1;
			}
			var w = n[--$];
			C(r.out, r.m, w), r.m = w.length + r.m;
		}
		n[$++] = S(r.out, 0, r.m);
	}, r.encB = function() {
		var e = n[--$];
		r.in = e, r.fnc1first && (n[$++] = 1e400, E(r.in, function() {
			n[$ - 1] == r.qrcode_fn1 && (n[$ - 1] = 29);
		}), r.in = l()), n[$++] = r.in.length * 8;
		try {
			var t = n[--$];
			n[$++] = d(t), n[$++] = !1;
		} catch {
			n[$++] = !0;
		}
		n[--$] && (n[$ - 1] = "bwipp.qrcodeInputTooLarge#27195", n[$++] = "The input data exceeds the implementation limits", V());
		var i = n[--$];
		r.out = i;
		for (var a = 0, o = r.in.length - 1; a <= o; a += 1) {
			r.k = a, n[$++] = g(v(r.in, r.k)), n[$++] = 8, r.tobin(), n[$++] = r.out, n[$++] = r.k * 8;
			var s = n[$ - 3], c = n[$ - 1], u = n[$ - 2];
			$ -= 3, C(u, c, s);
		}
		n[$++] = r.out;
	}, r.encK = function() {
		var e = n[--$];
		r.in = e, n[$++] = ~~(r.in.length / 2) * 13;
		try {
			var t = n[--$];
			n[$++] = d(t), n[$++] = !1;
		} catch {
			n[$++] = !0;
		}
		n[--$] && (n[$ - 1] = "bwipp.qrcodeInputTooLarge#27209", n[$++] = "The input data exceeds the implementation limits", V());
		var i = n[--$];
		for (r.out = i, r.k = 0, r.m = 0; r.k != r.in.length;) {
			var a = B(v(r.in, r.k) * 256 + v(r.in, r.k + 1)), o = B(a - (a < 57408 ? 33088 : 49472));
			n[$++] = B(s(o / 256) * 192 + (o & 255)), n[$++] = 13, r.tobin();
			var c = n[--$];
			C(r.out, r.m, c), r.m = c.length + r.m, r.k += 2;
		}
		n[$++] = r.out;
	}, r.encE = function() {
		var e = -v(n[--$], 0) - 1e6;
		n[$++] = e, e <= 127 ? n[$++] = 8 : n[$ - 1] <= 16383 ? (n[$ - 1] += 32768, n[$++] = 16) : (n[$ - 1] += 0xc00000, n[$++] = 24), r.tobin();
	}, r.addtobits = function() {
		n[$ - 1].length + r.j > r.bits.length && (n[$ - 1] = "bwipp.qrcodeNoValidSymbol#27236", n[$++] = "Maximum length exceeded or invalid content", V());
		var e = n[--$];
		C(r.bits, r.j, e), r.j = e.length + r.j;
	}, n[$++] = 1e400;
	for (var oo = 0, so = r.msglen; oo < so; oo++) n[$++] = 0;
	n[$++] = 0, r.numNs = l(), n[$++] = 1e400;
	for (var co = 0, lo = r.msglen; co < lo; co++) n[$++] = 0;
	n[$++] = 0, r.numAs = l(), n[$++] = 1e400;
	for (var uo = 0, fo = r.msglen; uo < fo; uo++) n[$++] = 0;
	n[$++] = 0, r.numAorNs = l(), n[$++] = 1e400;
	for (var po = 0, mo = r.msglen; po < mo; po++) n[$++] = 0;
	n[$++] = 0, r.numBs = l(), n[$++] = 1e400;
	for (var ho = 0, go = r.msglen; ho < go; ho++) n[$++] = 0;
	n[$++] = 0, r.numKs = l(), n[$++] = 1e400;
	for (var _o = 0, es = r.msglen; _o < es; _o++) n[$++] = 0;
	n[$++] = 9999, r.nextNs = l(), n[$++] = 1e400;
	for (var ts = 0, ns = r.msglen; ts < ns; ts++) n[$++] = 0;
	n[$++] = 9999, r.nextBs = l(), n[$++] = 1e400;
	for (var rs = 0, is = r.msglen; rs < is; rs++) n[$++] = 0;
	n[$++] = 9999, r.nextAs = l(), n[$++] = 1e400;
	for (var as = 0, os = r.msglen; as < os; as++) n[$++] = 0;
	n[$++] = 9999, r.nextKs = l(), r.isECI = l(r.msglen);
	for (var ss = r.msglen - 1; ss >= 0; --ss) {
		if (r.i = ss, r.barchar = v(r.msg, r.i), y(r.qrcode_Kexcl, r.barchar) && !r.suppresskanjimode) {
			var cs = r.i + 1 < r.msglen ? B(r.barchar * 256 + v(r.msg, r.i + 1)) : 0, ls = cs & 255;
			(cs >= 33088 && cs <= 40956 || cs >= 57408 && cs <= 60351) && ls >= 64 && ls <= 252 && ls != 127 ? (x(r.nextKs, r.i, 0), x(r.numKs, r.i, v(r.numKs, r.i + 2) + 1)) : x(r.nextKs, r.i, v(r.nextKs, r.i + 1) + 1);
		} else x(r.nextKs, r.i, v(r.nextKs, r.i + 1) + 1);
		y(r.qrcode_Nexcl, r.barchar) ? (x(r.nextNs, r.i, 0), x(r.numNs, r.i, v(r.numNs, r.i + 1) + 1), x(r.numAorNs, r.i, v(r.numAorNs, r.i + 1) + 1)) : x(r.nextNs, r.i, v(r.nextNs, r.i + 1) + 1), y(r.qrcode_Aexcl, r.barchar) ? (x(r.nextAs, r.i, 0), x(r.numAs, r.i, v(r.numAs, r.i + 1) + 1), x(r.numAorNs, r.i, v(r.numAorNs, r.i + 1) + 1)) : x(r.nextAs, r.i, v(r.nextAs, r.i + 1) + 1), x(r.isECI, r.i, r.barchar <= -1e6);
	}
	for (var us = 0, ds = r.msglen - 1; us <= ds; us += 1) r.i = us, v(r.numKs, r.i) > 0 && (x(r.numKs, r.i + 1, 0), x(r.nextKs, r.i + 1, v(r.nextKs, r.i + 1) + 1));
	for (var fs = r.msglen - 1; fs >= 0; --fs) r.i = fs, B(v(r.numNs, r.i) + (v(r.numAs, r.i) + v(r.numKs, r.i))) == 0 && !v(r.isECI, r.i) ? (x(r.nextBs, r.i, 0), x(r.numBs, r.i, v(r.numBs, r.i + 1) + 1)) : x(r.nextBs, r.i, v(r.nextBs, r.i + 1) + 1);
	if (r.KbeforeB = function() {
		var e = n[--$];
		n[$++] = F(r.numK, v(e, r.ver)) && v(r.nextBs, B(r.numK * 2 + r.i)) == 0;
	}, r.KbeforeA = function() {
		var e = n[--$];
		n[$++] = F(r.numK, v(e, r.ver)) && v(r.nextAs, B(r.numK * 2 + r.i)) == 0;
	}, r.KbeforeN = function() {
		var e = n[--$];
		n[$++] = F(r.numK, v(e, r.ver)) && v(r.nextNs, B(r.numK * 2 + r.i)) == 0;
	}, r.KbeforeE = function() {
		var e = n[--$];
		n[$++] = F(r.numK, v(e, r.ver)) && B(r.numK * 2 + r.i) == r.msglen;
	}, r.AbeforeK = function() {
		var e = n[--$];
		n[$++] = F(r.numA, v(e, r.ver)) && v(r.nextKs, B(r.numA + r.i)) == 0;
	}, r.AbeforeB = function() {
		var e = n[--$];
		n[$++] = F(r.numA, v(e, r.ver)) && v(r.nextBs, B(r.numA + r.i)) == 0;
	}, r.AbeforeN = function() {
		var e = n[--$];
		n[$++] = F(r.numA, v(e, r.ver)) && v(r.nextNs, B(r.numA + r.i)) == 0;
	}, r.AbeforeE = function() {
		var e = n[--$];
		n[$++] = F(r.numA, v(e, r.ver)) && B(r.numA + r.i) == r.msglen;
	}, r.NbeforeK = function() {
		var e = n[--$];
		n[$++] = F(r.numN, v(e, r.ver)) && v(r.nextKs, B(r.numN + r.i)) == 0;
	}, r.NbeforeB = function() {
		var e = n[--$];
		n[$++] = F(r.numN, v(e, r.ver)) && v(r.nextBs, B(r.numN + r.i)) == 0;
	}, r.NbeforeA = function() {
		var e = n[--$];
		n[$++] = F(r.numN, v(e, r.ver)) && v(r.nextAs, B(r.numN + r.i)) == 0;
	}, r.NbeforeE = function() {
		var e = n[--$];
		n[$++] = F(r.numN, v(e, r.ver)) && B(r.numN + r.i) == r.msglen;
	}, r.AorNbeforeB = function() {
		var e = n[--$];
		n[$++] = F(r.numAorN, v(e, r.ver)) && v(r.nextBs, B(r.numAorN + r.i)) == 0;
	}, r.AorNbeforeE = function() {
		var e = n[--$];
		n[$++] = F(r.numAorN, v(e, r.ver)) && B(r.numAorN + r.i) == r.msglen;
	}, r.nextNslt = function() {
		if (v(r.nextNs, r.i) >= r.msglen) n[$ - 1] = !0;
		else {
			var e = v(r.numNs, B(v(r.nextNs, r.i) + r.i)), t = n[--$];
			n[$++] = N(e, v(t, r.ver));
		}
	}, M(r.version, "unset")) {
		var ps = v(r.qrcode_versetmap, r.format), ms = r.version, hs = y(ps, ms);
		n[$++] = ps, n[$++] = ms, hs || ($ -= 2, j(r.format, "full") ? (n[$++] = "bwipp.qrcodeInvalidFullVersion#27335", n[$++] = "Valid versions for QR Code symbols are 1 to 40") : j(r.format, "micro") ? (n[$++] = "bwipp.qrcodeInvalidMicroVersion#27338", n[$++] = "Valid versions for Micro QR Code symbols are M1 to M4") : (n[$++] = "bwipp.qrcodeInvalidRMQRversion#27340", n[$++] = "Invalid version for an RMQR symbol"), V());
		var gs = n[--$], _s = n[--$];
		n[$++] = 1e400, n[$++] = v(_s, gs);
		var ec = l();
		r.verset = ec;
	} else j(r.format, "full") && (r.verset = r.qrcode_versetfull), j(r.format, "micro") && (r.verset = r.qrcode_versetmicro);
	n[$++] = 1e400;
	for (var tc = 0; tc < 39; tc++) n[$++] = -1;
	r.msgbits = l();
	for (var nc = r.verset, rc = 0, ic = nc.length; rc < ic; rc++) {
		for (r.ver = v(nc, rc), r.mode = -1, r.seqok = !0, n[$++] = 1e400, r.i = 0; !(r.i >= r.msglen);) {
			if (r.numK = v(r.numKs, r.i), r.numB = v(r.numBs, r.i), r.numA = v(r.numAs, r.i), r.numN = v(r.numNs, r.i), r.numAorN = v(r.numAorNs, r.i), r.eci = v(r.isECI, r.i), r.ver == r.qrcode_vM1 && r.numA >= 1 || r.ver == r.qrcode_vM1 && r.numB >= 1 || r.ver == r.qrcode_vM1 && r.numK >= 1 || r.ver == r.qrcode_vM1 && r.eci || r.ver == r.qrcode_vM2 && r.numB >= 1 || r.ver == r.qrcode_vM2 && r.numK >= 1 || r.ver == r.qrcode_vM2 && r.eci || r.ver == r.qrcode_vM3 && r.eci || r.ver == r.qrcode_vM4 && r.eci) {
				r.seqok = !1;
				break;
			}
			for (;;) {
				if (r.eci) {
					n[$++] = r.qrcode_E;
					break;
				}
				if (r.mode == -1) {
					if (n[$++] = r.qrcode_mode0forceKB, r.KbeforeA(), n[--$] || (n[$++] = r.qrcode_mode0forceKB, r.KbeforeN(), n[--$]) || (n[$++] = r.qrcode_modeBKbeforeE, r.KbeforeB(), n[--$]) || (n[$++] = r.qrcode_mode0forceKB, r.KbeforeE(), n[--$])) {
						n[$++] = r.qrcode_K;
						break;
					}
					if (r.numK >= 1) {
						n[$++] = r.qrcode_B;
						break;
					}
					if (n[$++] = r.qrcode_mode0NbeforeB, r.NbeforeK(), n[--$] || (n[$++] = r.qrcode_mode0NbeforeB, r.NbeforeB(), n[--$])) {
						n[$++] = r.qrcode_N;
						break;
					}
					if (n[$++] = r.qrcode_mode0forceKB, r.NbeforeB(), n[--$]) {
						n[$++] = r.qrcode_B;
						break;
					}
					if (n[$++] = r.qrcode_modeANbeforeE, r.NbeforeA(), n[--$] || (n[$++] = r.qrcode_mode0forceN, r.NbeforeE(), n[--$])) {
						n[$++] = r.qrcode_N;
						break;
					}
					if (n[$++] = r.qrcode_modeBAbeforeE, r.AbeforeK(), n[--$] || (n[$++] = r.qrcode_modeBAbeforeE, r.AorNbeforeB(), n[--$]) || (n[$++] = r.qrcode_mode0forceA, r.AorNbeforeE(), n[--$])) {
						n[$++] = r.qrcode_A;
						break;
					}
					n[$++] = r.qrcode_B;
					break;
				}
				if (r.mode == r.qrcode_B) {
					if (n[$++] = r.qrcode_modeBKbeforeB, r.KbeforeB(), n[--$] || (n[$++] = r.qrcode_modeBKbeforeA, r.KbeforeA(), n[--$]) || (n[$++] = r.qrcode_modeBKbeforeN, r.KbeforeN(), n[--$]) || (n[$++] = r.qrcode_modeBKbeforeE, r.KbeforeE(), n[--$])) {
						n[$++] = r.qrcode_K;
						break;
					}
					if (n[$++] = r.qrcode_modeBAbeforeK, r.AbeforeK(), n[--$] || (n[$++] = r.qrcode_modeBAbeforeB, r.AbeforeB(), n[--$]) || (n[$++] = r.qrcode_modeBAbeforeN, r.AbeforeN(), n[--$]) || (n[$++] = r.qrcode_modeBAbeforeE, r.AbeforeE(), n[--$])) {
						n[$++] = r.qrcode_A;
						break;
					}
					if (n[$++] = r.qrcode_modeBNbeforeK, r.NbeforeK(), n[--$] || (n[$++] = r.qrcode_modeBNbeforeB, r.NbeforeB(), n[--$]) || (n[$++] = r.qrcode_modeBNbeforeA, r.NbeforeA(), n[--$]) || (n[$++] = r.qrcode_modeBNbeforeE, r.NbeforeE(), n[--$])) {
						n[$++] = r.qrcode_N;
						break;
					}
					n[$++] = r.qrcode_modeBAbeforeE, r.AorNbeforeE();
					var ac = v(r.qrcode_modeBAbeforeN, r.ver);
					if (n[--$] && P(r.numAorN, ac) && (n[$++] = r.qrcode_modeBNbeforeA, r.nextNslt(), n[--$])) {
						n[$++] = r.qrcode_A;
						break;
					}
					n[$++] = r.qrcode_B;
					break;
				}
				if (r.mode == r.qrcode_A) {
					if (r.numK >= 1) {
						n[$++] = r.qrcode_K;
						break;
					}
					if (r.numB >= 1) {
						n[$++] = r.qrcode_B;
						break;
					}
					if (n[$++] = r.qrcode_modeANbeforeA, r.NbeforeA(), n[--$] || (n[$++] = r.qrcode_modeANbeforeB, r.NbeforeB(), n[--$]) || (n[$++] = r.qrcode_modeANbeforeE, r.NbeforeE(), n[--$])) {
						n[$++] = r.qrcode_N;
						break;
					}
					if (r.numA >= 1 || r.numN >= 1) {
						n[$++] = r.qrcode_A;
						break;
					}
					n[$++] = r.qrcode_B;
					break;
				}
				if (r.mode == r.qrcode_N) {
					if (r.numK >= 1) {
						n[$++] = r.qrcode_K;
						break;
					}
					if (r.numB >= 1) {
						n[$++] = r.qrcode_B;
						break;
					}
					if (r.numA >= 1) {
						n[$++] = r.qrcode_A;
						break;
					}
					if (r.numN >= 1) {
						n[$++] = r.qrcode_N;
						break;
					}
					n[$++] = r.qrcode_B;
					break;
				}
				if (r.mode == r.qrcode_K) {
					if (r.numB >= 1) {
						n[$++] = r.qrcode_B;
						break;
					}
					if (r.numA >= 1) {
						n[$++] = r.qrcode_A;
						break;
					}
					if (r.numN >= 1) {
						n[$++] = r.qrcode_N;
						break;
					}
					if (r.numK >= 1) {
						n[$++] = r.qrcode_K;
						break;
					}
					n[$++] = r.qrcode_B;
					break;
				}
			}
			if (n[$ - 1] == r.qrcode_K && r.fnc1first && (n[$ - 1] = r.qrcode_B), n[$ - 1] == r.mode) {
				$--;
				var oc = r.mode == r.qrcode_K ? 2 : 1;
				r.dat = S(r.msg, r.i, oc);
				var sc = n[--$];
				n[$++] = 1e400, k(sc), k(r.dat);
				var cc = l();
				n[$++] = cc;
			} else {
				var lc = n[--$];
				if (r.mode = lc, r.mode == r.qrcode_K) {
					var uc = S(r.msg, r.i, r.numK * 2);
					n[$++] = r.qrcode_K, n[$++] = uc;
				}
				if (r.mode == r.qrcode_B) {
					var dc = S(r.msg, r.i, r.numB);
					n[$++] = r.qrcode_B, n[$++] = dc;
				}
				if (r.mode == r.qrcode_A) {
					var fc = S(r.msg, r.i, r.numA);
					n[$++] = r.qrcode_A, n[$++] = fc;
				}
				if (r.mode == r.qrcode_N) {
					var pc = S(r.msg, r.i, r.numN);
					n[$++] = r.qrcode_N, n[$++] = pc;
				}
				if (r.mode == r.qrcode_E) {
					var mc = S(r.msg, r.i, 1);
					r.mode = -1, n[$++] = r.qrcode_E, n[$++] = mc;
				}
				var hc = n[--$];
				r.dat = hc, n[$++] = hc;
			}
			r.i += r.dat.length;
		}
		if (r.seqok) {
			A(l(O()));
			var gc = n[--$];
			n[$ - 1] = gc;
		} else D(), n[$++] = -1;
		var _c = n[--$];
		for (r.seq = _c; r.seq != -1;) {
			r.bits = d(23648), r.j = 0, r.fnc1first && (r.ver < r.qrcode_vR7x43 ? n[$++] = "0101" : n[$++] = "101", r.addtobits()), r.abort = !1;
			for (var el = 0, tl = r.seq.length - 1; el <= tl; el += 2) {
				r.i = el, r.mode = v(r.seq, r.i), n[$++] = v(v(r.qrcode_mids, r.ver), r.mode), r.addtobits(), r.chars = v(r.seq, r.i + 1);
				var nl = r.chars.length;
				if (r.mode == r.qrcode_K && (nl = ~~(nl / 2)), r.charslen = nl, r.mode != r.qrcode_E) {
					if (r.cclen = v(v(r.qrcode_cclens, r.ver), r.mode), r.charslen >= c(2, r.cclen)) {
						r.abort = !0;
						break;
					}
					n[$++] = r.charslen, n[$++] = r.cclen, r.tobin(), r.addtobits();
				}
				var rl = r[v(r.qrcode_encfuncs, r.mode)];
				if (n[$++] = r.chars, rl() === !0) break;
				r.addtobits();
			}
			if (r.abort) break;
			r.bits = S(r.bits, 0, r.j), x(r.msgbits, r.ver, r.bits);
			break;
		}
	}
	y(r.options, "debugbitseqs") && (n[$++] = "bwipp.debugbitseqs#27495", n[$++] = r.msgbits, V()), n[$++] = "eclval", T("LMQH", r.eclevel), $--;
	var il = n[--$];
	$--;
	var al = il.length;
	$--;
	var ol = n[--$];
	r[ol] = al;
	for (var sl = 0, cl = r.qrcode_metrics.length - 1; sl <= cl; sl += 1) {
		r.i = sl, r.m = v(r.qrcode_metrics, r.i), r.frmt = v(r.m, 0), r.vers = v(r.m, 1), r.vergrp = v(r.m, 2), r.verind = r.i - 44, r.rows = v(r.m, 3), r.cols = v(r.m, 4), r.asp2 = v(r.m, 5), r.asp3 = v(r.m, 6), r.nmod = v(r.m, 7), r.ncws = ~~(r.nmod / 8), r.rbit = r.nmod % 8, r.lc4b = !1, (j(r.vers, "M1") || j(r.vers, "M3")) && (r.ncws += 1, r.rbit = 0, r.lc4b = !0), r.ecws = v(v(r.m, 8), r.eclval), r.dcws = B(r.ncws - r.ecws);
		var ll = r.lc4b ? 4 : 0;
		if (r.dmod = B(r.dcws * 8 - ll), r.ecb1 = v(v(r.m, 9), r.eclval * 2), r.ecb2 = v(v(r.m, 9), r.eclval * 2 + 1), r.okay = !0, M(r.format, r.frmt) && (r.okay = !1), j(r.frmt, "micro") && r.fnc1first && (r.okay = !1), M(r.version, "unset") && M(r.version, r.vers) && (r.okay = !1), (r.ecb1 == -1 || r.ecb2 == -1) && (r.okay = !1), r.verbits = v(r.msgbits, r.vergrp), (r.verbits == -1 || r.verbits.length > r.dmod) && (r.okay = !1), r.term = S("000000000", 0, v(r.qrcode_termlens, r.vergrp)), r.okay) break;
	}
	if (r.okay || (n[$++] = "bwipp.qrcodeNoValidSymbol#27542", n[$++] = "Maximum length exceeded or invalid content", V()), r.format = r.frmt, r.version = r.vers, r.msgbits = r.verbits, !r.fixedeclevel) for (var ul = r.eclval + 1; ul <= 3; ul += 1) {
		r.eclval_ = ul, r.ecws_ = v(v(r.m, 8), r.eclval_), r.dcws_ = B(r.ncws - r.ecws_);
		var dl = r.lc4b ? 4 : 0;
		r.dmod_ = B(r.dcws_ * 8 - dl), r.ecb1_ = v(v(r.m, 9), r.eclval_ * 2), r.ecb2_ = v(v(r.m, 9), r.eclval_ * 2 + 1), r.okay = !0, (r.ecb1_ == -1 || r.ecb2_ == -1) && (r.okay = !1), r.msgbits.length > r.dmod_ && (r.okay = !1), r.okay && (r.eclval = r.eclval_, r.dcws = r.dcws_, r.dmod = r.dmod_, r.ecb1 = r.ecb1_, r.ecb2 = r.ecb2_);
	}
	r.dcpb = ~~(r.dcws / B(r.ecb1 + r.ecb2)), r.ecpb = ~~(r.ncws / B(r.ecb1 + r.ecb2)) - r.dcpb;
	var fl = r.term, pl = r.dmod, ml = r.msgbits, hl = r.term, gl = hl.length, _l = B(pl - ml.length);
	if (B(pl - ml.length) > hl.length) {
		var eu = gl;
		gl = _l, _l = eu;
	}
	r.term = S(fl, 0, _l);
	var tu = d(r.msgbits.length + r.term.length);
	C(tu, 0, r.msgbits), C(tu, r.msgbits.length, r.term), r.msgbits = tu, r.pad = d(r.dmod);
	for (var nu = 0, ru = r.pad.length - 1; nu <= ru; nu += 1) x(r.pad, nu, 48);
	C(r.pad, 0, r.msgbits), r.padnum = 0;
	for (var iu = r.lc4b ? 5 : 1, au = o(r.msgbits.length / 8) * 8, ou = B(r.dmod - iu); au <= ou; au += 8) C(r.pad, au, v(r.qrcode_padstrs, r.padnum)), r.padnum = (r.padnum + 1) % 2;
	r.cws = l(r.dcws);
	for (var su = 0, cu = r.cws.length - 1; su <= cu; su += 1) {
		r.c = su, r.bpcw = 8, r.lc4b && r.c == r.cws.length - 1 && (r.bpcw = 4), r.cwb = S(r.pad, r.c * 8, r.bpcw), r.cw = 0;
		for (var lu = 0, uu = r.bpcw - 1; lu <= uu; lu += 1) r.i = lu, r.cw = B(r.cw + c(2, r.bpcw - r.i - 1) * (v(r.cwb, r.i) - 48));
		x(r.cws, r.c, r.cw);
	}
	if (r.lc4b) {
		var du = r.cws, fu = r.cws;
		x(du, fu.length - 1, v(du, fu.length - 1) * 16);
	}
	y(r.options, "debugcws") && (n[$++] = "bwipp.debugcws#27621", n[$++] = r.cws, V()), n[$++] = "coeffs", n[$++] = r.ecpb, r.qrcode_coeffscachefetch();
	var pu = n[--$], mu = n[--$];
	r[mu] = pu, r.rscodes = function() {
		var e = n[--$];
		r.rscws = e, r.lfsr = l(r.ecpb);
		var t = r.rscws, i = r.coeffs, a = r.ecpb, o = r.lfsr;
		n[$++] = function() {
			var e = n[--$];
			n[$++] = v(r.rscws, e);
		}, n[$++] = t.length, n[$++] = i, n[$++] = a, n[$++] = o, n[$++] = r.qrcode_rsprod, ee(), n[$++] = r.lfsr;
	}, r.dcwsb = l(B(r.ecb1 + r.ecb2)), r.ecwsb = l(B(r.ecb1 + r.ecb2));
	for (var hu = 0, gu = r.ecb1 - 1; hu <= gu; hu += 1) {
		r.i = hu, x(r.dcwsb, r.i, S(r.cws, r.i * r.dcpb, r.dcpb));
		var _u = v(r.dcwsb, r.i);
		n[$++] = r.ecwsb, n[$++] = r.i, n[$++] = _u, r.rscodes();
		var ed = n[--$], td = n[--$];
		x(n[--$], td, ed);
	}
	for (var nd = 0, rd = r.ecb2 - 1; nd <= rd; nd += 1) {
		r.i = nd, x(r.dcwsb, B(r.ecb1 + r.i), S(r.cws, B(r.ecb1 * r.dcpb + r.i * (r.dcpb + 1)), r.dcpb + 1));
		var id = v(r.dcwsb, B(r.ecb1 + r.i));
		n[$++] = r.ecwsb, n[$++] = B(r.ecb1 + r.i), n[$++] = id, r.rscodes();
		var ad = n[--$], od = n[--$];
		x(n[--$], od, ad);
	}
	r.cws = l(r.ncws), r.cw = 0;
	for (var sd = 0, cd = r.dcpb; sd <= cd; sd += 1) {
		r.i = sd;
		for (var ld = 0, ud = B(r.ecb1 + r.ecb2) - 1; ld <= ud; ld += 1) r.j = ld, r.i < v(r.dcwsb, r.j).length && (x(r.cws, r.cw, v(v(r.dcwsb, r.j), r.i)), r.cw += 1);
	}
	for (var dd = 0, fd = r.ecpb - 1; dd <= fd; dd += 1) {
		r.i = dd;
		for (var pd = 0, md = B(r.ecb1 + r.ecb2) - 1; pd <= md; pd += 1) r.j = pd, x(r.cws, r.cw, v(v(r.ecwsb, r.j), r.i)), r.cw += 1;
	}
	if (r.rbit > 0 && (r.pad = l(r.cws.length + 1), C(r.pad, 0, r.cws), x(r.pad, r.pad.length - 1, 0), r.cws = r.pad), r.lc4b) {
		var hd = r.cws, gd = r.dcws;
		x(hd, gd - 1, s(v(hd, gd - 1) / 16));
		for (var _d = r.dcws - 1, ef = r.ncws - 2; _d <= ef; _d += 1) r.i = _d, x(r.cws, r.i, (v(r.cws, r.i) & 15) * 16), x(r.cws, r.i, s(v(r.cws, r.i + 1) / 16) & 15 | v(r.cws, r.i));
		x(r.cws, r.ncws - 1, (v(r.cws, r.ncws - 1) & 15) * 16);
	}
	y(r.options, "debugecc") && (n[$++] = "bwipp.debugecc#27711", n[$++] = r.cws, V()), n[$++] = 1e400;
	for (var tf = 0, nf = r.rows * r.cols; tf < nf; tf++) n[$++] = -1;
	if (r.pixs = l(), r.qmv = function() {
		var e = n[--$], t = n[--$];
		n[$++] = B(t + e * r.cols);
	}, j(r.format, "full")) for (var rf = 8, af = r.cols - 9; rf <= af; rf += 1) {
		r.i = rf, n[$++] = r.pixs, n[$++] = r.i, n[$++] = 6, r.qmv();
		var of = n[--$];
		x(n[--$], of, (r.i + 1) % 2), n[$++] = r.pixs, n[$++] = 6, n[$++] = r.i, r.qmv();
		var sf = n[--$];
		x(n[--$], sf, (r.i + 1) % 2);
	}
	if (j(r.format, "micro")) for (var cf = 8, lf = r.cols - 1; cf <= lf; cf += 1) {
		r.i = cf, n[$++] = r.pixs, n[$++] = r.i, n[$++] = 0, r.qmv();
		var uf = n[--$];
		x(n[--$], uf, (r.i + 1) % 2), n[$++] = r.pixs, n[$++] = 0, n[$++] = r.i, r.qmv();
		var df = n[--$];
		x(n[--$], df, (r.i + 1) % 2);
	}
	if (j(r.format, "rmqr")) {
		for (var ff = 3, pf = r.cols - 4; ff <= pf; ff += 1) {
			r.i = ff, n[$++] = r.pixs, n[$++] = r.i, n[$++] = 0, r.qmv();
			var mf = n[--$];
			x(n[--$], mf, (r.i + 1) % 2), n[$++] = r.pixs, n[$++] = r.i, n[$++] = r.rows - 1, r.qmv();
			var hf = n[--$];
			x(n[--$], hf, (r.i + 1) % 2);
		}
		for (var gf = 3, _f = r.rows - 4; gf <= _f; gf += 1) {
			r.i = gf, n[$++] = r.pixs, n[$++] = 0, n[$++] = r.i, r.qmv();
			var ep = n[--$];
			x(n[--$], ep, (r.i + 1) % 2), n[$++] = r.pixs, n[$++] = r.cols - 1, n[$++] = r.i, r.qmv();
			var tp = n[--$];
			x(n[--$], tp, (r.i + 1) % 2);
		}
		for (var np = r.asp2 - 1, rp = B(r.asp3 - r.asp2), ip = r.cols - 13; rp < 0 ? np >= ip : np <= ip; np += rp) {
			r.i = np;
			for (var ap = 3, op = r.rows - 4; ap <= op; ap += 1) {
				r.j = ap, n[$++] = r.pixs, n[$++] = r.i, n[$++] = r.j, r.qmv();
				var sp = n[--$];
				x(n[--$], sp, (r.j + 1) % 2);
			}
		}
	}
	r.fpats = v(r.qrcode_fpatmap, r.format);
	for (var cp = 0; cp <= 7; cp += 1) {
		r.y = cp;
		for (var lp = 0; lp <= 7; lp += 1) {
			if (r.x = lp, r.fpb0 = v(v(v(r.fpats, 0), r.y), r.x), r.fpb1 = v(v(v(r.fpats, 1), r.y), r.x), r.fpb2 = v(v(v(r.fpats, 2), r.y), r.x), r.fpb3 = v(v(v(r.fpats, 3), r.y), r.x), r.fpb0 != 9 && r.y < r.rows) {
				n[$++] = r.pixs, n[$++] = r.x, n[$++] = r.y, r.qmv();
				var up = n[--$];
				x(n[--$], up, r.fpb0);
			}
			if (r.fpb1 != 9) {
				n[$++] = r.pixs, n[$++] = B(r.cols - r.x) - 1, n[$++] = r.y, r.qmv();
				var dp = n[--$];
				x(n[--$], dp, r.fpb1);
			}
			if (r.fpb2 != 9) {
				n[$++] = r.pixs, n[$++] = r.x, n[$++] = B(r.rows - r.y) - 1, r.qmv();
				var fp = n[--$];
				x(n[--$], fp, r.fpb2);
			}
			if (r.fpb3 != 9) {
				n[$++] = r.pixs, n[$++] = B(r.cols - r.x) - 1, n[$++] = B(r.rows - r.y) - 1, r.qmv();
				var pp = n[--$];
				x(n[--$], pp, r.fpb3);
			}
		}
	}
	if (r.putalgnpat = function() {
		var e = n[--$];
		r.py = e;
		var t = n[--$];
		r.px = t;
		for (var i = 0; i <= 4; i += 1) {
			r.pb = i;
			for (var a = 0; a <= 4; a += 1) if (r.pa = a, r.algnb = v(v(r.algnpat, r.pb), r.pa), r.algnb != 9) {
				n[$++] = r.pixs, n[$++] = B(r.px + r.pa), n[$++] = B(r.py + r.pb), r.qmv();
				var o = n[--$];
				x(n[--$], o, r.algnb);
			}
		}
	}, j(r.format, "full")) {
		r.algnpat = r.qrcode_algnpatfull;
		for (var mp = r.asp2 - 2, hp = B(r.asp3 - r.asp2), gp = r.cols - 13; hp < 0 ? mp >= gp : mp <= gp; mp += hp) r.i = mp, n[$++] = r.i, n[$++] = 4, r.putalgnpat(), n[$++] = 4, n[$++] = r.i, r.putalgnpat();
		for (var _p = r.asp2 - 2, em = B(r.asp3 - r.asp2), tm = r.cols - 9; em < 0 ? _p >= tm : _p <= tm; _p += em) {
			r.x = _p;
			for (var nm = r.asp2 - 2, rm = B(r.asp3 - r.asp2), im = r.rows - 9; rm < 0 ? nm >= im : nm <= im; nm += rm) r.y = nm, n[$++] = r.x, n[$++] = r.y, r.putalgnpat();
		}
	}
	if (j(r.format, "rmqr")) {
		r.algnpat = r.qrcode_algnpatrmqr;
		for (var am = r.asp2 - 2, om = B(r.asp3 - r.asp2), sm = r.cols - 13; om < 0 ? am >= sm : am <= sm; am += om) r.i = am, n[$++] = r.i, n[$++] = 0, r.putalgnpat(), n[$++] = r.i, n[$++] = r.rows - 3, r.putalgnpat();
	}
	n[$++] = 1e400, E(v(r.qrcode_formatfimmap, r.format), function() {
		var e = n[--$];
		n[$++] = 1e400, E(e, function() {
			var e = n[--$];
			if (n[$++] = r.rows, n[$++] = r.cols, e() === !0) return !0;
			A(l(2));
		});
		var t = l();
		n[$++] = t;
	}), r.formatmap = l();
	for (var cm = r.formatmap, lm = 0, um = cm.length; lm < um; lm++) E(v(cm, lm), function() {
		k(n[--$]), r.qmv();
		var e = n[--$];
		x(r.pixs, e, 1);
	});
	if (j(r.format, "full") && r.cols >= 45) {
		n[$++] = 1e400;
		for (var dm = 0, fm = r.qrcode_vimmap.length; dm < fm; dm++) {
			var pm = v(r.qrcode_vimmap, dm);
			n[$++] = 1e400, E(pm, function() {
				var e = n[--$];
				if (n[$++] = r.cols, e() === !0) return !0;
				A(l(2));
			});
			var mm = l();
			n[$++] = mm;
		}
		r.versionmap = l();
	} else r.versionmap = l([]);
	for (var hm = r.versionmap, gm = 0, _m = hm.length; gm < _m; gm++) E(v(hm, gm), function() {
		k(n[--$]), r.qmv();
		var e = n[--$];
		x(r.pixs, e, 0);
	});
	if (j(r.format, "full")) {
		n[$++] = r.pixs, n[$++] = 8, n[$++] = r.rows - 8, r.qmv();
		var eh = n[--$];
		x(n[--$], eh, 0);
	}
	r.mask == -1 ? r.maskbits = v(r.qrcode_formatmaskbits, r.format) : (r.maskbits = l([v(v(r.qrcode_formatmaskbits, r.format), r.mask - 1)]), r.bestmaskval = r.mask - 1), r.nmasks = r.maskbits.length, r.masklayers = l(r.rows * r.cols);
	for (var th = 0, nh = r.rows - 1; th <= nh; th += 1) {
		r.j = th;
		for (var rh = 0, ih = r.cols - 1; rh <= ih; rh += 1) {
			r.i = rh, n[$++] = "pos", n[$++] = r.i, n[$++] = r.j, r.qmv();
			var ah = n[--$], oh = n[--$];
			r[oh] = ah;
			var sh = v(r.pixs, r.pos);
			if (n[$++] = r.masklayers, n[$++] = r.pos, n[$++] = sh, sh == -1) n[$ - 1] = v(r.funcpatlayers, r.j * 6 % 72 + r.i % 6);
			else {
				var ch = n[--$];
				n[$++] = ch * 255;
			}
			var lh = n[--$], uh = n[--$];
			x(n[--$], uh, lh);
		}
	}
	var dh = M(r.format, "rmqr") ? 1 : 2;
	for (r.posx = B(r.cols - dh), r.posy = r.rows - 1, r.dir = -1, r.col = 1, r.num = 0; !(r.posx < 0);) {
		n[$++] = "pos", n[$++] = r.posx, n[$++] = r.posy, r.qmv();
		var fh = n[--$], ph = n[--$];
		r[ph] = fh, v(r.pixs, r.pos) == -1 && (r.bit = z(v(r.cws, ~~(r.num / 8)), -(7 - r.num % 8)) & 1, x(r.masklayers, r.pos, v(r.masklayers, r.pos) ^ r.bit * 255), r.num += 1), r.col == 1 ? (r.col = 0, --r.posx) : (r.col = 1, r.posx += 1, r.posy = B(r.posy + r.dir), (r.posy < 0 || r.posy >= r.rows) && (r.dir *= -1, r.posy = B(r.posy + r.dir), r.posx -= 2, j(r.format, "full") && r.posx == 6 && --r.posx));
	}
	r.evalfulln1n3 = function() {
		var e = n[--$];
		r.scrle = e, n[$++] = "scr1", n[$++] = 0, E(r.scrle, function() {
			if (n[$ - 1] >= 5) {
				var e = n[--$], t = B(n[--$] + e) - 2;
				n[$++] = t, n[$++] = t;
			}
			$--;
		});
		var t = n[--$], i = n[--$];
		r[i] = t, r.scr3 = 0;
		for (var a = 3, o = r.scrle.length - 3; a <= o; a += 2) if (r.j = a, v(r.scrle, r.j) % 3 == 0) {
			r.fact = ~~(v(r.scrle, r.j) / 3);
			for (var s = S(r.scrle, r.j - 2, 5), c = 0, l = s.length; c < l; c++) n[$++] = v(s, c) == r.fact;
			var u = n[--$], d = n[--$];
			$--;
			var f = I(d, u), p = n[--$];
			n[--$] && p && f && (r.j == 3 || r.j + 4 >= r.scrle.length || v(r.scrle, r.j - 3) >= 4 || v(r.scrle, r.j + 3) >= 4) && (r.scr3 += 40);
		}
		n[$++] = r.scr1, n[$++] = r.scr3;
	}, r.evalfull = function() {
		var e = n[--$];
		r.sym = e, r.n1 = 0, r.n2 = 0, r.n3 = 0, r.rle = l(r.cols + 1), r.lastpairs = l(r.cols), r.thispairs = l(r.cols), r.colsadd1 = r.cols + 1, r.earlyexit = !1;
		for (var t = 0, i = r.cols - 1; t <= i; t += 1) {
			r.i = t, n[$++] = 1e400;
			var o = r.cols;
			n[$++] = 0, n[$++] = 0;
			for (var s = r.i, c = o, u = o * o - 1; c < 0 ? s >= u : s <= u; s += c) {
				var d = v(r.sym, s), f = n[--$];
				if (n[$++] = d, j(f, d)) {
					var p = n[--$];
					n[$ - 1] += 1, n[$++] = p;
				} else {
					var m = n[--$];
					n[$++] = 1, n[$++] = m;
				}
			}
			$--;
			var h = O() + 2;
			A(S(r.rle, 0, h - 2)), r.evalfulln1n3();
			var g = n[--$];
			r.n3 = B(g + r.n3);
			var _ = n[--$];
			r.n1 = B(_ + r.n1), $--, r.symrow = S(r.sym, r.i * r.cols, r.cols), n[$++] = 1e400;
			var y = r.symrow;
			n[$++] = 0, n[$++] = 0;
			for (var b = 0, x = y.length; b < x; b++) {
				var C = v(y, b), w = n[--$];
				if (n[$++] = C, j(w, C)) {
					var T = n[--$];
					n[$ - 1] += 1, n[$++] = T;
				} else {
					var M = n[--$];
					n[$++] = 1, n[$++] = M;
				}
			}
			$--;
			var N = O() + 2;
			A(S(r.rle, 0, N - 2)), r.evalfulln1n3();
			var P = n[--$];
			r.n3 = B(P + r.n3);
			var F = n[--$];
			r.n1 = B(F + r.n1), $--;
			var I = r.thispairs;
			r.thispairs = r.lastpairs, r.lastpairs = I;
			var L = v(r.symrow, 0) == 1 ? 0 : 1, R = r.symrow;
			n[$++] = L;
			for (var z = 0, V = R.length; z < V; z++) {
				var H = v(R, z), U = n[--$];
				n[$++] = B(U + H), n[$++] = H;
			}
			if ($--, A(r.thispairs), $--, r.i > 0) {
				n[$++] = 1e400, k(r.lastpairs), k(r.thispairs), n[$++] = r.n2;
				for (var W = 0, G = r.cols; W < G; W++) {
					var K = n[--$], q = n[--$];
					n[$++] = K, n[$++] = q;
					var J = n[$ - 1 - r.colsadd1];
					B(n[--$] + J) & 3 || (n[$ - 1] += 3);
				}
				var ee = n[--$];
				r.n2 = ee, D();
			}
			if (B(r.n1 + r.n2 + r.n3) >= r.bestscore) {
				r.earlyexit = !0;
				break;
			}
		}
		if (r.earlyexit) n[$++] = 999999999;
		else {
			n[$++] = "dark";
			var Y = 0;
			E(r.sym, function() {
				var e = n[--$];
				Y = B(Y + e);
			});
			var X = n[--$];
			r[X] = Y;
			var te = r.cols;
			r.n4 = ~~(a(r.dark * 100 / (te * te) - 50) / 5) * 10, n[$++] = B(r.n1 + r.n2 + r.n3 + r.n4);
		}
	}, r.evalmicro = function() {
		var e = n[--$];
		r.sym = e, r.dkrhs = 0, r.dkbot = 0;
		for (var t = 1, i = r.cols - 1; t <= i; t += 1) {
			r.i = t, n[$++] = "dkrhs", n[$++] = r.dkrhs, n[$++] = r.sym, n[$++] = r.cols - 1, n[$++] = r.i, r.qmv();
			var a = n[--$], o = v(n[--$], a), s = n[--$], c = n[--$];
			r[c] = B(s + o), n[$++] = "dkbot", n[$++] = r.dkbot, n[$++] = r.sym, n[$++] = r.i, n[$++] = r.cols - 1, r.qmv();
			var l = n[--$], u = v(n[--$], l), d = n[--$], f = n[--$];
			r[f] = B(d + u);
		}
		r.dkrhs <= r.dkbot ? n[$++] = -(r.dkrhs * 16 + r.dkbot) : n[$++] = -(r.dkbot * 16 + r.dkrhs);
	}, r.bestscore = 999999999;
	for (var mh = 0, hh = r.nmasks - 1; mh <= hh; mh += 1) {
		r.m = mh, r.maskbit = v(r.maskbits, r.m), r.masksym = l(r.rows * r.cols);
		for (var gh = 0, _h = r.rows * r.cols - 1; gh <= _h; gh += 1) r.i = gh, x(r.masksym, r.i, z(v(r.masklayers, r.i), -r.maskbit) & 1);
		if (r.nmasks != 1) {
			n[$++] = "score", n[$++] = r.masksym, j(r.format, "full") ? r.evalfull() : r.evalmicro();
			var eg = n[--$], tg = n[--$];
			r[tg] = eg, r.score < r.bestscore && (r.bestsym = r.masksym, r.bestmaskval = r.m, r.bestscore = r.score);
		} else r.bestsym = r.masksym;
	}
	if (r.pixs = r.bestsym, j(r.format, "full")) {
		n[$++] = r.pixs, n[$++] = 8, n[$++] = r.cols - 8, r.qmv();
		var ng = n[--$];
		x(n[--$], ng, 1);
	}
	if (j(r.format, "full")) {
		r.ecid = v(r.qrcode_ecidfull, r.eclval), r.fmtval = v(r.fmtvalsfull, r.ecid * 8 + r.bestmaskval);
		for (var rg = 0, ig = r.formatmap.length - 1; rg <= ig; rg += 1) r.i = rg, E(v(r.formatmap, r.i), function() {
			var e = n[--$];
			n[$++] = r.pixs, k(e), r.qmv();
			var t = n[--$];
			x(n[--$], t, z(r.fmtval, -(14 - r.i)) & 1);
		});
	}
	if (j(r.format, "micro")) {
		r.symid = v(v(r.qrcode_ecidmicrosym, ~~((r.cols - 11) / 2)), r.eclval), r.fmtval = v(r.fmtvalsmicro, r.symid * 4 + r.bestmaskval);
		for (var ag = 0, og = r.formatmap.length - 1; ag <= og; ag += 1) {
			r.i = ag;
			var sg = v(v(r.formatmap, r.i), 0);
			n[$++] = r.pixs, k(sg), r.qmv();
			var cg = n[--$];
			x(n[--$], cg, z(r.fmtval, -(14 - r.i)) & 1);
		}
	}
	if (j(r.format, "rmqr")) {
		r.fmtvalu = v(r.qrcode_ecidrmqr, r.eclval) * 32 + r.verind, r.fmtval1 = v(r.fmtvalsrmqr1, r.fmtvalu), r.fmtval2 = v(r.fmtvalsrmqr2, r.fmtvalu);
		for (var lg = 0, ug = r.formatmap.length - 1; lg <= ug; lg += 1) {
			r.i = lg;
			var dg = v(v(r.formatmap, r.i), 0);
			n[$++] = r.pixs, k(dg), r.qmv();
			var fg = n[--$];
			x(n[--$], fg, z(r.fmtval1, -(17 - r.i)) & 1);
			var pg = v(v(r.formatmap, r.i), 1);
			n[$++] = r.pixs, k(pg), r.qmv();
			var mg = n[--$];
			x(n[--$], mg, z(r.fmtval2, -(17 - r.i)) & 1);
		}
	}
	if (j(r.format, "full") && r.cols >= 45) {
		r.verval = v(r.vervals, ~~((r.cols - 17) / 4) - 7);
		for (var hg = 0, gg = r.versionmap.length - 1; hg <= gg; hg += 1) r.i = hg, E(v(r.versionmap, r.i), function() {
			var e = n[--$];
			n[$++] = r.pixs, k(e), r.qmv();
			var t = n[--$];
			x(n[--$], t, z(r.verval, -(17 - r.i)) & 1);
		});
	}
	n[$++] = 1e400, n[$++] = "ren", n[$++] = "renmatrix", n[$++] = "pixs", n[$++] = r.pixs, n[$++] = "pixx", n[$++] = r.cols, n[$++] = "pixy", n[$++] = r.rows, n[$++] = "height", n[$++] = r.rows * r.modunit / 72, n[$++] = "width", n[$++] = r.cols * r.modunit / 72, n[$++] = "borderleft", j(r.format, "full") ? n[$++] = 4 : n[$++] = 2, n[$++] = "borderright", j(r.format, "full") ? n[$++] = 4 : n[$++] = 2, n[$++] = "bordertop", j(r.format, "full") ? n[$++] = 4 : n[$++] = 2, n[$++] = "borderbottom", j(r.format, "full") ? n[$++] = 4 : n[$++] = 2, n[$++] = "opt", n[$++] = r.options;
	var _g = u();
	n[$++] = _g, r._render && me(), r = e;
}
function fe() {
	var e = n[--$];
	r.pixx = e, (r.guardwidth < 0 || r.guardwidth > 20) && (n[$++] = "bwipp.renderBadGuardwidth#41292", n[$++] = "guardwidth must be from 0 to 20", V()), (r.guardheight < 0 || r.guardheight > 20) && (n[$++] = "bwipp.renderBadGuardheight#41296", n[$++] = "guardheight must be from 0 to 20", V()), (r.guardleftpos < -50 || r.guardleftpos > 150) && (n[$++] = "bwipp.renderBadGuardleftpos#41300", n[$++] = "guardleftpos must be from -50 to 150", V()), (r.guardleftypos < -50 || r.guardleftypos > 150) && (n[$++] = "bwipp.renderBadGuardleftypos#41304", n[$++] = "guardleftypos must be from -50 to 150", V()), (r.guardrightpos < -50 || r.guardrightpos > 150) && (n[$++] = "bwipp.renderBadGuardrightpos#41308", n[$++] = "guardrightpos must be from -50 to 150", V()), (r.guardrightypos < -50 || r.guardrightypos > 150) && (n[$++] = "bwipp.renderBadGuardrightypos#41312", n[$++] = "guardrightypos must be from -50 to 150", V()), r.guardwhitespace && (Q.selectfont("OCR-B", r.guardheight * 2), r.guardleftpos != 0 && (Q.moveto(-r.guardleftpos - 2, B(r.guardleftypos - r.guardheight / 2 - 1.25)), Q.show("<", 0, 0)), r.guardrightpos != 0 && (Q.moveto(B(r.guardrightpos + r.pixx - r.guardwidth) - 1, B(r.guardrightypos - r.guardheight / 2 - 1.25)), Q.show(">", 0, 0)));
}
function pe() {
	if (!pe.globals) {
		var e = r;
		r = pe.globals = {}, r.rendertext_positions = /* @__PURE__ */ new Map([
			["forward", /* @__PURE__ */ new Map([
				["offleft", function() {
					n[$++] = B(-r.tw - r.nudge);
				}],
				["below", function() {
					n[$++] = B(-r.th - r.nudge);
				}],
				["left", function() {
					n[$++] = 0;
				}],
				["bottom", function() {
					n[$++] = 0;
				}],
				["xcenter", function() {
					n[$++] = B(r.pixx - r.tw) / 2;
				}],
				["ycenter", function() {
					n[$++] = B(r.pixy - r.th) / 2;
				}],
				["right", function() {
					n[$++] = B(r.pixx - r.tw);
				}],
				["top", function() {
					n[$++] = B(r.pixy - r.th);
				}],
				["offright", function() {
					n[$++] = B(r.pixx + r.nudge);
				}],
				["above", function() {
					n[$++] = B(r.pixy + r.nudge);
				}]
			])],
			["backward", /* @__PURE__ */ new Map([
				["offleft", function() {
					n[$++] = 0 - r.nudge;
				}],
				["below", function() {
					n[$++] = 0 - r.nudge;
				}],
				["left", function() {
					n[$++] = r.tw;
				}],
				["bottom", function() {
					n[$++] = r.th;
				}],
				["xcenter", function() {
					n[$++] = B(r.pixx + r.tw) / 2;
				}],
				["ycenter", function() {
					n[$++] = B(r.pixy + r.th) / 2;
				}],
				["right", function() {
					n[$++] = r.pixx;
				}],
				["top", function() {
					n[$++] = r.pixy;
				}],
				["offright", function() {
					n[$++] = B(r.pixx + r.tw + r.nudge);
				}],
				["above", function() {
					n[$++] = B(r.pixy + r.th + r.nudge);
				}]
			])],
			["upward", /* @__PURE__ */ new Map([
				["offleft", function() {
					n[$++] = 0 - r.nudge;
				}],
				["below", function() {
					n[$++] = B(-r.tw - r.nudge);
				}],
				["left", function() {
					n[$++] = r.th;
				}],
				["bottom", function() {
					n[$++] = 0;
				}],
				["xcenter", function() {
					n[$++] = B(r.pixx + r.th) / 2;
				}],
				["ycenter", function() {
					n[$++] = B(r.pixy - r.tw) / 2;
				}],
				["right", function() {
					n[$++] = r.pixx;
				}],
				["top", function() {
					n[$++] = B(r.pixy - r.tw);
				}],
				["offright", function() {
					n[$++] = B(r.pixx + r.th + r.nudge);
				}],
				["above", function() {
					n[$++] = B(r.pixy + r.nudge);
				}]
			])],
			["downward", /* @__PURE__ */ new Map([
				["offleft", function() {
					n[$++] = B(-r.th - r.nudge);
				}],
				["below", function() {
					n[$++] = 0 - r.nudge;
				}],
				["left", function() {
					n[$++] = 0;
				}],
				["bottom", function() {
					n[$++] = r.tw;
				}],
				["xcenter", function() {
					n[$++] = B(r.pixx - r.th) / 2;
				}],
				["ycenter", function() {
					n[$++] = B(r.pixy + r.tw) / 2;
				}],
				["right", function() {
					n[$++] = B(r.pixx - r.th);
				}],
				["top", function() {
					n[$++] = r.pixy;
				}],
				["offright", function() {
					n[$++] = B(r.pixx + r.nudge);
				}],
				["above", function() {
					n[$++] = B(r.pixy + r.tw + r.nudge);
				}]
			])]
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, pe.globals), function() {
		for (var e = n[--$], t = e.keys(), i = 0, a = e.size; i < a; i++) {
			var o = t.next().value;
			o && typeof o == "string" && (r[o] = e.get(o));
		}
	}();
	var t = n[--$];
	r.grp = t;
	var i = n[--$];
	r.pixy = i;
	var a = n[--$];
	r.pixx = a, r.makeerr = function() {
		var e = n[--$];
		r.makeerr_msg = e;
		var t = n[--$];
		if (r.makeerr_name = h(d(128), t), r.grp == 1) n[$++] = "text";
		else if (r.grp == 2) n[$++] = "extratext";
		else {
			var i = d(5);
			C(i, 0, "text"), x(i, 4, r.grp + 48), n[$++] = i;
		}
		var a = n[--$];
		r.makeerr_pfx = a;
		var o = d(r.makeerr_pfx.length + 6 + r.makeerr_name.length);
		C(o, 0, "bwipp."), C(o, 6, r.makeerr_pfx), C(o, r.makeerr_pfx.length + 6, r.makeerr_name);
		var s = d(r.makeerr_pfx.length + r.makeerr_msg.length);
		C(s, 0, r.makeerr_pfx), C(s, r.makeerr_pfx.length, r.makeerr_msg), n[$++] = o, n[$++] = s;
	}, r.positiontext = function() {
		var e = n[--$];
		r.th = e;
		var t = n[--$];
		r.tw = t, r.nudge = 1;
		var i = n[--$], a = v(r.rendertext_positions, i);
		n[$++] = a, n[$++] = a, f(4, -1), j(n[$ - 1], "center") && (n[$ - 1] = "xcenter");
		var o = n[--$];
		if (v(n[--$], o)() === !0) return !0;
		var s = n[--$], c = n[--$];
		n[$++] = s, n[$++] = c, f(3, -1), j(n[$ - 1], "center") && (n[$ - 1] = "ycenter");
		var l = n[--$];
		if (v(n[--$], l)() === !0) return !0;
	};
	for (var o = 0; o < 1; o++) {
		if (r.txt.length > 0 && j(r.xalign, "unset") && j(r.yalign, "unset") && r.content.length == 0) {
			M(r.color, "unset") && Q.setcolor(r.color), r.s = 0, r.fn = "", r.xoff = 0, r.yoff = 0;
			try {
				E(r.txt, function() {
					k(n[--$]);
					var e = n[$ - 1], t = n[$ - 2];
					if (e != r.s || M(t, r.fn)) {
						if (n[$ - 1] <= 0) throw $ -= 5, 1e400;
						var i = n[--$], a = n[--$];
						r.s = i, r.fn = a, Q.selectfont(a, i);
						var o = Q.stringwidth("0");
						r.xoff = -(o.w / 2), Q.save(), Q.newpath(), Q.moveto(0, 0), Q.charpath("0", !1);
						var s = Q.pathbbox();
						Q.restore(), n[$++] = s.llx, n[$++] = s.lly, n[$++] = s.ury, n[$++] = s.urx, $--;
						var c = n[--$], l = n[--$];
						r.yoff = -(B(l + c) / 2), $--;
					} else $ -= 2;
					var u = n[--$], d = n[--$];
					Q.moveto(d, u), n[$ - 1].length == 1 && Q.rmoveto(r.xoff, r.yoff);
					var f = n[--$];
					Q.show(f, 0, 0);
				}), n[$++] = !1;
			} catch {
				n[$++] = !0;
			}
			if (n[--$]) {
				n[$++] = "bwipp.fontTooSmall#41453", n[$++] = "The font size is too small", n[$++] = !1;
				break;
			}
			n[$++] = !0;
			break;
		}
		if (r.content.length == 0 && r.txt.length > 0) {
			n[$++] = 1e400, E(r.txt, function() {
				E(v(n[--$], 0));
			}), r.txtchars = l(), r.tstr = d(r.txtchars.length);
			for (var s = 0, c = r.txtchars.length - 1; s <= c; s += 1) x(r.tstr, s, v(r.txtchars, s));
			r.content = r.tstr;
		}
		if (r.content.length == 0) {
			n[$++] = !0;
			break;
		}
		if (r.subspace.length != 0 && r.subspace.length != 1) {
			n[$++] = "subspaceBad", n[$++] = "subspace option must be a single character", r.makeerr(), n[$++] = !1;
			break;
		}
		if (r.subspace.length != 0) for (var u = 0, p = r.content.length - 1; u <= p; u += 1) {
			var m = S(r.content, u, 1);
			if (n[$++] = u, T(r.subspace, m), n[--$]) {
				$--, $--;
				var g = n[$ - 2];
				x(r.content, g, 32);
			}
			$ -= 2;
		}
		if (r.split.length != 0 && r.content.length != 0) {
			if (r.split.length != 1) {
				n[$++] = "splitBad", n[$++] = "split option must be a single character", r.makeerr(), n[$++] = !1;
				break;
			}
			for (n[$++] = 1e400, n[$++] = r.content; T(n[--$], r.split), n[--$];) {
				var _ = n[--$];
				$--;
				var y = n[--$];
				n[$++] = _, n[$++] = y;
			}
			r.textlines = l();
		} else r.textlines = l([r.content]);
		if (M(r.color, "unset") && Q.setcolor(r.color), Q.selectfont(r.font, r.size), r.content.length == 0) n[$++] = 0;
		else {
			Q.save(), Q.newpath(), Q.moveto(0, 0), Q.charpath("0", !1);
			var b = Q.pathbbox();
			Q.restore(), n[$++] = b.ury;
		}
		var w = n[--$];
		r.textascent = w;
		var D = r.textlines;
		n[$++] = "textwidth", n[$++] = 0;
		for (var O = 0, A = D.length; O < A; O++) {
			var P = Q.stringwidth(v(D, O)), F = n[--$], I = P.w;
			if (F < P.w) {
				var L = I;
				I = F, F = L;
			}
			n[$++] = F;
		}
		var R = n[--$], z = n[--$];
		r[z] = B(R + (r.content.length - 1) * r.gaps);
		var V = r.textlines.length;
		if (r.textheight = B(V * r.textascent + (V - 1) * r.linegaps), j(r.xalign, "unset") && (r.xalign = "center"), j(r.yalign, "unset") && (r.yalign = "below"), j(r.xalign, "justify")) {
			if (M(r.direction, "forward") && M(r.direction, "backward")) {
				n[$++] = "xjustify", n[$++] = "xalign=justify requires forward or backward text", r.makeerr(), n[$++] = !1;
				break;
			}
			if (N(r.textwidth, r.pixx) && r.content.length > 1) {
				r.gaps = B(r.pixx - r.textwidth) / (r.content.length - 1);
				var H = j(r.direction, "forward") ? "left" : "right";
				r.xalign = H;
			} else r.gaps = 0, r.xalign = "center";
		}
		if (j(r.yalign, "justify")) {
			if (M(r.direction, "upward") && M(r.direction, "downward")) {
				n[$++] = "yjustify", n[$++] = "yalign=justify requires upward or downward text", r.makeerr(), n[$++] = !1;
				break;
			}
			if (N(r.textwidth, r.pixy) && r.content.length > 1) {
				r.gaps = B(r.pixy - r.textwidth) / (r.content.length - 1);
				var U = j(r.direction, "upward") ? "bottom" : "top";
				r.yalign = U;
			} else r.gaps = 0, r.yalign = "center";
		}
		n[$++] = r.xalign, n[$++] = r.yalign, n[$++] = r.direction, n[$++] = r.textwidth, n[$++] = r.textheight, r.positiontext();
		var W = n[--$], G = n[--$];
		Q.moveto(G, W), Q.rmoveto(r.xoffset, r.yoffset), Q.save();
		var K = /* @__PURE__ */ new Map([
			["forward", 0],
			["upward", 90],
			["backward", 180],
			["downward", 270]
		]);
		Q.rotate(v(K, r.direction));
		var q = Q.currpos();
		Q.translate(q.x, q.y);
		for (var J = 0, ee = r.textlines.length - 1; J <= ee; J += 1) {
			r.i = J, Q.moveto(0, 0 + B(r.textascent + r.linegaps) * r.i);
			var Y = r.textlines;
			Q.show(v(Y, Y.length - r.i - 1), r.gaps, 0);
		}
		Q.restore(), n[$++] = !0;
		break;
	}
	r = e;
}
function Z() {
	if (r.bwipjs_rawstack) r.bwipjs_rawstack.push(n[--$]);
	else {
		if (!Z.globals) {
			var e = r;
			r = Z.globals = {}, r.renlinear_xalignopts = /* @__PURE__ */ new Map([
				["offleft", "offleft"],
				["left", "left"],
				["center", "center"],
				["right", "right"],
				["offright", "offright"],
				["justify", "justify"]
			]), r.renlinear_yalignopts = /* @__PURE__ */ new Map([
				["above", "above"],
				["top", "top"],
				["center", "center"],
				["bottom", "bottom"],
				["below", "below"],
				["justify", "justify"]
			]), r.renlinear_directionoptions = /* @__PURE__ */ new Map([
				["forward", "forward"],
				["backward", "backward"],
				["upward", "upward"],
				["downward", "downward"]
			]), r = e;
		}
		var e = r;
		r = Object.assign({}, r, Z.globals), r.sbs = l([]), r.bhs = l([]), r.bbs = l([]), r.txt = l([]), U(), r.text1xalign = "unset", r.text1yalign = "unset", r.includetext = !1, r.barcolor = "unset", r.bordercolor = "unset", r.inkspread = null, r.width = 0, r.barratio = 1, r.spaceratio = 1, r.showborder = !1, r.showbearer = !1, r.borderleft = 10, r.borderright = 10, r.bordertop = 1, r.borderbottom = 1, r.borderwidth = .5, r.guardwhitespace = !1, r.guardleftpos = 0, r.guardleftypos = 0, r.guardrightpos = 0, r.guardrightypos = 0, r.guardwidth = 5, r.guardheight = 7, E(n[--$], function() {
			var e = n[--$], t = n[--$];
			r[t] = e;
		}), n[$++] = r.opt, b(r, "opt"), n[$++] = null, K(), n[$ - 1] = "textopts", W();
		var t = n[--$], i = n[--$];
		r[i] = t;
		for (var a = 1; a <= 9; a += 1) {
			r.textgrp = a;
			var o = v(r.textopts, r.textgrp - 1);
			n[$++] = r.textgrp, n[$++] = o, he(), n[--$] || V();
		}
		if ((r.inkspread < -1 || r.inkspread > 1) && (n[$++] = "bwipp.renlinearBadInkspread#41668", n[$++] = "inkspread must be from -1 to 1", V()), (r.borderleft < -1 || r.borderleft > 50) && (n[$++] = "bwipp.renlinearBadBorderleft#41672", n[$++] = "borderleft must be from -1 to 50", V()), (r.borderright < -1 || r.borderright > 50) && (n[$++] = "bwipp.renlinearBadBorderright#41676", n[$++] = "borderright must be from -1 to 50", V()), (r.bordertop < -1 || r.bordertop > 50) && (n[$++] = "bwipp.renlinearBadBordertop#41680", n[$++] = "bordertop must be from -1 to 50", V()), (r.borderbottom < -1 || r.borderbottom > 50) && (n[$++] = "bwipp.renlinearBadBorderbottom#41684", n[$++] = "borderbottom must be from -1 to 50", V()), (r.borderwidth < 0 || r.borderwidth > 10) && (n[$++] = "bwipp.renlinearBadBorderwidth#41688", n[$++] = "borderwidth must be from 0 to 10", V()), (r.barratio < .1 || r.barratio > 5) && (n[$++] = "bwipp.renlinearBadBarratio#41692", n[$++] = "barratio must be from 0.1 to 5", V()), (r.spaceratio < .1 || r.spaceratio > 5) && (n[$++] = "bwipp.renlinearBadSpaceratio#41696", n[$++] = "spaceratio must be from 0.1 to 5", V()), r.width != 0 && (r.width < .01 || r.width > 20) && (n[$++] = "bwipp.renlinearBadWidth#41700", n[$++] = "width must be 0 or from 0.01 to 20", V()), (r.guardwidth < 0 || r.guardwidth > 20) && (n[$++] = "bwipp.renlinearBadGuardwidth#41704", n[$++] = "guardwidth must be from 0 to 20", V()), (r.guardheight < 0 || r.guardheight > 20) && (n[$++] = "bwipp.renlinearBadGuardheight#41708", n[$++] = "guardheight must be from 0 to 20", V()), (r.guardleftpos < -50 || r.guardleftpos > 150) && (n[$++] = "bwipp.renlinearBadGuardleftpos#41712", n[$++] = "guardleftpos must be from -50 to 150", V()), (r.guardleftypos < -50 || r.guardleftypos > 150) && (n[$++] = "bwipp.renlinearBadGuardleftypos#41716", n[$++] = "guardleftypos must be from -50 to 150", V()), (r.guardrightpos < -50 || r.guardrightpos > 150) && (n[$++] = "bwipp.renlinearBadGuardrightpos#41720", n[$++] = "guardrightpos must be from -50 to 150", V()), (r.guardrightypos < -50 || r.guardrightypos > 150) && (n[$++] = "bwipp.renlinearBadGuardrightypos#41724", n[$++] = "guardrightypos must be from -50 to 150", V()), r.sbs.length != 0) {
			var s = r.sbs;
			n[$++] = ~~((s.length + 1) / 2), (r.bhs.length < ~~((s.length + 1) / 2) || r.bbs.length < ~~((s.length + 1) / 2)) && (n[$ - 1] = "bwipp.renlinearBadBarHeightArrays#41730", n[$++] = "The bar height and baseline arrays must be at least as long as the number of bars", V()), $--;
		}
		r.bars = l(~~((r.sbs.length + 1) / 2)), r.pixx = 0, r.pixy = 0;
		for (var c = 0, u = ~~((r.sbs.length + 1) / 2) * 2 - 2; c <= u; c += 1) r.i = c, r.i % 2 == 0 ? (r.d = B(v(r.sbs, r.i) * r.barratio - r.barratio) + 1, v(r.sbs, r.i) == 0 ? x(r.bars, ~~(r.i / 2), -1) : (r.h = v(r.bhs, ~~(r.i / 2)) * 72, r.c = B(r.d / 2 + r.pixx), r.y = v(r.bbs, ~~(r.i / 2)) * 72, r.w = B(r.d - r.inkspread), x(r.bars, ~~(r.i / 2), l([
			r.h,
			r.c,
			r.y,
			r.w
		])), B(r.h + r.y) > r.pixy && (r.pixy = B(r.h + r.y)))) : r.d = B(v(r.sbs, r.i) * r.spaceratio - r.spaceratio) + 1, r.pixx = B(r.pixx + r.d);
		Q.save();
		var d = Q.currpos();
		if (Q.translate(d.x, d.y), r.width != 0 && Q.scale(r.width * 72 / r.pixx, 1), r.tl = l([-B(r.borderleft + r.borderwidth / 2), B(r.pixy + r.bordertop + r.borderwidth / 2)]), r.tr = l([B(r.pixx + r.borderright + r.borderwidth / 2), B(r.pixy + r.bordertop + r.borderwidth / 2)]), r.bl = l([-B(r.borderleft + r.borderwidth / 2), -B(r.borderbottom + r.borderwidth / 2)]), r.br = l([B(r.pixx + r.borderright + r.borderwidth / 2), -B(r.borderbottom + r.borderwidth / 2)]), r.showbearer) {
			Q.save(), Q.newpath(), k(r.bl);
			var p = n[--$], m = n[--$];
			Q.moveto(m, p), k(r.br);
			var h = n[--$], g = n[--$];
			Q.lineto(g, h), k(r.tl);
			var _ = n[--$], y = n[--$];
			Q.moveto(y, _), k(r.tr);
			var S = n[--$], C = n[--$];
			Q.lineto(C, S), M(r.bordercolor, "unset") && Q.setcolor(r.bordercolor), Q.setlinewidth(B(r.borderwidth - r.inkspread * 2)), Q.stroke(), Q.restore();
		} else if (r.showborder) {
			Q.save(), Q.newpath(), k(r.bl);
			var w = n[--$], T = n[--$];
			Q.moveto(T, w);
			for (var D = l([
				r.br,
				r.tr,
				r.tl
			]), O = 0, A = D.length; O < A; O++) {
				k(v(D, O));
				var j = n[--$], N = n[--$];
				Q.lineto(N, j);
			}
			Q.closepath(), M(r.bordercolor, "unset") && Q.setcolor(r.bordercolor), Q.setlinewidth(r.borderwidth), Q.stroke(), Q.restore();
		}
		Q.save(), M(r.barcolor, "unset") && Q.setcolor(r.barcolor);
		for (var P = r.bars, F = 0, I = P.length; F < I; F++) {
			var L = v(P, F);
			if (n[$++] = L, L != -1) {
				k(n[--$]), Q.newpath();
				var R = n[--$];
				Q.setlinewidth(R);
				var z = n[--$], H = n[--$];
				Q.moveto(H, z);
				var G = n[--$];
				Q.rlineto(0, G), Q.stroke();
			} else $--;
		}
		Q.restore();
		for (var q = 1; q <= 9; q += 1) if (r.textgrp = q, v(v(r.textopts, r.textgrp - 1), "").length != 0 || r.textgrp == 1 && r.txt.length > 0 && r.includetext) {
			var J = v(r.textopts, r.textgrp - 1);
			x(J, "content", v(J, "")), n[$++] = J, x(J, "txt", r.textgrp == 1 ? r.txt : l([])), n[$++] = r.pixx, n[$++] = r.pixy, n[$++] = r.textgrp, f(4, -1), pe(), n[--$] || (Q.restore(), V());
		}
		n[$++] = r.pixx, fe(), Q.restore(), r = e;
	}
}
function me() {
	if (r.bwipjs_rawstack) r.bwipjs_rawstack.push(n[--$]);
	else {
		if (!me.globals) {
			var e = r;
			r = me.globals = {}, r.renmatrix_xalignopts = /* @__PURE__ */ new Map([
				["offleft", "offleft"],
				["left", "left"],
				["center", "center"],
				["right", "right"],
				["offright", "offright"],
				["justify", "justify"]
			]), r.renmatrix_yalignopts = /* @__PURE__ */ new Map([
				["above", "above"],
				["top", "top"],
				["center", "center"],
				["bottom", "bottom"],
				["below", "below"],
				["justify", "justify"]
			]), r.renmatrix_directionoptions = /* @__PURE__ */ new Map([
				["forward", "forward"],
				["backward", "backward"],
				["upward", "upward"],
				["downward", "downward"]
			]), r = e;
		}
		var e = r;
		r = Object.assign({}, r, me.globals), r.width = 1, r.height = 1, r.barcolor = "unset", r.bordercolor = "unset", r.colormap = "unset", r.dotty = !1, r.inkspread = null, r.inkspreadh = null, r.inkspreadv = null, r.txt = l([]), U(), r.text1xalign = "unset", r.text1yalign = "unset", r.includetext = !1, r.showborder = !1, r.borderleft = 0, r.borderright = 0, r.bordertop = 0, r.borderbottom = 0, r.borderwidth = .5, r.guardwhitespace = !1, r.guardleftpos = 0, r.guardleftypos = 0, r.guardrightpos = 0, r.guardrightypos = 0, r.guardwidth = 5, r.guardheight = 7, E(n[--$], function() {
			var e = n[--$], t = n[--$];
			r[t] = e;
		}), n[$++] = r.opt, b(r, "opt"), n[$++] = null, K(), n[$ - 1] = "textopts", W();
		var t = n[--$], i = n[--$];
		if (r[i] = t, r.inkspread ?? (r.inkspread = 0), r.inkspreadh ?? (r.inkspreadh = r.inkspread), r.inkspreadv ?? (r.inkspreadv = r.inkspread), !y(r, "rowheights")) {
			n[$++] = 1e400;
			for (var a = 0, o = r.pixy; a < o; a++) n[$++] = 1;
			r.rowheights = l();
		}
		r.bufnew = l(r.pixx * r.pixy), r.bufoff = 0, r.pixoff = 0;
		for (var s = r.rowheights, c = 0, u = s.length; c < u; c++) {
			for (var d = 0, f = v(s, c); d < f; d++) C(r.bufnew, r.bufoff, S(r.pixs, r.pixoff, r.pixx)), r.bufoff += r.pixx;
			r.pixoff += r.pixx;
		}
		r.pixs = r.bufnew;
		for (var p = 1; p <= 9; p += 1) {
			r.textgrp = p;
			var m = v(r.textopts, r.textgrp - 1);
			n[$++] = r.textgrp, n[$++] = m, he(), n[--$] || V();
		}
		(r.inkspread < -1 || r.inkspread > 1) && (n[$++] = "bwipp.renmatrixBadInkspread#41948", n[$++] = "inkspread must be from -1 to 1", V()), (r.inkspreadh < -1 || r.inkspreadh > 1) && (n[$++] = "bwipp.renmatrixBadInkspreadh#41952", n[$++] = "inkspreadh must be from -1 to 1", V()), (r.inkspreadv < -1 || r.inkspreadv > 1) && (n[$++] = "bwipp.renmatrixBadInkspreadv#41956", n[$++] = "inkspreadv must be from -1 to 1", V()), (r.borderleft < -1 || r.borderleft > 50) && (n[$++] = "bwipp.renmatrixBadBorderleft#41960", n[$++] = "borderleft must be from -1 to 50", V()), (r.borderright < -1 || r.borderright > 50) && (n[$++] = "bwipp.renmatrixBadBorderright#41964", n[$++] = "borderright must be from -1 to 50", V()), (r.bordertop < -1 || r.bordertop > 50) && (n[$++] = "bwipp.renmatrixBadBordertop#41968", n[$++] = "bordertop must be from -1 to 50", V()), (r.borderbottom < -1 || r.borderbottom > 50) && (n[$++] = "bwipp.renmatrixBadBorderbottom#41972", n[$++] = "borderbottom must be from -1 to 50", V()), (r.borderwidth < 0 || r.borderwidth > 10) && (n[$++] = "bwipp.renmatrixBadBorderwidth#41976", n[$++] = "borderwidth must be from 0 to 10", V()), (r.width < .01 || r.width > 50) && (n[$++] = "bwipp.renmatrixBadWidth#41980", n[$++] = "width must be from 0.01 to 50", V()), (r.height < .01 || r.height > 50) && (n[$++] = "bwipp.renmatrixBadHeight#41984", n[$++] = "height must be from 0.01 to 50", V()), (r.pixx <= 0 || r.pixy <= 0) && (n[$++] = "bwipp.renmatrixBadDimensions#41988", n[$++] = "The symbol dimensions must be positive", V()), r.pixs.length < r.pixx * r.pixy && (n[$++] = "bwipp.renmatrixBadPixelData#41992", n[$++] = "The pixel data is shorter than the symbol dimensions require", V()), r.xyget = function() {
			var e = n[--$], t = n[--$];
			n[$++] = v(r.pixs, B(t + e * r.pixx));
		}, r.drawlayerdots = function() {
			r.pixsorig = r.pixs;
			var e = n[--$];
			r.pixs = e, Q.newpath();
			for (var t = 0, i = r.pixs.length - 1; t <= i; t += 1) r.x = t % r.pixx, r.y = ~~(t / r.pixx), n[$++] = r.x, n[$++] = r.y, r.xyget(), n[--$] == 1 && (Q.moveto(B(r.x + .5), B(r.pixy - r.y - .5)), Q.arc(B(r.x + .5), B(r.pixy - r.y - .5), B(.5 - r.inkspread), 0, 360, 1));
			Q.fill(), r.pixs = r.pixsorig;
		}, Q.save();
		var h = Q.currpos();
		if (Q.translate(h.x, h.y), r.inkspread /= 2, r.inkspreadh /= 2, r.inkspreadv /= 2, Q.save(), Q.scale(r.width / r.pixx * 72, r.height / r.pixy * 72), r.showborder ? (r.tl = l([-B(r.borderleft + r.borderwidth / 2), B(r.pixy + r.bordertop + r.borderwidth / 2)]), r.tr = l([B(r.pixx + r.borderright + r.borderwidth / 2), B(r.pixy + r.bordertop + r.borderwidth / 2)]), r.bl = l([-B(r.borderleft + r.borderwidth / 2), -B(r.borderbottom + r.borderwidth / 2)]), r.br = l([B(r.pixx + r.borderright + r.borderwidth / 2), -B(r.borderbottom + r.borderwidth / 2)])) : (r.tl = l([B(-r.borderleft + r.inkspread), B(r.pixy + r.bordertop - r.inkspread)]), r.tr = l([B(r.pixx + r.borderright - r.inkspread), B(r.pixy + r.bordertop - r.inkspread)]), r.bl = l([B(-r.borderleft + r.inkspread), B(-r.borderbottom + r.inkspread)]), r.br = l([B(r.pixx + r.borderright - r.inkspread), B(-r.borderbottom + r.inkspread)])), r.showborder) {
			Q.save(), Q.newpath(), k(r.bl);
			var g = n[--$], _ = n[--$];
			Q.moveto(_, g);
			for (var w = l([
				r.br,
				r.tr,
				r.tl
			]), T = 0, D = w.length; T < D; T++) {
				k(v(w, T));
				var O = n[--$], A = n[--$];
				Q.lineto(A, O);
			}
			Q.closepath(), M(r.bordercolor, "unset") && Q.setcolor(r.bordercolor), Q.setlinewidth(B(r.borderwidth - r.inkspread * 2)), Q.stroke(), Q.restore();
		}
		j(r.colormap, "unset") && (r.colormap = /* @__PURE__ */ new Map([[1, r.barcolor]]));
		for (var N = r.colormap, P = N.size, F = N.keys(), I = 0; I < P; I++) {
			var L = F.next().value, R = N.get(L);
			if (n[$++] = L, n[$++] = R, M(R, "unset")) {
				var z = n[--$];
				Q.setcolor(z);
			} else $--;
			var H = n[--$];
			r.key = H;
			for (var G = [], q = r.pixs, J = 0, ee = q.length; J < ee; J++) G[J] = +!!j(v(q, J), r.key);
			if (G = l(G), n[$++] = G, r.dotty) r.drawlayerdots();
			else {
				var Y = n[--$];
				Q.drawlayer(Y, r.pixx, r.pixy, r.inkspreadh, r.inkspreadv);
			}
		}
		Q.restore();
		for (var X = 1; X <= 9; X += 1) if (r.textgrp = X, v(v(r.textopts, r.textgrp - 1), "").length != 0 || r.textgrp == 1 && r.txt.length > 0 && r.includetext) {
			var te = v(r.textopts, r.textgrp - 1);
			x(te, "txt", r.txt), x(te, "content", v(te, "")), n[$++] = r.width * 72, n[$++] = r.height * 72, n[$++] = r.textgrp, n[$++] = te, pe(), n[--$] || (Q.restore(), V());
		}
		n[$++] = r.width * 72, fe(), Q.restore(), r = e;
	}
}
function he() {
	if (!he.globals) {
		var e = r;
		r = he.globals = {}, r.validatetext_xalignopts = /* @__PURE__ */ new Map([
			["offleft", "offleft"],
			["left", "left"],
			["center", "center"],
			["right", "right"],
			["offright", "offright"],
			["justify", "justify"]
		]), r.validatetext_yalignopts = /* @__PURE__ */ new Map([
			["above", "above"],
			["top", "top"],
			["center", "center"],
			["bottom", "bottom"],
			["below", "below"],
			["justify", "justify"]
		]), r.validatetext_directionoptions = /* @__PURE__ */ new Map([
			["forward", "forward"],
			["backward", "backward"],
			["upward", "upward"],
			["downward", "downward"]
		]), r = e;
	}
	var e = r;
	r = Object.assign({}, r, he.globals);
	var t = n[--$];
	r.td = t;
	var i = n[--$];
	if (r.grp = i, n[$++] = "pfx", r.grp == 1) n[$++] = "text";
	else if (r.grp == 2) n[$++] = "extratext";
	else {
		var a = d(5);
		C(a, 0, "text"), x(a, 4, r.grp + 48), n[$++] = a;
	}
	var o = n[--$], s = n[--$];
	r[s] = o, r.mkerr = function() {
		var e = n[--$];
		r.msgtail = e;
		var t = n[--$];
		r.prop = h(d(128), t);
		var i = d(r.pfx.length + 9 + r.prop.length);
		C(i, 0, "bwipp."), C(i, 6, r.pfx), C(i, r.pfx.length + 6, "Bad"), C(i, r.pfx.length + 9, r.prop);
		var a = d(r.pfx.length + r.prop.length + r.msgtail.length);
		C(a, 0, r.pfx), C(a, r.pfx.length, r.prop), C(a, r.pfx.length + r.prop.length, r.msgtail), n[$++] = i, n[$++] = a;
	};
	for (var c = 0; c < 1; c++) {
		var l = v(r.td, "xalign");
		if (n[$++] = l, M(l, "unset")) {
			var u = n[--$];
			if (!y(r.validatetext_xalignopts, u)) {
				n[$++] = "xalign", n[$++] = " must be offleft, left, center, right, offright or justify", r.mkerr(), n[$++] = !1;
				break;
			}
		} else $--;
		var f = v(r.td, "yalign");
		if (n[$++] = f, M(f, "unset")) {
			var p = n[--$];
			if (!y(r.validatetext_yalignopts, p)) {
				n[$++] = "yalign", n[$++] = " must be above, top, center, bottom, below or justify", r.mkerr(), n[$++] = !1;
				break;
			}
		} else $--;
		if (!y(r.validatetext_directionoptions, v(r.td, "direction"))) {
			n[$++] = "direction", n[$++] = " must be forward, backward, upward or downward", r.mkerr(), n[$++] = !1;
			break;
		}
		var m = v(r.td, "size");
		if (m <= 0 || m >= 25) {
			n[$++] = "size", n[$++] = " must be greater than zero and less than 25", r.mkerr(), n[$++] = !1;
			break;
		}
		var g = v(r.td, "xoffset");
		if (g < -150 || g > 150) {
			n[$++] = "xoffset", n[$++] = " must be from -150 to 150", r.mkerr(), n[$++] = !1;
			break;
		}
		var _ = v(r.td, "yoffset");
		if (_ < -150 || _ > 150) {
			n[$++] = "yoffset", n[$++] = " must be from -150 to 150", r.mkerr(), n[$++] = !1;
			break;
		}
		var b = v(r.td, "gaps");
		if (b < -20 || b > 20) {
			n[$++] = "gaps", n[$++] = " must be from -20 to 20", r.mkerr(), n[$++] = !1;
			break;
		}
		var S = v(r.td, "linegaps");
		if (S < 0 || S > 20) {
			n[$++] = "linegaps", n[$++] = " must be from 0 to 20", r.mkerr(), n[$++] = !1;
			break;
		}
		n[$++] = !0;
		break;
	}
	r = e;
}
// ../../../node_modules/@bwip-js/browser/dist/bwip-js.mjs
function ge(e) {
	return e && /HTMLCanvasElement|OffscreenCanvas/.test(Object.getPrototypeOf(e).constructor.name);
}
function _e(e, t, i) {
	if (typeof t == "string") {
		var a = document.getElementById(t) || document.querySelector(t);
		if (!ge(a)) throw Error("bwipjs: `" + t + "`: not a canvas");
		t = i, i = nt(a);
	} else if (ge(t)) {
		var a = t;
		t = i, i = nt(a);
	} else if (typeof i == "string") {
		var a = document.getElementById(i) || document.querySelector(i);
		if (!ge(a)) throw Error("bwipjs: `" + i + "`: not a canvas");
		i = nt(a);
	} else if (ge(i)) i = nt(i);
	else if (!i || typeof i != "object" || !i.init) throw Error("bwipjs: not a canvas or drawing object");
	return function(e, t, i) {
		var a = t.text;
		if (!a) throw ReferenceError("bwip-js: bar code text not specified.");
		(function(e) {
			var t = e.scale || 2, n = e.scaleX || t, r = e.scaleY || n;
			if (e.scaleX = n < 1 ? 2 : n, e.scaleY = r < 1 ? e.scaleX : r, e.paddingleft = f(e.paddingleft, e.paddingwidth, e.padding, n), e.paddingright = f(e.paddingright, e.paddingwidth, e.padding, n), e.paddingtop = f(e.paddingtop, e.paddingheight, e.padding, r), e.paddingbottom = f(e.paddingbottom, e.paddingheight, e.padding, r), e.backgroundcolor) {
				var i = "" + e.backgroundcolor;
				if (/^[0-9a-fA-F]{8}$/.test(i)) {
					var a = parseInt(i.substr(0, 2), 16) / 255, o = parseInt(i.substr(2, 2), 16) / 255, s = parseInt(i.substr(4, 2), 16) / 255, c = parseInt(i.substr(6, 2), 16) / 255, l = Math.floor((1 - a) * (1 - c) * 255).toString(16), u = Math.floor((1 - o) * (1 - c) * 255).toString(16), d = Math.floor((1 - s) * (1 - c) * 255).toString(16);
					e.backgroundcolor = (l.length == 1 ? "0" : "") + l + (u.length == 1 ? "0" : "") + u + (d.length == 1 ? "0" : "") + d;
				} else if (i[0] == "#" && (i = i.substr(1)), /^[0-9a-fA-F]{6}$/.test(i)) e.backgroundcolor = i;
				else if (/^[0-9a-fA-F]{3}$/.test(i)) e.backgroundcolor = i[0] + i[0] + i[1] + i[1] + i[2] + i[2];
				else throw Error("bwip-js: invalid backgroundcolor: " + e.backgroundcolor);
			}
			return e;
			function f(e, t, n, r) {
				var i = e == null ? t == null ? n | 0 : t | 0 : e | 0;
				return (i = i < 0 ? 0 : i > 999 ? 999 : i) * r | 0;
			}
		})(t), i.setopts && i.setopts(t);
		var o = t.scaleX, s = t.scaleY;
		t.rotate;
		var c = new tt(i), l = {};
		for (var u in t) et[u] || (l[u] = t[u]);
		return l.alttext && (l.includetext = !0), +l.height && e != le && (l.height = l.height / 25.4 || .5), +l.width && (l.width = l.width / 25.4 || 0), c.scale(o, s), function(e, t, i, a, o) {
			if (typeof i != "string") throw Error("bwipp.typeError: barcode text not a string (" + i + ")");
			if (typeof (a ||= {}) == "string") {
				var s = a.split(" ");
				a = {};
				for (var c = 0; c < s.length; c++) if (s[c]) {
					var l = s[c].indexOf("=");
					l == -1 ? s[c][0] == "!" ? a[s[c].substr(1)] = !1 : a[s[c]] = !0 : a[s[c].substr(0, l)] = s[c].substr(l + 1);
				}
			} else if (typeof a != "object" || a.constructor !== Object) throw Error("bwipp.typeError: options not an object");
			if (a.binarytext) {
				if (/[\u0100-\uffff]/.test(i)) throw Error("bwip-js: 16-bit chars not allowed with binarytext");
			} else /[\u0080-\uffff]/.test(i) && (i = unescape(encodeURIComponent(i)));
			a.dontdraw && (o = !0);
			var u = /* @__PURE__ */ new Map();
			for (var d in a) a.hasOwnProperty(d) && u.set(d, a[d]);
			return Q = e, n = [i, u], $ = 2, r = { bwipjs_rawstack: o ? [] : !1 }, t(), !r.bwipjs_rawstack || r.bwipjs_rawstack;
		}(c, e, a, l), c.render();
	}(e, t, i);
}
var et = {
	bcid: 1,
	text: 1,
	scale: 1,
	scaleX: 1,
	scaleY: 1,
	rotate: 1,
	padding: 1,
	paddingwidth: 1,
	paddingheight: 1,
	paddingtop: 1,
	paddingleft: 1,
	paddingright: 1,
	paddingbottom: 1,
	backgroundcolor: 1
}, tt = (function() {
	var e = Math.floor, t = Math.round, n = Math.ceil, r = Math.min, i = Math.max;
	function a(e) {
		if (this.constructor !== a) return new a(e);
		this.gstk = [], this.cmds = [], this.drawing = e, this.reset(), this.minx = this.miny = 1e400, this.maxx = this.maxy = -1e400;
	}
	return a.prototype.reset = function() {
		this.g_m0 = 1, this.g_m1 = 0, this.g_m2 = 0, this.g_m3 = 1, this.g_m4 = 0, this.g_m5 = 0, this.g_tsx = 1, this.g_tsy = 1, this.g_rot = 0, this.g_posx = 0, this.g_posy = 0, this.g_penw = 1, this.g_path = [], this.g_font = null, this.g_rgb = [
			0,
			0,
			0
		], this.g_clip = !1;
	}, a.prototype.save = function() {
		var e = {};
		for (var t in this) t.indexOf("g_") == 0 && (e[t] = n(this[t]));
		this.gstk.push(e);
		function n(e) {
			if (e instanceof Array) {
				for (var t = [], r = 0; r < e.length; r++) t[r] = n(e[r]);
				return t;
			}
			if (e instanceof Object) {
				var t = {};
				for (var i in e) t[i] = n(e[i]);
				return t;
			}
			return e;
		}
	}, a.prototype.restore = function() {
		if (!this.gstk.length) throw Error("grestore: stack underflow");
		var e = this.gstk.pop(), t = this;
		for (var n in this.g_clip && !e.g_clip && this.cmds.push(function() {
			t.drawing.unclip();
		}), e) this[n] = e[n];
	}, a.prototype.currpos = function() {
		return {
			x: (this.g_posx - this.g_m4) / this.g_tsx,
			y: (this.g_posy - this.g_m5) / this.g_tsy
		};
	}, a.prototype.currfont = function() {
		return this.g_font;
	}, a.prototype.rotate = function(e) {
		this.g_rot += e;
		var n = t(Math.cos(e * Math.PI / 180)), r = t(Math.sin(e * Math.PI / 180)), i = this.g_m0 * n + this.g_m2 * r, a = this.g_m1 * n + this.g_m3 * r, o = this.g_m0 * -r + this.g_m2 * n, s = this.g_m1 * -r + this.g_m3 * n;
		this.g_m0 = i, this.g_m1 = a, this.g_m2 = o, this.g_m3 = s;
	}, a.prototype.translate = function(e, t) {
		this.g_m4 += this.g_tsx * e, this.g_m5 += this.g_tsy * t;
	}, a.prototype.scale = function(e, t) {
		var n = this.g_tsx, r = this.g_tsy;
		this.g_tsx *= e, this.g_tsy *= t;
		var i = this.drawing.scale(this.g_tsx, this.g_tsy);
		i && i[0] && i[1] && (this.g_tsx = i[0], this.g_tsy = i[1]), this.g_m0 *= this.g_tsx / n, this.g_m1 *= this.g_tsx / n, this.g_m2 *= this.g_tsy / r, this.g_m3 *= this.g_tsy / r;
	}, a.prototype.setlinewidth = function(e) {
		this.g_penw = e;
	}, a.prototype.selectfont = function(e, t) {
		this.g_font = {
			FontName: this.jsstring(e),
			FontSize: +t
		};
	}, a.prototype.getfont = function() {
		return this.g_font.FontName;
	}, a.prototype.jsstring = function(e) {
		return e instanceof Uint8Array ? String.fromCharCode.apply(null, e) : "" + e;
	}, a.prototype.setcolor = function(e) {
		if (e instanceof Uint8Array && (e = this.jsstring(e)), e) {
			if (!/^(?:#?[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?|[0-9a-fA-F]{8})$/.test(e)) throw Error("bwip-js: invalid color: " + e);
			if (e[0] == "#" && (e = e.substr(1)), e.length == 3) {
				var n = parseInt(e[0], 16), r = parseInt(e[1], 16), i = parseInt(e[2], 16);
				this.g_rgb = [
					n << 4 | n,
					r << 4 | r,
					i << 4 | i
				];
			} else if (e.length == 6) {
				var n = parseInt(e.substr(0, 2), 16), r = parseInt(e.substr(2, 2), 16), i = parseInt(e.substr(4, 2), 16);
				this.g_rgb = [
					n,
					r,
					i
				];
			} else {
				var a = parseInt(e.substr(0, 2), 16) / 255, o = parseInt(e.substr(2, 2), 16) / 255, s = parseInt(e.substr(4, 2), 16) / 255, c = parseInt(e.substr(6, 2), 16) / 255, n = t((1 - a) * (1 - c) * 255), r = t((1 - o) * (1 - c) * 255), i = t((1 - s) * (1 - c) * 255);
				this.g_rgb = [
					n,
					r,
					i
				];
			}
		}
	}, a.prototype.setrgbcolor = function(e, t, n) {
		this.g_rgb = [
			e,
			t,
			n
		];
	}, a.prototype.getRGB = function() {
		var e = this.g_rgb[0].toString(16), t = this.g_rgb[1].toString(16), n = this.g_rgb[2].toString(16);
		return "00".substr(e.length) + e + "00".substr(t.length) + t + "00".substr(n.length) + n;
	}, a.prototype.newpath = function() {
		this.g_path = [];
	}, a.prototype.closepath = function() {
		var e = this.g_path, t = e.length;
		if (t) {
			for (var n = t - 1; n >= 0 && e[n].op == "l"; n--);
			if (++n < t - 1) {
				for (var r = [], i = 1e400, a = 1e400, o = -1e400, s = -1e400, c = n; c < t; c++) {
					var l = e[c];
					r.push([l.x0, l.y0]), i > l.x0 && (i = l.x0), o < l.x0 && (o = l.x0), a > l.y0 && (a = l.y0), s < l.y0 && (s = l.y0);
				}
				var l = e[t - 1], u = e[n];
				(l.x1 != u.x0 || l.y1 != u.y0) && (r.push([l.x1, l.y1]), i > l.x1 && (i = l.x1), o < l.x1 && (o = l.x1), a > l.y1 && (a = l.y1), s < l.y1 && (s = l.y1)), e.splice(n, t - n, {
					op: "p",
					x0: i,
					y0: a,
					x1: o,
					y1: s,
					poly: r
				});
			} else e.push({ op: "c" });
		}
	}, a.prototype.moveto = function(e, t) {
		this.g_posx = this.g_m0 * e + this.g_m2 * t + this.g_m4, this.g_posy = this.g_m1 * e + this.g_m3 * t + this.g_m5;
	}, a.prototype.rmoveto = function(e, t) {
		this.g_posx += this.g_m0 * e + this.g_m2 * t + this.g_m4, this.g_posy += this.g_m1 * e + this.g_m3 * t + this.g_m5;
	}, a.prototype.lineto = function(e, n) {
		var r = t(this.g_posx), i = t(this.g_posy);
		this.g_posx = this.g_m0 * e + this.g_m2 * n + this.g_m4, this.g_posy = this.g_m1 * e + this.g_m3 * n + this.g_m5;
		var a = t(this.g_posx), o = t(this.g_posy);
		this.g_path.push({
			op: "l",
			x0: r,
			y0: i,
			x1: a,
			y1: o
		});
	}, a.prototype.rlineto = function(e, n) {
		var r = t(this.g_posx), i = t(this.g_posy);
		this.g_posx += this.g_m0 * e + this.g_m2 * n + this.g_m4, this.g_posy += this.g_m1 * e + this.g_m3 * n + this.g_m5;
		var a = t(this.g_posx), o = t(this.g_posy);
		this.g_path.push({
			op: "l",
			x0: r,
			y0: i,
			x1: a,
			y1: o
		});
	}, a.prototype.arc = function(e, t, n, r, i, a) {
		if (r != i) {
			if (r != 0 && r != 360 || i != 0 && i != 360) throw Error("arc: not a full circle (" + r + "," + i + ")");
			var o = this.g_m0 * e + this.g_m2 * t + this.g_m4, s = this.g_m1 * e + this.g_m3 * t + this.g_m5, c = n * this.g_tsx, l = n * this.g_tsy;
			this.g_path.push({
				op: "e",
				x0: o - c,
				y0: s - l,
				x1: o + c,
				y1: s + l,
				x: o,
				y: s,
				rx: c,
				ry: l,
				sa: r,
				ea: i,
				ccw: a
			});
		}
	}, a.prototype.stringwidth = function(e) {
		var t = this.g_tsx, n = this.g_tsy, r = +this.g_font.FontSize || 10;
		e = this.toUCS2(this.jsstring(e));
		var i = this.drawing.measure(e, this.g_font.FontName, r * t, r * n);
		return {
			w: i.width / t,
			h: (i.ascent + i.descent) / n,
			a: i.ascent / n,
			d: i.descent / n
		};
	}, a.prototype.charpath = function(e, t) {
		var n = this.stringwidth(e);
		this.rlineto(0, n.a), this.rlineto(n.w, 0), this.rlineto(0, -n.h);
	}, a.prototype.pathbbox = function() {
		if (!this.g_path.length) throw Error("pathbbox: --nocurrentpoint--");
		for (var e = this.g_path, t = 1e400, n = 1e400, r = -1e400, i = -1e400, a = 0; a < e.length; a++) {
			var o = e[a];
			o.op != "c" && (o.x0 < o.x1 ? (t > o.x0 && (t = o.x0), r < o.x1 && (r = o.x1)) : (t > o.x1 && (t = o.x1), r < o.x0 && (r = o.x0)), o.y0 < o.y1 ? (n > o.y0 && (n = o.y0), i < o.y1 && (i = o.y1)) : (n > o.y1 && (n = o.y1), i < o.y0 && (i = o.y0)));
		}
		return {
			llx: (t - this.g_m4) / this.g_tsx,
			lly: (n - this.g_m5) / this.g_tsy,
			urx: (r - this.g_m4) / this.g_tsx,
			ury: (i - this.g_m5) / this.g_tsy
		};
	}, a.prototype.transform = function(e) {
		for (var t = this.minx, n = this.maxy, r = 0; r < e.length; r++) {
			var i = e[r];
			i[0] -= t, i[1] = n - i[1];
		}
	}, a.prototype.stroke = function() {
		var t = this.g_tsx, a = this.g_tsy, o = this.g_path, s = this.getRGB();
		this.g_path = [];
		for (var c = e(this.g_penw * t + .66), l = e(this.g_penw * a + .66), u = 0, d = 0, f = 0; f < o.length; f++) {
			var p = o[f];
			if (p.op == "l") {
				if (p.x0 != p.x1 && p.y0 != p.y1) throw Error("stroke: --not-orthogonal--");
				var m = p.x0, h = p.y0, g = p.x1, _ = p.y1, v = c / 2, y = l / 2;
				if (m > g) {
					var b = m;
					m = g, g = b;
				}
				if (h > _) {
					var b = h;
					h = _, _ = b;
				}
				m == g ? this.bbox(m - v, h, m + c - v - 1, _) : this.bbox(m, h - l + y + 1, g, _ + y), u++;
			} else if (p.op == "p") {
				var x = 1e400, S = 1e400, C = -1e400, w = -1e400, T = p.poly;
				if (T.length != 4) throw Error("stroke: --not-a-rect--");
				for (var f = 0, E = T.length - 1; f < T.length; E = f++) {
					var D = T[E][0], O = T[E][1], k = T[f][0], A = T[f][1];
					if (k != D && A != O) throw Error("stroke: --not-orthogonal--");
					k < x && (x = k), k > C && (C = k), A < S && (S = A), A > w && (w = A);
				}
				var v = n(c / 2), y = n(l / 2);
				this.bbox(x - v, S - y, C + v, w + y), d++;
			} else throw Error("stroke: --not-a-line--");
		}
		var j = this;
		this.cmds.push(function() {
			for (var e = n(c / 2), t = n(l / 2), a = c - e, u = l - t, d = 0; d < o.length; d++) {
				var f = o[d];
				if (f.op == "l") {
					var p = [[f.x0, f.y0], [f.x1, f.y1]];
					j.transform(p), j.drawing.line(p[0][0], p[0][1], p[1][0], p[1][1], f.x0 == f.x1 ? c : l, s), j.fill(s);
				} else {
					var p = f.poly;
					j.transform(p);
					var m = r(p[0][0], p[2][0]), h = i(p[0][0], p[2][0]), g = r(p[0][1], p[2][1]), _ = i(p[0][1], p[2][1]);
					j.drawing.polygon([
						[m - e, g - t],
						[m - e, _ + t + 1],
						[h + e + 1, _ + t + 1],
						[h + e + 1, g - t]
					]), j.drawing.polygon([
						[m + a, g + u],
						[h - a + 1, g + u],
						[h - a + 1, _ - u + 1],
						[m + a, _ - u + 1]
					]), j.drawing.fill(s);
				}
			}
		});
	}, a.prototype.fill = function() {
		var e = this.g_path, t = this.getRGB();
		this.g_path = [];
		for (var n = 0; n < e.length; n++) {
			var r = e[n];
			if (r.op == "p") {
				for (var i = 1e400, a = 1e400, o = -1e400, s = -1e400, c = r.poly, l = 0; l < c.length; l++) {
					var u = c[l][0], d = c[l][1];
					u < i && (i = u), u > o && (o = u), d < a && (a = d), d > s && (s = d);
				}
				this.bbox(i, a + 1, o - 1, s);
			} else if (r.op == "e") this.bbox(r.x - r.rx, r.y - r.ry, r.x + r.rx, r.y + r.ry);
			else throw Error("fill: --not-a-polygon--");
		}
		var f = this;
		this.cmds.push(function() {
			for (var n = 0; n < e.length; n++) {
				var r = e[n];
				if (r.op == "p") {
					var i = r.poly;
					f.transform(i), f.drawing.polygon(i);
				} else if (r.op == "e") {
					var i = [[r.x, r.y]];
					f.transform(i), f.drawing.ellipse(i[0][0], i[0][1], r.rx, r.ry, r.ccw);
				}
			}
			f.drawing.fill(t);
		});
	}, a.prototype.clip = function() {
		var e = this.g_path;
		this.g_path = [], this.g_clip = !0;
		var t = this;
		this.cmds.push(function() {
			for (var n = [], r = 0; r < e.length; r++) {
				var i = e[r];
				if (i.op == "p") {
					var a = i.poly;
					t.transform(a), n.push(a);
				} else throw Error("clip: only polygon regions supported");
			}
			t.drawing.clip(n);
		});
	}, a.prototype.drawlayer = function(e, t, n) {
		let r = function(e, t, n, r, i) {
			let a = Array(n + 1), o = 0;
			for (let r = n - 1; r >= 0; r--) {
				let n = new Uint8Array(t);
				for (let r = 0; r < t; r++) n[r] = +!!e[o + r];
				a[r] = n, o += t;
			}
			a[-1] = [], a[n] = [];
			let s = [];
			for (let e = 0; e < n; e++) {
				let n = 0;
				for (let r = 0; r < t; r++) !(n & 9) && a[e][r] == 1 ? s.push(c(r, e, [])) : (n & 5) == 1 && a[e][r] == 0 && s.push(l(r, e, [])), n = a[e][r];
			}
			return s;
			function c(e, t, n) {
				n.push([e + 0, t + 0]);
				let r = 2;
				for (;;) {
					if (a[t][e] & r) return n.pop(), n;
					a[t][e] |= r, r == 2 ? a[t][e + 1] & 1 ? (a[t - 1][e + 1] & 1 && (n.push([
						e + 1 - 0,
						t + 0,
						"H"
					]), r = 16), e++) : (n.push([
						e + 1 - 0,
						t + 0,
						"H"
					]), r = 4) : r == 4 ? a[t + 1][e] & 1 ? (a[t + 1][e + 1] & 1 && (n.push([
						e + 1 - 0,
						t + 1 - 0,
						"V"
					]), r = 2), t++) : (n.push([
						e + 1 - 0,
						t + 1 - 0,
						"V"
					]), r = 8) : r == 8 ? a[t][e - 1] & 1 ? (a[t + 1][e - 1] & 1 && (n.push([
						e + 0,
						t + 1 - 0,
						"H"
					]), r = 4), e--) : (n.push([
						e + 0,
						t + 1 - 0,
						"H"
					]), r = 16) : a[t - 1][e] & 1 ? (a[t - 1][e - 1] & 1 && (n.push([
						e + 0,
						t + 0,
						"V"
					]), r = 8), t--) : (n.push([
						e + 0,
						t + 0,
						"V"
					]), r = 2);
				}
			}
			function l(e, t, n) {
				n.push([+e, +t]);
				let r = 2;
				for (;;) {
					if (a[t][e] & r) return n.pop(), n;
					a[t][e] |= r, r == 2 ? a[t + 1][e] & 1 ? (n.push([+e, t + 1 + 0]), r = 4) : (a[t + 1][e - 1] & 1 || (n.push([+e, t + 1 + 0]), r = 16), t++) : r == 4 ? a[t][e + 1] & 1 ? (n.push([e + 1 + 0, t + 1 + 0]), r = 8) : (a[t + 1][e + 1] & 1 || (n.push([e + 1 + 0, t + 1 + 0]), r = 2), e++) : r == 8 ? a[t - 1][e] & 1 ? (n.push([e + 1 + 0, +t]), r = 16) : (a[t - 1][e + 1] & 1 || (n.push([e + 1 + 0, +t]), r = 4), t--) : a[t][e - 1] & 1 ? (n.push([+e, +t]), r = 2) : (a[t - 1][e - 1] & 1 || (n.push([+e, +t]), r = 8), e--);
				}
			}
		}(e, t, n);
		this.newpath();
		for (let e = 0, t = r.length; e < t; e++) {
			let t = r[e];
			this.moveto(t[0][0], t[0][1]);
			for (let e = 1, n = t.length; e < n; e++) {
				let n = t[e];
				this.lineto(n[0], n[1]);
			}
			this.closepath();
		}
		this.fill();
	}, a.prototype.showmaxicode = function(e) {
		var t = this.g_tsx, n = this.g_tsy, r = this.getRGB(), i = 1.04 * t * 100, a = i / 30 | 0;
		i - (a * 30 - 1) > 9 && a++;
		var o, s, c = t / 2 | 0, l = n / 2 | 0;
		(o = a - c) & 1 && o--, s = (4 * n | 0) - l;
		var u = o / 2 - 1, d = (u + 1) / 2 | 0, f = s - 2 - 2 * d;
		this.bbox(0, 0, a * 30 - c, n * 3 * 32 + n * 4 - l);
		var p = this;
		this.cmds.push(function() {
			for (var i = 0; i < e.length; i++) {
				var o = e[i], c = o % 30, l = o / 30 | 0;
				c *= a, c += l & 1 ? a : a / 2, c |= 0, l = 33 - l, l *= n * 3, l += n * 2 - s / 2, l |= 0;
				var m = [[c - .5, l--]];
				l -= d - 1, m.push([c - 1 - u, l--]), l -= f, m.push([c - 1 - u, l--]), l -= d - 1, m.push([c - .5, l++]), l += d - 1, m.push([c + u, l++]), l += f, m.push([c + u, l++]), p.transform(m), p.drawing.hexagon(m, r);
			}
			p.drawing.fill(r);
			var c = 14 * a + a / 2 + .01 | 0, l = 51 * n - d / 2 + .01 | 0;
			p.drawing.ellipse(c, l, 2.0209 * t + .01 | 0, 2.0209 * n + .01 | 0, !0), p.drawing.ellipse(c, l, 4.67565 * t + .01 | 0, 4.67565 * n + .01 | 0, !1), p.drawing.fill(r), p.drawing.ellipse(c, l, 2.1058 * 3.5 * t + .01 | 0, 2.1058 * 3.5 * n + .01 | 0, !0), p.drawing.ellipse(c, l, 10.0254 * t + .01 | 0, 10.0254 * n + .01 | 0, !1), p.drawing.fill(r), p.drawing.ellipse(c, l, 12.68015 * t + .01 | 0, 12.68015 * n + .01 | 0, !0), p.drawing.ellipse(c, l, 4.3814 * 3.5 * t + .01 | 0, 4.3814 * 3.5 * n + .01 | 0, !1), p.drawing.fill(r);
		});
	}, a.prototype.toUCS2 = function(e) {
		return e.replace(/[\xc0-\xdf][\x80-\xbf]|[\xe0-\xff][\x80-\xbf]{2}/g, function(e) {
			var t = e.length == 2 ? (e.charCodeAt(0) & 31) << 6 | e.charCodeAt(1) & 63 : (e.charCodeAt(0) & 15) << 12 | (e.charCodeAt(1) & 63) << 6 | e.charCodeAt(2) & 63;
			return String.fromCharCode(t);
		});
	}, a.prototype.show = function(e, t, n) {
		if (e.length) {
			var r = this.g_rot, i = r == 90 || r == 270 ? this.g_tsy : this.g_tsx, a = r == 90 || r == 270 ? this.g_tsx : this.g_tsy, o = this.g_font.FontName || "OCR-B", s = this.g_font.FontSize || 10, c = s * i, l = s * a, u = this.g_posx, d = this.g_posy, f = this.getRGB();
			t = i * t || 0, n = a * n || 0, e = this.toUCS2(this.jsstring(e));
			var p = this.drawing.measure(e, o, c, l), m = p.width + (e.length - 1) * t;
			r == 90 ? this.bbox(u - n + p.descent - 1, d, u - n - p.ascent, d + m - 1) : r == 180 ? this.bbox(u, d - n + p.descent - 1, u - m + 1, d - n - p.ascent) : r == 270 ? this.bbox(u + n - p.descent + 1, d, u + n + p.ascent, d - m + 1) : (r = 0, this.bbox(u, d + n - p.descent + 1, u + m - 1, d + n + p.ascent), this.g_posx += m);
			var h = this;
			h.cmds.push(function() {
				var n = u - h.minx, i = h.maxy - d;
				h.drawing.text(n, i, e, f, {
					name: o,
					width: c,
					height: l,
					rotate: r,
					dx: t
				});
			});
		}
	}, a.prototype.bbox = function(t, r, i, a) {
		if (t > i) {
			var o = t;
			t = i, i = o;
		}
		if (r > a) {
			var o = r;
			r = a, a = o;
		}
		t = e(t), r = e(r), i = n(i), a = n(a), this.minx > t && (this.minx = t), this.maxx < i && (this.maxx = i), this.miny > r && (this.miny = r), this.maxy < a && (this.maxy = a);
	}, a.prototype.render = function() {
		if (this.minx === 1e400) return !1;
		this.drawing.init(this.maxx - this.minx + 1, this.maxy - this.miny + 1, this.g_tsx, this.g_tsy);
		for (var e = 0, t = this.cmds.length; e < t; e++) this.cmds[e]();
		return this.drawing.end();
	}, a;
})();
function nt(e, t) {
	ge(t) && (e = t);
	var n, r = e.getContext("2d", { willReadFrequently: !0 }), i = function() {
		var e = 0, t = 0, n = 0, r = 0, i = 0, a = 0, o, s, c, l, u, d, f, p, m, h, g, _;
		return {
			setopts(e) {
				o = e;
			},
			scale: function(e, t) {
				return o.bcid == "swissqrcode" ? [e, t] : [e | 0 || 1, t | 0 || 1];
			},
			measure: function(e, t, n, r) {
				n |= 0, r |= 0;
				for (var i = it.lookup(t), a = 0, o = 0, s = 0, c = 0, l = e.length; c < l; c++) {
					var u = e.charCodeAt(c), d = it.getglyph(i, u, n, r);
					o = Math.max(o, d.top), s = Math.max(s, d.height - d.top), c == l - 1 ? a += d.left + d.width : a += d.advance;
				}
				return {
					width: a,
					ascent: o,
					descent: s
				};
			},
			init: function(v, y) {
				var b = o.paddingleft, x = o.paddingright, S = o.paddingtop, C = o.paddingbottom, w = o.rotate || "N";
				if (v += b + x, y += S + C, +o.sizelimit) {
					if (+o.sizelimit < v * y) throw Error("Image size over limit");
				} else if (v * y > 67108864) throw Error("Image size over default limit");
				switch (w) {
					case "R":
						t = -1, r = n = 1;
						break;
					case "I":
						e = -1, n = 1, i = -1, a = 1;
						break;
					case "L":
						t = 1, r = -1, a = 1;
						break;
					default: e = i = 1;
				}
				var T = w == "L" || w == "R";
				l = T ? y : v, u = T ? v : y, d = b, f = S, g = [], g.min = 1e400, _ = null, p = m = h = 0;
				var E = this.image(l, u);
				s = E.buffer, c = +!!E.ispng;
			},
			line: function(e, t, n, r, i, a) {
				if (e |= 0, t |= 0, n |= 0, r |= 0, i = Math.round(i) || 1, r < t) {
					var o = t;
					t = r, r = o;
				}
				if (n < e) {
					var o = e;
					e = n, n = o;
				}
				p = parseInt(a.substr(0, 2), 16), m = parseInt(a.substr(2, 2), 16), h = parseInt(a.substr(4, 2), 16);
				var s = i / 2 | 0;
				e == n ? (e = e - i + s, n = n + s - 1) : (t -= s, r = r + i - s - 1);
				for (var c = t; c <= r; c++) for (var l = e; l <= n; l++) v(l, c, 255);
			},
			polygon: function(e) {
				for (var t = e.length, n = t - 1, r = 0; r < t; n = r++) if (e[n][0] == e[r][0]) {
					var i = e[n][0] | 0, a = e[n][1] | 0, o = e[r][1] | 0;
					if (a > o) for (var s = o + 1; s < a; s++) y(i, s);
					else for (var s = a + 1; s < o; s++) y(i, s);
				} else {
					var i = e[n][0] | 0, c = e[r][0] | 0, a = e[n][1] | 0;
					if (i < c) {
						var l = e[n == 0 ? t - 1 : n - 1][1], u = e[r == t - 1 ? 0 : r + 1][1];
						l > a && y(i, a), u > a && y(c, a);
					} else {
						var l = e[r == t - 1 ? 0 : r + 1][1], u = e[n == 0 ? t - 1 : n - 1][1];
						l > a && y(c, a), u > a && y(i, a);
					}
				}
			},
			hexagon: function(e, t) {
				var n = e[0][0] | 0, r = e[0][1] | 0, i = e[1][1] - e[0][1] | 0, a = e[2][1] - e[1][1] - 1 | 0, o = e[2][0] | 0, s = e[4][0] | 0;
				p = parseInt(t.substr(0, 2), 16), m = parseInt(t.substr(2, 2), 16), h = parseInt(t.substr(4, 2), 16), b(n, n + 1, r++);
				for (var c = 1; c < i; c++) b(n - 2 * c, n + 1 + 2 * c, r++);
				for (var c = 0; c <= a; c++) b(o, s, r++);
				for (var c = i - 1; c >= 1; c--) b(n - 2 * c, n + 1 + 2 * c, r++);
				b(n, n + 1, r);
			},
			ellipse: function(e, t, n, r, i) {
				(function(e, t, n, r, i) {
					e |= 0, t |= 0, n |= 0, r |= 0;
					var a = Math.abs(n - e), o = Math.abs(r - t), s = o & 1, c = 4 * (1 - a) * o * o, l = 4 * (s + 1) * a * a, u = c + l + s * a * a, d, f = [], p = [];
					f.min = p.min = 1e400, e > n && (e = n, n += a), t > r && (t = r), t += (o + 1) / 2 | 0, r = t - s, a *= 8 * a, s = 8 * o * o;
					do
						_(p, n, t), g(f, e, t), g(f, e, r), _(p, n, r), (d = 2 * u) >= c && (e++, n--, c += s, u += c), d <= l && (t++, r--, l += a, u += l);
					while (e <= n);
					for (; t - r < o;) _(p, n + 1, t), g(f, e - 1, t++), g(f, e - 1, r), _(p, n + 1, r--);
					for (var m = f.min, h = f.length - 1; m <= h; m++) y(f[m], m);
					for (var m = p.min, h = p.length - 1; m <= h; m++) y(p[m] + 1, m);
					function g(e, t, n) {
						e.min > n && (e.min = n);
						var r = e[n];
						(r == null || r > t) && (e[n] = t);
					}
					function _(e, t, n) {
						e.min > n && (e.min = n);
						var r = e[n];
						(r == null || r < t) && (e[n] = t);
					}
				})(e - n | 0, t - r | 0, e + n | 0, t + r | 0, i);
			},
			fill: function(e) {
				p = parseInt(e.substr(0, 2), 16), m = parseInt(e.substr(2, 2), 16), h = parseInt(e.substr(4, 2), 16), function() {
					for (var e = g.min, t = g.length - 1, n = e; n <= t; n++) {
						var r = g[n];
						if (r) {
							r.sort(function(e, t) {
								return e - t;
							});
							for (var i = !1, a = 0, o = 0, s = r.length; o < s; o++) {
								var c = r[o];
								i ? b(a, c - 1, n) : a = c, i = !i;
							}
						}
					}
				}(), g = [], g.min = 1e400;
			},
			clip: function(e) {
				_ || (_ = [], _.min = 1e400);
				var t = g;
				g = _;
				for (var n = 0, r = e.length; n < r; n++) this.polygon(e[n]);
				g = t;
			},
			unclip: function() {
				_ = null;
			},
			text: function(e, t, n, r, i) {
				e |= 0, t |= 0, p = parseInt(r.substr(0, 2), 16), m = parseInt(r.substr(2, 2), 16), h = parseInt(r.substr(4, 2), 16);
				var a = it.lookup(i.name), o = i.width | 0, s = i.height | 0, c = i.dx | 0, l = 0, u = 0, d = 0, f = 0;
				switch (i.rotate) {
					case 90:
						u = 1, d = -1;
						break;
					case 180:
						f = l = -1;
						break;
					case 270:
						u = -1, d = 1;
						break;
					default: f = l = 1;
				}
				for (var g = 0, _ = 0; _ < n.length; _++) {
					for (var y = n.charCodeAt(_), b = it.getglyph(a, y, o, s), x = -b.top, S = b.left, C = b.width, w = b.height, T = b.bytes, E = b.offset, D = 0; D < C; D++) for (var O = 0; O < w; O++) {
						var k = T[E + O * C + D];
						if (k) {
							var A = g + S + D, j = x + O, M = l * A + u * j, N = d * A + f * j;
							v(e + M, t + N, k);
						}
					}
					g += b.advance + c;
				}
			},
			end: function() {}
		};
		function v(o, g, v) {
			if (!(_ && function(e, t) {
				var n = _[t];
				if (!n) return !0;
				n.sorted ||= (n.sort(function(e, t) {
					return e - t;
				}), !0);
				for (var r = !1, i = 0, a = n.length; i < a; i++) {
					var o = n[i];
					if (o > e) return !r;
					if (o == e) return r;
					r = !r;
				}
				return !0;
			}(o, g))) {
				o += d, g += f;
				var y = e * o + t * g + n * (l - 1) + 0 * (u - 1), b = r * o + i * g + 0 * (l - 1) + a * (u - 1), x = (b * l + y) * 4 + (b + 1) * c, S = s[x + 3] / 255, C = v / 255, w = (1 - C) * S, T = C + w;
				s[x + 0] = (p * C + s[x + 0] * w) / T | 0, s[x + 1] = (m * C + s[x + 1] * w) / T | 0, s[x + 2] = (h * C + s[x + 2] * w) / T | 0, s[x + 3] = 255 * T | 0;
			}
		}
		function y(e, t) {
			g.min > t && (g.min = t), g[t] ? g[t].push(e) : g[t] = [e];
		}
		function b(e, t, n) {
			for (; e <= t;) v(e++, n, 255);
		}
	}();
	i.image = function(t, i) {
		return e.width = t, e.height = i, r.setTransform(1, 0, 0, 1, 0, 0), /^[0-9a-fA-F]{6}$/.test("" + a.backgroundcolor) ? (r.fillStyle = "#" + a.backgroundcolor, r.fillRect(0, 0, t, i)) : r.clearRect(0, 0, t, i), n = r.getImageData(0, 0, t, i), {
			buffer: n.data,
			ispng: !1
		};
	}, i.end = function() {
		return r.putImageData(n, 0, 0), e;
	};
	var a, o = i.setopts;
	return i.setopts = function(e) {
		a = e, o && o.call(i, e);
	}, i;
}
function rt() {
	var e = 0, t = 0, n = 0, r = 0, i = 0, a = 0, o, s = "", c, l = "", u = [], d = {}, f, p, m, h, g, _;
	return {
		setopts(e) {
			o = e;
		},
		scale(e, t) {
			f = e, p = t;
		},
		measure(e, t, n, r) {
			n |= 0, r |= 0;
			for (var i = it.lookup(t), a = 0, o = 0, s = 0, c = 0, l = e.length; c < l; c++) {
				var u = e.charCodeAt(c), d = it.getglyph(i, u, n, r);
				d && (o = Math.max(o, d.top), s = Math.max(s, d.height - d.top), c == l - 1 ? a += d.left + d.width : a += d.advance);
			}
			return {
				width: a,
				ascent: o,
				descent: s
			};
		},
		init(s, c) {
			var l = o.paddingleft, u = o.paddingright, d = o.paddingtop, f = o.paddingbottom, p = o.rotate || "N";
			switch (s += l + u, c += d + f, p) {
				case "R":
					t = -1, r = n = 1;
					break;
				case "I":
					e = -1, n = 1, i = -1, a = 1;
					break;
				case "L":
					t = 1, r = -1, a = 1;
					break;
				default: e = i = 1;
			}
			var v = p == "L" || p == "R";
			m = v ? c : s, h = v ? s : c, g = l, _ = d;
		},
		line(e, t, n, r, i, a) {
			if (e |= 0, t |= 0, n |= 0, r |= 0, (i = Math.round(i) || 1) & 1) {
				if (e == n) {
					let t = f & 1 ? -.5 : .5;
					e += t, n += t;
				}
				if (t == r) {
					let e = p & 1 ? -.5 : .5;
					t += e, r += e;
				}
			}
			e == n ? t++ : t == r && e++;
			var o = "" + i + "#" + a;
			d[o] || (d[o] = "<path stroke=\"#" + a + "\" stroke-width=\"" + i + "\" d=\""), d[o] += "M" + v(e, t) + "L" + v(n, r);
		},
		polygon(e) {
			c ||= "<path d=\"", c += "M" + v(e[0][0], e[0][1]);
			for (var t = 1, n = e.length; t < n; t++) {
				var r = e[t];
				c += "L" + v(r[0], r[1]);
			}
			c += "Z";
		},
		hexagon(e, t) {
			this.polygon(e);
		},
		ellipse(e, t, n, r, i) {
			c ||= "<path d=\"";
			var a = n * .55183475, o = r * .55183475;
			c += "M" + v(e - n, t) + "C" + v(e - n, t - o) + " " + v(e - a, t - r) + " " + v(e, t - r) + "C" + v(e + a, t - r) + " " + v(e + n, t - o) + " " + v(e + n, t) + "C" + v(e + n, t + o) + " " + v(e + a, t + r) + " " + v(e, t + r) + "C" + v(e - a, t + r) + " " + v(e - n, t + o) + " " + v(e - n, t) + "Z";
		},
		fill(e) {
			c &&= (s += c + "\" fill-rule=\"evenodd\"" + (o.barcolor ? " fill=\"#" + e + "\"" : "") + (l ? " clip-path=\"url(#" + l + ")\"" : "") + " />\n", null);
		},
		clip: function(e) {
			var t = "<clipPath id=\"clip" + u.length + "\"><path d=\"";
			for (let a = 0; a < e.length; a++) {
				let o = e[a];
				t += "M" + v(o[0][0], o[0][1]);
				for (var n = 1, r = o.length; n < r; n++) {
					var i = o[n];
					t += "L" + v(i[0], i[1]);
				}
				t += "Z";
			}
			t += "\" clip-rule=\"nonzero\" /></clipPath>", l = "clip" + u.length, u.push(t);
		},
		unclip: function() {
			l = "";
		},
		text(e, t, n, r, i) {
			e |= 0, t |= 0;
			for (var a = e, o = t, c = it.lookup(i.name), l = i.width | 0, u = i.height | 0, d = i.dx | 0, f = "", p = 0; p < n.length; p++) {
				var m = n.charCodeAt(p), h = it.getpaths(c, m, l, u);
				if (h) {
					if (h.length) {
						for (var g = 0, _ = h.length; g < _; g++) {
							let n = h[g];
							n.type == "M" || n.type == "L" ? f += n.type + v(n.x + e, t - n.y) : n.type == "Q" ? f += n.type + v(n.cx + e, t - n.cy) + " " + v(n.x + e, t - n.y) : n.type == "C" && (f += n.type + v(n.cx1 + e, t - n.cy1) + " " + v(n.cx2 + e, t - n.cy2) + " " + v(n.x + e, t - n.y));
						}
						f += "Z";
					}
					e += it.getglyph(c, m, l, u).advance + d;
				}
			}
			f && (i.rotate ? s += "<path d=\"" + f + "\" fill=\"#" + r + "\" transform=\"rotate(-" + i.rotate + " " + v(a, o) + ")\" />\n" : s += "<path d=\"" + f + "\" fill=\"#" + r + "\" />\n");
		},
		end() {
			var e = "";
			for (var t in d) e += d[t] + "\" />\n";
			var n = o.backgroundcolor;
			return "<svg viewBox=\"0 0 " + m + " " + h + "\" xmlns=\"http://www.w3.org/2000/svg\">\n" + (u.length ? "<defs>" + u.join("") + "</defs>" : "") + (/^[0-9A-Fa-f]{6}$/.test("" + n) ? "<rect width=\"100%\" height=\"100%\" fill=\"#" + n + "\" />\n" : "") + e + s + "</svg>\n";
		}
	};
	function v(o, s) {
		o += g, s += _;
		var c = e * o + t * s + n * (m - 1) + 0 * (h - 1), l = r * o + i * s + 0 * (m - 1) + a * (h - 1);
		return "" + ((c | 0) == c ? c : c.toFixed(2)) + " " + ((l | 0) == l ? l : l.toFixed(2));
	}
}
var it = (function() {
	var e = [], t = {}, n = {}, r = {}, i = 0;
	return r.next = r, r.prev = r, {
		lookup: function(e) {
			var n = t[e.toUpperCase()];
			return n === void 0 ? 1 : n;
		},
		monochrome: function(e) {
			if (e) throw Error("bwipjs: monochrome fonts not implemented");
		},
		getglyph: function(t, a, o, s) {
			t |= 0, a |= 0, o = +o, s = +s, (!o || o < 8) && (o = 8), (!s || s < 8) && (s = o), (t < 0 || t >= e.length) && (t = 1), (!a || a < 32) && (a = 32);
			var c = "" + t + "c" + a + "w" + o + "h" + s, l = n[c];
			if (l) {
				l.prev.next = l.next, l.next.prev = l.prev;
				var u = r;
				return u.next.prev = l, l.next = u.next, l.prev = u, u.next = l, l;
			}
			var d = e[t], l = at.GetGlyph(d, a, o * d.bwipjs_multx / 100, s * d.bwipjs_multy / 100) || at.GetGlyph(d, 0, o * d.bwipjs_multx / 100, s * d.bwipjs_multy / 100);
			if (l.bytes = l.pixels, l.cachekey = c, l.offset = 0, i > 250) {
				var u = r, f = u.prev;
				f.prev.next = u, u.prev = f.prev, f.next = f.prev = null, delete n[f.cachekey];
			} else i++;
			n[c] = l;
			var u = r;
			return u.next.prev = l, l.next = u.next, l.prev = u, u.next = l, l;
		},
		getpaths: function(t, n, r, i) {
			t |= 0, n |= 0, r = +r, i = +i, (!r || r < 8) && (r = 8), (!i || i < 8) && (i = r), (t < 0 || t >= e.length) && (t = 1), (!n || n < 32) && (n = 32);
			var a = e[t];
			return at.GetPaths(a, n, r * a.bwipjs_multx / 100, i * a.bwipjs_multy / 100);
		},
		loadFont: function(n) {
			var r = 100, i = 100, a = null;
			if (arguments.length == 2) a = arguments[1];
			else if (arguments.length == 3) r = i = +arguments[1] || 100, a = arguments[2];
			else if (arguments.length == 4) i = +arguments[1] || 100, r = +arguments[2] || 100, a = arguments[3];
			else throw Error("bwipjs: loadFont: invalid number of arguments");
			n = n.toUpperCase();
			var o = at.InitFont(function(e) {
				if (typeof e == "string") {
					for (var t = /[^A-Za-z0-9+\/=\s]/.test(e) ? e : atob(e), n = t.length, r = new Uint8Array(n), i = 0; i < n; i++) r[i] = t.charCodeAt(i);
					return r;
				}
				if (e instanceof Uint8Array) return e;
				if (e instanceof ArrayBuffer) return new Uint8Array(e);
				throw ReferenceError("data must be a binary or base64 encoded string or Uint8Array");
			}(a));
			o.bwipjs_name = n, o.bwipjs_multx = r, o.bwipjs_multy = i;
			var s = t[n];
			return s == null ? t[n] = s = e.push(o) - 1 : e[s] = o, s;
		}
	};
})(), at = (function() {
	var e = Math.floor, t = Math.ceil, n = Math.sqrt, r = Math.abs;
	function i(e) {
		for (var t = [], n = 0; n < e; n++) t.push({});
		return t;
	}
	function a(e) {
		return e[e.cursor++] || 0;
	}
	function o(e) {
		return e[e.cursor];
	}
	function s(e, t) {
		e.cursor = t > e.length || t < 0 ? e.length : t;
	}
	function c(e, t) {
		s(e, e.cursor + t);
	}
	function l(e, t) {
		for (var n = 0, r = 0; r < t; r++) n = n << 8 | a(e);
		return n;
	}
	function u() {
		return { length: 0 };
	}
	function d(e, t, n) {
		if (t < 0 || n < 0 || t > e.length || n > e.length - t) return u();
		var r = e.subarray(t, t + n);
		return r.cursor = 0, r;
	}
	function f(e) {
		var t = e.cursor, n = l(e, 2);
		if (n) {
			var r = a(e);
			c(e, r * n), c(e, l(e, r) - 1);
		}
		return d(e, t, e.cursor - t);
	}
	function p(e) {
		var t = a(e);
		return t >= 32 && t <= 246 ? t - 139 : t >= 247 && t <= 250 ? (t - 247) * 256 + a(e) + 108 : t >= 251 && t <= 254 ? -(t - 251) * 256 - a(e) - 108 : t == 28 ? l(e, 2) : t == 29 ? l(e, 4) : 0;
	}
	function m(e) {
		if (o(e) == 30) for (c(e, 1); e.cursor < e.length;) {
			var t = a(e);
			if ((t & 15) == 15 || t >> 4 == 15) break;
		}
		else p(e);
	}
	function h(e, t) {
		for (s(e, 0); e.cursor < e.length;) {
			for (var n = e.cursor, r, i; o(e) >= 28;) m(e);
			if (r = e.cursor, (i = a(e)) == 12 && (i = a(e) | 256), i == t) return d(e, n, r - n);
		}
		return d(e, 0, 0);
	}
	function g(e, t, n) {
		var r = h(e, t);
		return r.cursor < r.length && (n = p(r)), n;
	}
	function _(e, t) {
		var n, r, i, o;
		return s(e, 0), n = l(e, 2), r = a(e), c(e, t * r), i = l(e, r), o = l(e, r), d(e, 2 + (n + 1) * r + i, o - i);
	}
	function v(e) {
		return e & 32768 ? 0xffff0000 | e : e;
	}
	function y(e, t) {
		return e[t] * 256 + e[t + 1];
	}
	function b(e, t) {
		var n = e[t] * 256 + e[t + 1];
		return n & 32768 ? 0xffff0000 | n : n;
	}
	function x(e, t) {
		return (e[t] << 24) + (e[t + 1] << 16) + (e[t + 2] << 8) + e[t + 3];
	}
	function S(e, t, n) {
		for (var r = y(e, t + 4), i = t + 12, a = 0; a < r; ++a) {
			var o = i + 16 * a;
			if (e[o] == n[0] && e[o + 1] == n[1] && e[o + 2] == n[2] && e[o + 3] == n[3]) return x(e, o + 8);
		}
		return 0;
	}
	function C(e, t) {
		var n = [0, 0];
		if (function(e, t, n, r) {
			for (var i = h(e, t), a = 0; a < n && i.cursor < i.length; a++) r[a] = p(i);
		}(t, 18, 2, n), !n[1] || !n[0]) return u();
		var r = g(d(e, n[1], n[0]), 19, 0);
		return r ? (s(e, n[1] + r), f(e)) : u();
	}
	function w(e, t) {
		var n = e.data, r = e.index_map, i = y(n, r + 0);
		if (i == 0) return t < y(n, r + 2) - 6 ? n[r + 6 + t] : 0;
		if (i == 6) {
			var a = y(n, r + 6), o = y(n, r + 8);
			return t >= a && t < a + o ? y(n, r + 10 + (t - a) * 2) : 0;
		}
		if (i == 2) return 0;
		if (i == 4) {
			var s = y(n, r + 6) >> 1, c = y(n, r + 8) >> 1, l = y(n, r + 10), u = y(n, r + 12) >> 1, d = r + 14, f = d;
			if (t > 65535) return 0;
			for (t >= y(n, f + u * 2) && (f += u * 2), f -= 2; l;) c >>= 1, t > y(n, f + c * 2) && (f += c * 2), --l;
			f += 2;
			var p, m, h = f - d >>> 1;
			return m = y(n, r + 14 + s * 2 + 2 + 2 * h), t < m ? 0 : (p = y(n, r + 14 + s * 6 + 2 + 2 * h)) == 0 ? t + b(n, r + 14 + s * 4 + 2 + 2 * h) : y(n, p + (t - m) * 2 + r + 14 + s * 6 + 2 + 2 * h);
		}
		if (i == 12 || i == 13) for (var g = x(n, r + 12), _ = 0, v = g; _ < v;) {
			var S = _ + (v - _ >> 1), C = x(n, r + 16 + S * 12), w = x(n, r + 16 + S * 12 + 4);
			if (t < C) v = S;
			else if (t > w) _ = S + 1;
			else {
				var T = x(n, r + 16 + S * 12 + 8);
				return i == 12 ? T + t - C : T;
			}
		}
		return 0;
	}
	function T(e, t, n, r, i, a) {
		e.type = t, e.x = n, e.y = r, e.cx = i, e.cy = a;
	}
	function E(e, t) {
		var n, r;
		return t >= e.numGlyphs || e.indexToLocFormat >= 2 ? -1 : (e.indexToLocFormat == 0 ? (n = e.glyf + y(e.data, e.loca + t * 2) * 2, r = e.glyf + y(e.data, e.loca + t * 2 + 2) * 2) : (n = e.glyf + x(e.data, e.loca + t * 4), r = e.glyf + x(e.data, e.loca + t * 4 + 4)), n == r ? -1 : n);
	}
	function D(e, t, n, r, i, a, o, s, c, l) {
		return r ? (n && T(e[t++], 3, c + o >> 1, l + s >> 1, c, l), T(e[t++], 3, i, a, o, s)) : n ? T(e[t++], 3, i, a, c, l) : T(e[t++], 2, i, a, 0, 0), t;
	}
	function O(e, t, n) {
		(t > e.max_x || !e.started) && (e.max_x = t), (n > e.max_y || !e.started) && (e.max_y = n), (t < e.min_x || !e.started) && (e.min_x = t), (n < e.min_y || !e.started) && (e.min_y = n), e.started = 1;
	}
	function k(e, t, n, r, i, a, o, s) {
		O(e, n, r), t == 4 && (O(e, i, a), O(e, o, s));
		var c = {};
		T(c, t, n, r, i, a), c.cx1 = o, c.cy1 = s, e.vertices.push(c);
	}
	function A(e) {
		(e.first_x != e.x || e.first_y != e.y) && k(e, 2, e.first_x, e.first_y, 0, 0, 0, 0);
	}
	function j(e, t, n) {
		A(e), e.first_x = e.x += t, e.first_y = e.y += n, k(e, 1, e.x, e.y, 0, 0, 0, 0);
	}
	function M(e, t, n) {
		e.x += t, e.y += n, k(e, 2, e.x, e.y, 0, 0, 0, 0);
	}
	function N(e, t, n, r, i, a, o) {
		var s = e.x + t, c = e.y + n, l = s + r, u = c + i;
		e.x = l + a, e.y = u + o, k(e, 4, e.x, e.y, s, c, l, u);
	}
	function P(e, t) {
		var n = (s(e, 0), l(e, 2)), r = 107;
		return n >= 33900 ? r = 32768 : n >= 1240 && (r = 1131), (t += r) < 0 || t >= n ? u() : _(e, t);
	}
	function F(e, t) {
		var n = e.fdselect, r, i, o, u, d, f = -1, p;
		if (s(n, 0), (d = a(n)) == 0) c(n, t), f = a(n);
		else if (d == 3) for (r = l(n, 2), i = l(n, 2), p = 0; p < r; p++) {
			if (u = a(n), o = l(n, 2), t >= i && t < o) {
				f = u;
				break;
			}
			i = o;
		}
		return C(e.cff, _(e.fontdicts, f));
	}
	function I(e, t, n) {
		for (var i = 1, o = 0, s = 0, u = 0, d, f, m, h = 0, g, v = [], y = [], b = e.subrs, x = _(e.charstrings, t), S; x.cursor < x.length;) {
			switch (f = 0, g = 1, m = a(x)) {
				case 19:
				case 20:
					i && (o += u / 2 | 0), i = 0, c(x, (o + 7) / 8 | 0);
					break;
				case 1:
				case 3:
				case 18:
				case 23:
					o += u / 2 | 0;
					break;
				case 21:
					if (i = 0, u < 2) return 0;
					j(n, v[u - 2], v[u - 1]);
					break;
				case 4:
					if (i = 0, u < 1) return 0;
					j(n, 0, v[u - 1]);
					break;
				case 22:
					if (i = 0, u < 1) return 0;
					j(n, v[u - 1], 0);
					break;
				case 5:
					if (u < 2) return 0;
					for (; f + 1 < u; f += 2) M(n, v[f], v[f + 1]);
					break;
				case 7:
					if (u < 1) return 0;
					for (; !(f >= u || (M(n, 0, v[f]), ++f >= u));) M(n, v[f], 0), f++;
					break;
				case 6:
					if (u < 1) return 0;
					for (; !(f >= u || (M(n, v[f], 0), ++f >= u));) M(n, 0, v[f]), f++;
					break;
				case 31:
					if (u < 4) return 0;
					for (; !(f + 3 >= u || (N(n, v[f], 0, v[f + 1], v[f + 2], u - f == 5 ? v[f + 4] : 0, v[f + 3]), (f += 4) + 3 >= u));) N(n, 0, v[f], v[f + 1], v[f + 2], v[f + 3], u - f == 5 ? v[f + 4] : 0), f += 4;
					break;
				case 30:
					if (u < 4) return 0;
					for (; !(f + 3 >= u || (N(n, 0, v[f], v[f + 1], v[f + 2], v[f + 3], u - f == 5 ? v[f + 4] : 0), (f += 4) + 3 >= u));) N(n, v[f], 0, v[f + 1], v[f + 2], u - f == 5 ? v[f + 4] : 0, v[f + 3]), f += 4;
					break;
				case 8:
					if (u < 6) return 0;
					for (; f + 5 < u; f += 6) N(n, v[f], v[f + 1], v[f + 2], v[f + 3], v[f + 4], v[f + 5]);
					break;
				case 24:
					if (u < 8) return 0;
					for (; f + 5 < u - 2; f += 6) N(n, v[f], v[f + 1], v[f + 2], v[f + 3], v[f + 4], v[f + 5]);
					if (f + 1 >= u) return 0;
					M(n, v[f], v[f + 1]);
					break;
				case 25:
					if (u < 8) return 0;
					for (; f + 1 < u - 6; f += 2) M(n, v[f], v[f + 1]);
					if (f + 5 >= u) return 0;
					N(n, v[f], v[f + 1], v[f + 2], v[f + 3], v[f + 4], v[f + 5]);
					break;
				case 26:
				case 27:
					if (u < 4) return 0;
					for (S = 0, u & 1 && (S = v[f], f++); f + 3 < u; f += 4) m == 27 ? N(n, v[f], S, v[f + 1], v[f + 2], v[f + 3], 0) : N(n, S, v[f], v[f + 1], v[f + 2], 0, v[f + 3]), S = 0;
					break;
				case 10: h ||= (e.fdselect.length && (b = F(e, t)), 1);
				case 29:
					if (u < 1 || (d = v[--u] | 0, s >= 10) || (y[s++] = x, (x = P(m == 10 ? b : e.gsubrs, d)).length == 0)) return 0;
					x.cursor = 0, g = 0;
					break;
				case 11:
					if (s <= 0) return 0;
					x = y[--s], g = 0;
					break;
				case 14: return A(n), 1;
				case 12:
					var C, w, T, E, D, O, k, I, L, R, z, B, V, H;
					switch (a(x)) {
						case 34:
							if (u < 7) return 0;
							C = v[0], w = v[1], I = v[2], T = v[3], E = v[4], D = v[5], O = v[6], N(n, C, 0, w, I, T, 0), N(n, E, 0, D, -I, O, 0);
							break;
						case 35:
							if (u < 13) return 0;
							C = v[0], k = v[1], w = v[2], I = v[3], T = v[4], L = v[5], E = v[6], R = v[7], D = v[8], z = v[9], O = v[10], B = v[11], N(n, C, k, w, I, T, L), N(n, E, R, D, z, O, B);
							break;
						case 36:
							if (u < 9) return 0;
							C = v[0], k = v[1], w = v[2], I = v[3], T = v[4], E = v[5], D = v[6], z = v[7], O = v[8], N(n, C, k, w, I, T, 0), N(n, E, 0, D, z, O, -(k + I + z));
							break;
						case 37:
							if (u < 11) return 0;
							C = v[0], k = v[1], w = v[2], I = v[3], T = v[4], L = v[5], E = v[6], R = v[7], D = v[8], z = v[9], O = B = v[10], V = C + w + T + E + D, H = k + I + L + R + z, r(V) > r(H) ? B = -H : O = -V, N(n, C, k, w, I, T, L), N(n, E, R, D, z, O, B);
							break;
						default: return 0;
					}
					break;
				default:
					if (m != 255 && m != 28 && (m < 32 || m > 254) || (m == 255 ? S = (l(x, 4) | 0) / 65536 : (c(x, -1), S = p(x) << 16 >> 16), u >= 48)) return 0;
					v[u++] = S, g = 0;
			}
			g && (u = 0);
		}
		return 0;
	}
	function L() {
		return {
			started: 0,
			first_x: 0,
			first_y: 0,
			x: 0,
			y: 0,
			min_x: 0,
			max_x: 0,
			min_y: 0,
			max_y: 0,
			vertices: []
		};
	}
	function R(t, r) {
		return t.cff.length ? function(e, t) {
			var n = L();
			return I(e, t, n) ? n.vertices : null;
		}(t, r) : function(t, r) {
			var o = t.data, s = E(t, r);
			if (s < 0) return null;
			var c = [], l = b(o, s);
			if (l > 0) {
				var u = 0, d, f, p = 0, m, h, g, _ = 0, x, S = 0, C, w, O, k, A, j, M, N, P = s + 10, F = y(o, s + 10 + l * 2), I = o.subarray(s + 10 + l * 2 + 2 + F), L = 0;
				for (h = 1 + y(o, P + l * 2 - 2), m = h + 2 * l, c = i(m), d = g = 0, x = m - h, f = 0; f < h; ++f) d == 0 ? (u = I[L++]) & 8 && (d = I[L++]) : --d, c[x + f].type = u;
				for (f = C = 0; f < h; ++f) {
					if ((u = c[x + f].type) & 2) {
						var z = I[L++];
						C += u & 16 ? z : -z;
					} else u & 16 || (C += v(I[L] * 256 + I[L + 1]), L += 2);
					c[x + f].x = C;
				}
				for (f = w = 0; f < h; ++f) {
					if ((u = c[x + f].type) & 4) {
						var B = I[L++];
						w += u & 32 ? B : -B;
					} else u & 32 || (w += v(I[L] * 256 + I[L + 1]), L += 2);
					c[x + f].y = w;
				}
				var V = 0;
				for (f = A = j = O = k = M = N = 0; f < h; ++f) u = c[x + f].type, C = c[x + f].x, w = c[x + f].y, g == f ? (f != 0 && (V = D(c, V, _, S, A, j, M, N, O, k)), (S = !(u & 1)) ? (M = C, N = w, c[x + f + 1].type & 1 ? (A = c[x + f + 1].x, j = c[x + f + 1].y, ++f) : (A = C + c[x + f + 1].x >> 1, j = w + c[x + f + 1].y >> 1)) : (A = C, j = w), T(c[V++], 1, A, j, 0, 0), _ = 0, g = 1 + y(o, P + p * 2), ++p) : u & 1 ? (_ ? T(c[V++], 3, C, w, O, k) : T(c[V++], 2, C, w, 0, 0), _ = 0) : (_ && T(c[V++], 3, O + C >> 1, k + w >> 1, O, k), O = C, k = w, _ = 1);
				c.length = D(c, V, _, S, A, j, M, N, O, k);
			} else if (l == -1) for (var H = 1, U = s + 10; H;) {
				var u, W, G = [
					1,
					0,
					0,
					1,
					0,
					0
				];
				u = b(o, U), U += 2, W = b(o, U), U += 2, u & 2 && (u & 1 ? (G[4] = b(o, U), U += 2, G[5] = b(o, U), U += 2) : (G[4] = a(o, U), U += 1, G[5] = a(o, U), U += 1)), u & 8 ? (G[0] = G[3] = b(o, U) / 16384, U += 2, G[1] = G[2] = 0) : u & 64 ? (G[0] = b(o, U) / 16384, U += 2, G[1] = G[2] = 0, G[3] = b(o, U) / 16384, U += 2) : u & 128 && (G[0] = b(o, U) / 16384, U += 2, G[1] = b(o, U) / 16384, U += 2, G[2] = b(o, U) / 16384, U += 2, G[3] = b(o, U) / 16384, U += 2);
				var m = n(G[0] * G[0] + G[1] * G[1]), h = n(G[2] * G[2] + G[3] * G[3]), K = R(t, W);
				if (K.length > 0) {
					for (var f = 0, q = K.length; f < q; ++f) {
						var J = K[f], C = J.x, w = J.y;
						J.x = e(m * (G[0] * C + G[2] * w + G[4])), J.y = e(h * (G[1] * C + G[3] * w + G[5])), C = J.cx, w = J.cy, J.cx = e(m * (G[0] * C + G[2] * w + G[4])), J.cy = e(h * (G[1] * C + G[3] * w + G[5]));
					}
					c = c.concat(K);
				}
				H = u & 32;
			}
			return c;
		}(t, r);
	}
	function z(e, t) {
		var n = y(e.data, e.hhea + 34);
		return t < n ? {
			advanceWidth: b(e.data, e.hmtx + 4 * t),
			leftSideBearing: b(e.data, e.hmtx + 4 * t + 2)
		} : {
			advanceWidth: b(e.data, e.hmtx + 4 * (n - 1)),
			leftSideBearing: b(e.data, e.hmtx + 4 * n + 2 * (t - n))
		};
	}
	function B(e, t, n) {
		var r = (e.x1 - e.x0) / (e.y1 - e.y0);
		return {
			fdx: r,
			fdy: r == 0 ? 0 : 1 / r,
			fx: e.x0 + r * (n - e.y0) - (t | 0),
			direction: e.invert ? 1 : -1,
			sy: e.y0,
			ey: e.y1,
			next: 0
		};
	}
	function V(e, t, n, r, i, a, o) {
		t |= 0, i != o && (i > n.ey || o < n.sy || (i < n.sy && (r += (a - r) * (n.sy - i) / (o - i), i = n.sy), o > n.ey && (a += (a - r) * (n.ey - o) / (o - i), o = n.ey), r <= t && a <= t ? e[t] += n.direction * (o - i) : r >= t + 1 && a >= t + 1 || (e[t] += n.direction * (o - i) * (1 - (r - t + (a - t)) / 2))));
	}
	function H(e, t, n, r, i) {
		for (var a = i + 1; r;) {
			if (r.fdx == 0) {
				var o = r.fx;
				o < n && (o >= 0 ? (V(e, o, r, o, i, o, a), V(t, o + 1, r, o, i, o, a)) : V(t, 0, r, o, i, o, a));
			} else {
				var o = r.fx, s = r.fdx, c = o + s, l, u, d, f, p = r.fdy;
				if (r.sy > i ? (l = o + s * (r.sy - i), d = r.sy) : (l = o, d = i), r.ey < a ? (u = o + s * (r.ey - i), f = r.ey) : (u = c, f = a), l >= 0 && u >= 0 && l < n && u < n) {
					if ((l | 0) == (u | 0)) {
						var m = f - d, h = l | 0;
						e[h] += r.direction * (1 - (l - h + (u - h)) / 2) * m, t[h + 1] += r.direction * m;
					} else {
						var g, h, _, v, y, b, x, S;
						for (l > u && (d = a - (d - i), f = a - (f - i), g = d, d = f, f = g, g = u, u = l, l = g, s = -s, p = -p, g = o, o = c, c = g), _ = l | 0, v = u | 0, y = (_ + 1 - o) * p + i, x = r.direction, S = x * (y - d), e[_] += S * (1 - (l - _ + (_ + 1 - _)) / 2), b = x * p, h = _ + 1; h < v; ++h) e[h] += S + b / 2, S += b;
						y += p * (v - (_ + 1)), e[v] += S + x * (1 - (v - v + (u - v)) / 2) * (f - y), t[v + 1] += x * (f - d);
					}
				} else for (var h = 0; h < n; ++h) {
					var C = i, _ = h, v = h + 1, w = c, T = a, E = (h - o) / s + i, D = (h + 1 - o) / s + i;
					o < _ && w > v ? (V(e, h, r, o, C, _, E), V(e, h, r, _, E, v, D), V(e, h, r, v, D, w, T)) : w < _ && o > v ? (V(e, h, r, o, C, v, D), V(e, h, r, v, D, _, E), V(e, h, r, _, E, w, T)) : o < _ && w > _ || w < _ && o > _ ? (V(e, h, r, o, C, _, E), V(e, h, r, _, E, w, T)) : o < v && w > v || w < v && o > v ? (V(e, h, r, o, C, v, D), V(e, h, r, v, D, w, T)) : V(e, h, r, o, C, w, T);
				}
			}
			r = r.next;
		}
	}
	function U(e, t, n) {
		for (; n > 12;) {
			var r, i, a, o, s, c = n >> 1, l = e[t].y0 < e[t + c].y0, u = e[t + c].y0 < e[t + n - 1].y0;
			for (l != u && (i = e[t].y0 < e[t + n - 11].y0, s = i == u ? 0 : n - 1, r = e[t + s], e[t + s] = e[t + c], e[t + c] = r), r = e[t], e[t] = e[t + c], e[t + c] = r, a = 1, o = n - 1;;) {
				for (; e[t + a].y0 < e[t].y0; ++a);
				for (; e[t].y0 < e[t + o].y0; --o);
				if (a >= o) break;
				r = e[t + a], e[t + a] = e[t + o], e[t + o] = r, ++a, --o;
			}
			o < n - a ? (U(e, t, o), t += a, n -= a) : (U(e, t + a, n - a), n = o);
		}
	}
	function W(e, t, n, r, i, a, o, s, c) {
		var l = (t + 2 * r + a) / 4, u = (n + 2 * i + o) / 4, d = (t + a) / 2 - l, f = (n + o) / 2 - u;
		return c > 16 || (d * d + f * f > s ? (W(e, t, n, (t + r) / 2, (n + i) / 2, l, u, s, c + 1), W(e, l, u, (r + a) / 2, (i + o) / 2, a, o, s, c + 1)) : e.push({
			x: a,
			y: o
		})), 1;
	}
	function G(e, t, r, i, a, o, s, c, l, u, d) {
		var f = i - t, p = a - r, m = o - i, h = s - a, g = c - o, _ = l - s, v = c - t, y = l - r, b = n(f * f + p * p) + n(m * m + h * h) + n(g * g + _ * _), x = n(v * v + y * y), S = b * b - x * x;
		if (!(d > 16)) {
			if (S > u) {
				var C = (t + i) / 2, w = (r + a) / 2, T = (i + o) / 2, E = (a + s) / 2, D = (o + c) / 2, O = (s + l) / 2, k = (C + T) / 2, A = (w + E) / 2, j = (T + D) / 2, M = (E + O) / 2, N = (k + j) / 2, P = (A + M) / 2;
				G(e, t, r, C, w, k, A, N, P, u, d + 1), G(e, N, P, j, M, D, O, c, l, u, d + 1);
			} else e.push({
				x: c,
				y: l
			});
		}
	}
	return {
		InitFont: function(e) {
			var t = {};
			if (!function(e, t, n) {
				var r, i, o, l;
				if (e.data = t, e.fontstart = n, e.cff = u(), r = S(t, n, [
					99,
					109,
					97,
					112
				]), e.loca = S(t, n, [
					108,
					111,
					99,
					97
				]), e.head = S(t, n, [
					104,
					101,
					97,
					100
				]), e.glyf = S(t, n, [
					103,
					108,
					121,
					102
				]), e.hhea = S(t, n, [
					104,
					104,
					101,
					97
				]), e.hmtx = S(t, n, [
					104,
					109,
					116,
					120
				]), e.kern = S(t, n, [
					107,
					101,
					114,
					110
				]), !r || !e.head || !e.hhea || !e.hmtx) return 0;
				if (e.glyf) {
					if (!e.loca) return 0;
				} else {
					var p, m, h, v, b = 2, w = 0, T = 0, E = 0;
					if (!(v = S(t, n, [
						67,
						70,
						70,
						32
					])) || (e.fontdicts = u(), e.fdselect = u(), e.cff = t.subarray(v), e.cff.cursor = 0, p = e.cff, c(p, 2), s(p, a(p)), f(p), h = f(p), m = _(h, 0), f(p), e.gsubrs = f(p), w = g(m, 17, w), b = g(m, 262, b), T = g(m, 292, T), E = g(m, 293, E), e.subrs = C(p, m), b != 2) || w == 0) return 0;
					if (T) {
						if (!E) return 0;
						s(p, T), e.fontdicts = f(p), e.fdselect = d(p, E, p.length - E);
					}
					s(p, w), e.charstrings = f(p);
				}
				for (i = S(t, n, [
					109,
					97,
					120,
					112
				]), e.numGlyphs = i ? y(t, i + 4) : 65535, l = y(t, r + 2), e.index_map = 0, o = 0; o < l; ++o) {
					var D = r + 4 + 8 * o;
					switch (y(t, D)) {
						case 3:
							switch (y(t, D + 2)) {
								case 1:
								case 10: e.index_map = r + x(t, D + 4);
							}
							break;
						case 0: e.index_map = r + x(t, D + 4);
					}
				}
				return e.index_map == 0 ? 0 : (e.indexToLocFormat = y(t, e.head + 50), 1);
			}(t, e, 0)) return null;
			var n = {
				ascent: b(t.data, t.hhea + 4),
				descent: b(t.data, t.hhea + 6),
				linegap: b(t.data, t.hhea + 8)
			};
			return t.ascent = n.ascent, t.descent = n.descent, t.linegap = n.linegap, t;
		},
		GetGlyph: function(n, a, o, s) {
			s ||= o;
			var c = o / n.ascent, l = s / n.ascent, u = w(n, a);
			if (!u && a) return null;
			var d = R(n, u), f = function(n, r, i, a, o, s) {
				var c = {};
				return function(e, t, n) {
					if (e.cff.length) (function(e, t, n) {
						var r = L(), i = I(e, t, r);
						return n.x0 = i ? r.min_x : 0, n.y0 = i ? r.min_y : 0, n.x1 = i ? r.max_x : 0, n.y1 = i ? r.max_y : 0, i && r.vertices ? r.vertices.length : 0;
					})(e, t, n);
					else {
						var r = E(e, t);
						if (r < 0) return 0;
						n.x0 = b(e.data, r + 2), n.y0 = b(e.data, r + 4), n.x1 = b(e.data, r + 6), n.y1 = b(e.data, r + 8);
					}
					return 1;
				}(n, r, c) ? {
					x0: e(c.x0 * i + o),
					y0: e(-c.y1 * a + s),
					x1: t(c.x1 * i + o),
					y1: t(-c.y0 * a + s)
				} : {
					x0: 0,
					y0: 0,
					x1: 0,
					y1: 0
				};
			}(n, u, c, l, 0, 0), p = f.x1 - f.x0, m = f.y1 - f.y0, h = null;
			p && m && function(e, t, n, a, o, s, c, l, u, d) {
				l |= 0, u |= 0;
				var f = a > o ? o : a, p = [], m = function(e, t, n) {
					for (var r = [], i = t * t, a = -1, o = 0, s = 0, c = 0, l = 0, u = e.length; l < u; ++l) switch (e[l].type) {
						case 1:
							a >= 0 && (n[a] = r.length - o), ++a, o = r.length, s = e[l].x, c = e[l].y, r.push({
								x: s,
								y: c
							});
							break;
						case 2:
							s = e[l].x, c = e[l].y, r.push({
								x: s,
								y: c
							});
							break;
						case 3:
							W(r, s, c, e[l].cx, e[l].cy, e[l].x, e[l].y, i, 0), s = e[l].x, c = e[l].y;
							break;
						case 4: G(r, s, c, e[l].cx, e[l].cy, e[l].cx1, e[l].cy1, e[l].x, e[l].y, i, 0), s = e[l].x, c = e[l].y;
					}
					return n[a] = r.length - o, r;
				}(n, t / f, p);
				m && function(e, t, n, a, o, s, c, l, u, d) {
					for (var f = -o, p, m = 0, h = 0, g, _, v; h < n.length; ++h) m += n[h];
					for (p = i(m + 1), h = v = m = 0; h < n.length; ++h) {
						var y = v;
						for (v += n[h], g = n[h] - 1, _ = 0; _ < n[h]; g = _++) {
							var b = _, x = g;
							t[y + g].y != t[y + _].y && (p[m].invert = 0, t[y + g].y > t[y + _].y && (p[m].invert = 1, b = g, x = _), p[m].x0 = t[y + b].x * a + s, p[m].y0 = (t[y + b].y * f + c) * 1, p[m].x1 = t[y + x].x * a + s, p[m].y1 = (t[y + x].y * f + c) * 1, ++m);
						}
					}
					(function(e, t) {
						U(e, 0, t), function(e, t) {
							for (var n = 1; n < t; ++n) {
								for (var r = e[n], i = n; i > 0 && r.y0 < e[i - 1].y0;) e[i] = e[i - 1], --i;
								n != i && (e[i] = r);
							}
						}(e, t);
					})(p, m), function(e, t, n, i, a, o) {
						i |= 0, a |= 0, o |= 0;
						var s = null, c, l = o, u = 0, d, f = new Float32Array(e.w * 2 + 1), p = f.subarray(e.w), m = 0;
						for (t[n].y0 = o + e.h + 1; u < e.h;) {
							var h = l + 0, g = l + 1, _ = s;
							if (f.fill) f.fill(0);
							else for (var v = 0, y = f.length; v < y; v++) f[v] = 0;
							for (; _;) c = _, _ = c.next, c.ey <= h && (c.direction = 0);
							for (; t[m].y0 <= g;) t[m].y0 != t[m].y1 && (c = B(t[m], a, h), c.next = s, s = c), ++m;
							s && H(f, p, e.w, s, h);
							for (var d = 0, b = 0; d < e.w; ++d) {
								var x, S;
								b += p[d], x = f[d] + b, x = r(x) * 255 + .5, (S = x >>> 0) > 255 && (S = 255), e.pixels[u * e.stride + d] = S;
							}
							for (_ = s; _;) c = _, c.fx += c.fdx, _ = c.next;
							++l, ++u;
						}
					}(e, p, m, 1, l, u);
				}(e, m, p, a, o, s, c, l, u, d);
			}({
				pixels: h = new Uint8Array(p * m),
				w: p,
				h: m,
				stride: p
			}, .35, d, c, l, 0, 0, f.x0, f.y0, 1);
			var g = z(n, u);
			return {
				glyph: u,
				pixels: h,
				width: p,
				height: m,
				top: -f.y0,
				left: f.x0,
				advance: e(g.advanceWidth * c)
			};
		},
		GetPaths: function(e, t, n, r) {
			r ||= n;
			var i = n / e.ascent, a = r / e.ascent, o = w(e, t);
			if (!o && t) return null;
			var s = R(e, o), c = z(e, o), l = 0, u = 0, d = [];
			if (s) for (var f = 0, p = s.length; f < p; f++) {
				var m = s[f], h;
				if (m.type == 1) h = {
					type: "M",
					x: m.x * i,
					y: m.y * a
				};
				else if (m.type == 2) h = {
					type: "L",
					x: m.x * i,
					y: m.y * a
				};
				else if (m.type == 3) h = {
					type: "Q",
					x: m.x * i,
					y: m.y * a,
					cx: m.cx * i,
					cy: m.cy * a
				};
				else if (m.type == 4) h = {
					type: "C",
					x: m.x * i,
					y: m.y * a,
					cx1: m.cx * i,
					cy1: m.cy * a,
					cx2: m.cx1 * i,
					cy2: m.cy1 * a
				};
				else continue;
				h.y > l && (l = h.y), h.y < u && (u = h.y), d.push(h);
			}
			return d.advance = c.advanceWidth * i, d.ascent = l, d.descent = u, d;
		}
	};
})();
it.loadFont("OCR-A", 100, 100, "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"), it.loadFont("OCR-B", 96, 100, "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");
// src/draw.js
var e = { textxalign: "center" }, ot = {
	code_128: [
		function(e, t) {
			return _e(ae, e, t);
		},
		10,
		10,
		e
	],
	ean_13: [
		function(e, t) {
			return _e(te, e, t);
		},
		11,
		7
	],
	ean_8: [
		function(e, t) {
			return _e(ne, e, t);
		},
		7,
		7
	],
	upc_a: [
		function(e, t) {
			return _e(re, e, t);
		},
		9,
		9
	],
	upc_e: [
		function(e, t) {
			return _e(ie, e, t);
		},
		9,
		7
	],
	itf_14: [
		function(e, t) {
			return _e(ce, e, t);
		},
		2,
		2,
		e
	],
	code_39: [
		function(e, t) {
			return _e(oe, e, t);
		},
		10,
		10,
		{
			...e,
			hidestars: !0
		}
	]
}, st = {
	qr_code: [function(e, t) {
		return _e(de, e, t);
	}, 4],
	data_matrix: [function(e, t) {
		return _e(ue, e, t);
	}, 1]
}, ct = 2, lt = 4, ut = 72 / 25.4, dt = 34, ft = { backgroundcolor: "FFFFFF" };
function t({ code: e, format: t, hasText: n = !0, ratio: r }) {
	if (t in st) {
		let [n, r] = st[t];
		return pt(n({
			text: e,
			scale: 1,
			padding: r * ct,
			...ft
		}, rt()), 1);
	}
	let [i, a, o, s] = ot[t], c = (t) => {
		let r = {
			paddingleft: a,
			paddingright: o,
			paddingtop: 2,
			paddingbottom: 2
		}, c = {
			text: e,
			scale: lt,
			height: t / ut,
			includetext: n,
			...s
		};
		return pt(i({
			...c,
			...r,
			...ft
		}, rt()), lt);
	}, l = c(dt);
	return r ? c(Math.max(dt / 2, dt + l.width / r - l.height)) : l;
}
function pt(e, t) {
	let [n, r] = /viewBox="0 0 (\d+) (\d+)"/.exec(e).slice(1).map((e) => Number(e) / t);
	return {
		svg: e,
		width: n,
		height: r
	};
}
export { t };
