import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { StatusBadge as t, useFormattingLocale as n, useTimeZone as r } from "@halogenhq/svelte";
import { Link as i } from "@inertiajs/svelte";
function a(e, t) {
	let n = Math.floor(e / 1e3) * 1e3;
	return Date.parse(`${(
	// ../../../packages/core/dist/wall-time-CmKlwgxz.js
	function(e, t) {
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
	})(n, t)}Z`) - n;
}
var o = 864e5, 
// ../../../packages/core/dist/formatted-date.js
s = 2592e6, c = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function l(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: l = "medium", timeStyle: d = "short" }) {
	let f = /^\d{4}-\d{2}-\d{2}$/.test(e), p = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), m = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), h = new Date(m ? `1970-01-01T${e}Z` : p ? `${e}Z` : e);
	if (Number.isNaN(h.getTime())) return null;
	let g = { timeZone: f || p || m ? "UTC" : r };
	if (m) {
		let t = d === "short" ? "short" : "medium", r = h.toLocaleTimeString(n, {
			timeStyle: "short",
			...g
		});
		return {
			text: h.toLocaleTimeString(n, {
				timeStyle: t,
				...g
			}),
			machine: e,
			full: r
		};
	}
	let _ = {
		date: { dateStyle: l },
		dateTime: {
			dateStyle: l,
			timeStyle: d
		},
		time: { timeStyle: d }
	}, v = h.toLocaleString(n, {
		...f ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...g
	}), y = f || p ? e : h.toISOString();
	if (t === "since") {
		let t = p ? new Date(function(e, t) {
			let n = Date.parse(`${e}Z`);
			if (Number.isNaN(n)) return NaN;
			let r = a(n - o, t), i = a(n + o, t), s = (e) => a(n - e, t) === e;
			return n - (s(r) || !s(i) ? r : i);
		}(e, r)) : h;
		return {
			text: (Math.abs(t.getTime() - i) > s ? u(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? function(e, t, n) {
				let r = Math.round((e.getTime() - t) / 1e3), [i, a] = c.find(([, e]) => Math.abs(r) >= e) ?? c[c.length - 1];
				return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
			}(t, i, n),
			machine: y,
			full: v
		};
	}
	return {
		text: h.toLocaleString(n, {
			..._[t],
			...g
		}),
		machine: y,
		full: v
	};
}
function u(e, { locale: t, timeZone: n, now: r = Date.now() }) {
	let i = l(e, {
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
// svelte/components/place-link.svelte
var d = e.from_html("<a target=\"_blank\" rel=\"noreferrer\" class=\"relative hit-area underline underline-offset-4\"> </a>"), 
// svelte/components/next-meetup.svelte
f = e.from_html("<p class=\"text-sm text-muted-foreground\"> </p>"), p = e.from_html("<time> </time>"), m = e.from_html("<div class=\"@container text-sm\" data-next-meetup=\"\"><div class=\"grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]\"><div class=\"col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center\"><p class=\"font-medium\"> </p> <!></div> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd><!></dd></dl> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd> </dd></dl> <div class=\"col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1\"><!> <!></div></div></div>");
function h(a, o) {
	e.push(o, !0);
	let s = n(), c = r(), u = e.derived(() => o.props.startsAt && l(o.props.startsAt, {
		format: "dateTime",
		locale: s.current,
		timeZone: c.current
	}));
	var h = e.comment(), g = e.first_child(h), _ = (t) => {
		var n = f(), r = e.only_child(n, !0);
		e.template_effect(() => e.set_text(r, o.props.words.none)), e.append(t, n);
	}, v = (n) => {
		var r = m(), a = e.child(r), s = e.child(a), c = e.child(s), l = e.only_child(c, !0), f = e.sibling(c, 2);
		{
			let n = e.derived(() => o.props.venue ? "info" : "gray");
			t(f, {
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
		var h = e.sibling(s, 2), g = e.child(h), _ = e.only_child(g, !0), v = e.sibling(g, 2), y = e.child(v), b = (t) => {
			var n = p(), r = e.only_child(n, !0);
			e.template_effect(() => {
				e.set_attribute(n, "datetime", e.get(u).machine), e.set_attribute(n, "title", e.get(u).full), e.set_text(r, e.get(u).text);
			}), e.append(t, n);
		};
		e.if(y, (t) => {
			e.get(u) && t(b);
		}), e.reset(v), e.reset(h);
		var x = e.sibling(h, 2), S = e.child(x), C = e.only_child(S, !0), w = e.sibling(S, 2), T = e.only_child(w, !0);
		e.reset(x);
		var E = e.sibling(x, 2), D = e.child(E), O = (t) => {
			(function(t, n) {
				e.push(n, !0);
				var r = d(), i = e.only_child(r, !0);
				e.template_effect((t) => {
					e.set_attribute(r, "href", `https://www.openstreetmap.org/?mlat=${n.location.lat ?? ""}&mlon=${n.location.lng ?? ""}#map=15/${n.location.lat ?? ""}/${n.location.lng ?? ""}`), e.set_text(i, t);
				}, [() => n.openMap.replace(":place", `${n.location.lat.toFixed(4)}, ${n.location.lng.toFixed(4)}`)]), e.append(t, r), e.pop();
			})(t, {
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
			e.set_text(l, o.props.title), e.set_text(_, o.props.words.when), e.set_text(C, o.props.words.where), e.set_text(T, o.props.venue ?? o.props.words.online);
		}), e.append(n, r);
	};
	e.if(g, (e) => {
		o.props.title ? e(v, -1) : e(_);
	}), e.append(a, h), e.pop();
}
export { h as default };
