import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { StatusBadge as t, useFormattingLocale as n, useTimeZone as r } from "@halogenhq/svelte";
import { Link as i } from "@inertiajs/svelte";
// ../../../packages/core/dist/wall-time-CLjszGRm.js
function a(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		hourCycle: "h23",
		year: "numeric",
		month: "2-digit",
		day: "2-digit",
		hour: "2-digit",
		minute: "2-digit",
		second: "2-digit"
	}), r = Object.fromEntries(n.formatToParts(e).map((e) => [e.type, e.value]));
	return `${r.year.padStart(4, "0")}-${r.month}-${r.day}T${r.hour}:${r.minute}:${r.second}`;
}
function o(e, t) {
	let n = Math.floor(e / 1e3) * 1e3;
	return Date.parse(`${a(n, t)}Z`) - n;
}
function s(e, t) {
	let n = Date.parse(`${e}Z`);
	return Number.isNaN(n) ? NaN : n - o(n - o(n, t), t);
}
// ../../../packages/core/dist/formatted-date.js
var c = 2592e6, l = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function u(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let l = /^\d{4}-\d{2}-\d{2}$/.test(e), u = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), p = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), m = new Date(p ? `1970-01-01T${e}Z` : u ? `${e}Z` : e);
	if (Number.isNaN(m.getTime())) return null;
	let h = { timeZone: l || u || p ? "UTC" : r };
	if (p) {
		let t = o === "short" ? "short" : "medium", r = m.toLocaleTimeString(n, {
			timeStyle: "short",
			...h
		});
		return {
			text: m.toLocaleTimeString(n, {
				timeStyle: t,
				...h
			}),
			machine: e,
			full: r
		};
	}
	let g = {
		date: { dateStyle: a },
		dateTime: {
			dateStyle: a,
			timeStyle: o
		},
		time: { timeStyle: o }
	}, _ = m.toLocaleString(n, {
		...l ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...h
	}), v = l || u ? e : m.toISOString();
	if (t === "since") {
		let t = u ? new Date(s(e, r)) : m;
		return {
			text: (Math.abs(t.getTime() - i) > c ? d(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? f(t, i, n),
			machine: v,
			full: _
		};
	}
	return {
		text: m.toLocaleString(n, {
			...g[t],
			...h
		}),
		machine: v,
		full: _
	};
}
function d(e, { locale: t, timeZone: n, now: r = Date.now() }) {
	let i = u(e, {
		format: "date",
		locale: t,
		timeZone: n,
		now: r
	});
	if (!i || !/^\d{4}-/.test(i.machine)) return null;
	let a = !i.machine.endsWith("Z"), o = { timeZone: a ? "UTC" : n }, s = new Date(a && i.machine.length > 10 ? `${i.machine}Z` : i.machine), c = new Intl.DateTimeFormat("en", {
		year: "numeric",
		...o
	}).format(s) === new Intl.DateTimeFormat("en", {
		year: "numeric",
		timeZone: n
	}).format(r) ? s.toLocaleDateString(t, {
		month: "short",
		day: "numeric",
		...o
	}) : i.text;
	return {
		...i,
		text: c
	};
}
function f(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = l.find(([, e]) => Math.abs(r) >= e) ?? l[l.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// svelte/components/place-link.svelte
var p = e.from_html("<a target=\"_blank\" rel=\"noreferrer\" class=\"relative hit-area underline underline-offset-4\"> </a>");
function m(t, n) {
	e.push(n, !0);
	var r = p(), i = e.only_child(r, !0);
	e.template_effect((t) => {
		e.set_attribute(r, "href", `https://www.openstreetmap.org/?mlat=${n.location.lat ?? ""}&mlon=${n.location.lng ?? ""}#map=15/${n.location.lat ?? ""}/${n.location.lng ?? ""}`), e.set_text(i, t);
	}, [() => n.openMap.replace(":place", `${n.location.lat.toFixed(4)}, ${n.location.lng.toFixed(4)}`)]), e.append(t, r), e.pop();
}
// svelte/components/next-meetup.svelte
var h = e.from_html("<p class=\"text-sm text-muted-foreground\"> </p>"), g = e.from_html("<time> </time>"), _ = e.from_html("<div class=\"@container text-sm\" data-next-meetup=\"\"><div class=\"grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]\"><div class=\"col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center\"><p class=\"font-medium\"> </p> <!></div> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd><!></dd></dl> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd> </dd></dl> <div class=\"col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1\"><!> <!></div></div></div>");
function v(a, o) {
	e.push(o, !0);
	let s = n(), c = r(), l = e.derived(() => o.props.startsAt && u(o.props.startsAt, {
		format: "dateTime",
		locale: s.current,
		timeZone: c.current
	}));
	var d = e.comment(), f = e.first_child(d), p = (t) => {
		var n = h(), r = e.only_child(n, !0);
		e.template_effect(() => e.set_text(r, o.props.words.none)), e.append(t, n);
	}, v = (n) => {
		var r = _(), a = e.child(r), s = e.child(a), c = e.child(s), u = e.only_child(c, !0), d = e.sibling(c, 2);
		{
			let n = e.derived(() => o.props.venue ? "info" : "gray");
			t(d, {
				get color() {
					return e.get(n);
				},
				children: (t, n) => {
					e.next();
					var r = e.text();
					e.template_effect(() => e.set_text(r, o.props.venue ? o.props.words.inPerson : o.props.words.online)), e.append(t, r);
				},
				$$slots: { default: !0 }
			});
		}
		e.reset(s);
		var f = e.sibling(s, 2), p = e.child(f), h = e.only_child(p, !0), v = e.sibling(p, 2), y = e.child(v), b = (t) => {
			var n = g(), r = e.only_child(n, !0);
			e.template_effect(() => {
				e.set_attribute(n, "datetime", e.get(l).machine), e.set_attribute(n, "title", e.get(l).full), e.set_text(r, e.get(l).text);
			}), e.append(t, n);
		};
		e.if(y, (t) => {
			e.get(l) && t(b);
		}), e.reset(v), e.reset(f);
		var x = e.sibling(f, 2), S = e.child(x), C = e.only_child(S, !0), w = e.sibling(S, 2), T = e.only_child(w, !0);
		e.reset(x);
		var E = e.sibling(x, 2), D = e.child(E), O = (e) => {
			m(e, {
				get location() {
					return o.props.location;
				},
				get openMap() {
					return o.props.words.openMap;
				}
			});
		};
		e.if(D, (e) => {
			o.props.location && e(O);
		});
		var k = e.sibling(D, 2), A = (t) => {
			i(t, {
				get href() {
					return o.props.calendarUrl;
				},
				class: "relative hit-area underline underline-offset-4",
				children: (t, n) => {
					e.next();
					var r = e.text();
					e.template_effect(() => e.set_text(r, o.props.words.calendar)), e.append(t, r);
				},
				$$slots: { default: !0 }
			});
		};
		e.if(k, (e) => {
			o.props.calendarUrl && e(A);
		}), e.reset(E), e.reset(a), e.reset(r), e.template_effect(() => {
			e.set_text(u, o.props.title), e.set_text(h, o.props.words.when), e.set_text(C, o.props.words.where), e.set_text(T, o.props.venue ?? o.props.words.online);
		}), e.append(n, r);
	};
	e.if(f, (e) => {
		o.props.title ? e(v, -1) : e(p);
	}), e.append(a, d), e.pop();
}
export { v as default };
