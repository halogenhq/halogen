import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { StatusBadge as t, useFormattingLocale as n, useTimeZone as r } from "@halogenhq/svelte";
import { Link as i } from "@inertiajs/svelte";
import { t as a } from "./place-link-DIaUtWkz.js";
// ../../../packages/core/dist/wall-time-CLjszGRm.js
function o(e, t) {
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
function s(e, t) {
	let n = Math.floor(e / 1e3) * 1e3;
	return Date.parse(`${o(n, t)}Z`) - n;
}
function c(e, t) {
	let n = Date.parse(`${e}Z`);
	return Number.isNaN(n) ? NaN : n - s(n - s(n, t), t);
}
// ../../../packages/core/dist/formatted-date.js
var l = 2592e6, u = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function d(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let s = /^\d{4}-\d{2}-\d{2}$/.test(e), u = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), d = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), m = new Date(d ? `1970-01-01T${e}Z` : u ? `${e}Z` : e);
	if (Number.isNaN(m.getTime())) return null;
	let h = { timeZone: s || u || d ? "UTC" : r };
	if (d) {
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
		...s ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...h
	}), v = s || u ? e : m.toISOString();
	if (t === "since") {
		let t = u ? new Date(c(e, r)) : m;
		return {
			text: (Math.abs(t.getTime() - i) > l ? f(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? p(t, i, n),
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
function f(e, { locale: t, timeZone: n, now: r = Date.now() }) {
	let i = d(e, {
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
function p(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = u.find(([, e]) => Math.abs(r) >= e) ?? u[u.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// svelte/components/next-meetup.svelte
var m = e.from_html("<p class=\"text-sm text-muted-foreground\"> </p>"), h = e.from_html("<time> </time>"), g = e.from_html("<div class=\"@container text-sm\" data-next-meetup=\"\"><div class=\"grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]\"><div class=\"col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center\"><p class=\"font-medium\"> </p> <!></div> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd><!></dd></dl> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd> </dd></dl> <div class=\"col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1\"><!> <!></div></div></div>");
function _(o, s) {
	e.push(s, !0);
	let c = n(), l = r(), u = e.derived(() => s.props.startsAt && d(s.props.startsAt, {
		format: "dateTime",
		locale: c.current,
		timeZone: l.current
	}));
	var f = e.comment(), p = e.first_child(f), _ = (t) => {
		var n = m(), r = e.only_child(n, !0);
		e.template_effect(() => e.set_text(r, s.props.words.none)), e.append(t, n);
	}, v = (n) => {
		var r = g(), o = e.child(r), c = e.child(o), l = e.child(c), d = e.only_child(l, !0), f = e.sibling(l, 2);
		{
			let n = e.derived(() => s.props.venue ? "info" : "gray");
			t(f, {
				get color() {
					return e.get(n);
				},
				children: (t, n) => {
					e.next();
					var r = e.text();
					e.template_effect(() => e.set_text(r, s.props.venue ? s.props.words.inPerson : s.props.words.online)), e.append(t, r);
				},
				$$slots: { default: !0 }
			});
		}
		e.reset(c);
		var p = e.sibling(c, 2), m = e.child(p), _ = e.only_child(m, !0), v = e.sibling(m, 2), y = e.child(v), b = (t) => {
			var n = h(), r = e.only_child(n, !0);
			e.template_effect(() => {
				e.set_attribute(n, "datetime", e.get(u).machine), e.set_attribute(n, "title", e.get(u).full), e.set_text(r, e.get(u).text);
			}), e.append(t, n);
		};
		e.if(y, (t) => {
			e.get(u) && t(b);
		}), e.reset(v), e.reset(p);
		var x = e.sibling(p, 2), S = e.child(x), C = e.only_child(S, !0), w = e.sibling(S, 2), T = e.only_child(w, !0);
		e.reset(x);
		var E = e.sibling(x, 2), D = e.child(E), O = (e) => {
			a(e, {
				get location() {
					return s.props.location;
				},
				zoom: 15,
				get openMap() {
					return s.props.words.openMap;
				}
			});
		};
		e.if(D, (e) => {
			s.props.location && e(O);
		});
		var k = e.sibling(D, 2), A = (t) => {
			i(t, {
				get href() {
					return s.props.calendarUrl;
				},
				class: "relative hit-area underline underline-offset-4",
				children: (t, n) => {
					e.next();
					var r = e.text();
					e.template_effect(() => e.set_text(r, s.props.words.calendar)), e.append(t, r);
				},
				$$slots: { default: !0 }
			});
		};
		e.if(k, (e) => {
			s.props.calendarUrl && e(A);
		}), e.reset(E), e.reset(o), e.reset(r), e.template_effect(() => {
			e.set_text(d, s.props.title), e.set_text(_, s.props.words.when), e.set_text(C, s.props.words.where), e.set_text(T, s.props.venue ?? s.props.words.online);
		}), e.append(n, r);
	};
	e.if(p, (e) => {
		s.props.title ? e(v, -1) : e(_);
	}), e.append(o, f), e.pop();
}
export { _ as default };
