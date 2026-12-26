import "svelte/internal/init-operations";
import "svelte/internal/disclose-version";
import * as e from "svelte/internal/client";
import { StatusBadge as t, useFormattingLocale as n, useTimeZone as r } from "@halogenhq/svelte";
import { Link as i } from "@inertiajs/svelte";
import { t as a } from "./place-link-DIaUtWkz.js";
// ../../../packages/core/dist/formatted-date.js
var o = [
	["year", 31536e3],
	["month", 2592e3],
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function s(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let s = /^\d{4}-\d{2}-\d{2}$/.test(e), u = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), d = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), f = new Date(d ? `1970-01-01T${e}Z` : u ? `${e}Z` : e);
	if (Number.isNaN(f.getTime())) return null;
	let p = { timeZone: s || u || d ? "UTC" : r };
	if (d) {
		let t = o === "short" ? "short" : "medium", r = f.toLocaleTimeString(n, {
			timeStyle: "short",
			...p
		});
		return {
			text: f.toLocaleTimeString(n, {
				timeStyle: t,
				...p
			}),
			machine: e,
			full: r
		};
	}
	let m = {
		date: { dateStyle: a },
		dateTime: {
			dateStyle: a,
			timeStyle: o
		},
		time: { timeStyle: o }
	}, h = f.toLocaleString(n, {
		...s ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...p
	}), g = s || u ? e : f.toISOString();
	return t === "since" ? {
		text: l(u ? c(f, r) : f, i, n),
		machine: g,
		full: h
	} : {
		text: f.toLocaleString(n, {
			...m[t],
			...p
		}),
		machine: g,
		full: h
	};
}
function c(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		timeZoneName: "longOffset"
	}).formatToParts(e).find((e) => e.type === "timeZoneName")?.value, [, r, i, a] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(n ?? "") ?? [], o = r ? (r === "+" ? 1 : -1) * (Number(i) * 60 + Number(a)) : 0;
	return /* @__PURE__ */ new Date(e.getTime() - o * 6e4);
}
function l(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = o.find(([, e]) => Math.abs(r) >= e) ?? o[o.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// svelte/components/next-meetup.svelte
var u = e.from_html("<p class=\"text-sm text-muted-foreground\"> </p>"), d = e.from_html("<time> </time>"), f = e.from_html("<div class=\"@container text-sm\" data-next-meetup=\"\"><div class=\"grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]\"><div class=\"col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center\"><p class=\"font-medium\"> </p> <!></div> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd><!></dd></dl> <dl class=\"flex min-w-0 flex-col gap-0.5\"><dt class=\"text-xs text-muted-foreground\"> </dt> <dd> </dd></dl> <div class=\"col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1\"><!> <!></div></div></div>");
function p(o, c) {
	e.push(c, !0);
	let l = n(), p = r(), m = e.derived(() => c.props.startsAt && s(c.props.startsAt, {
		format: "dateTime",
		locale: l.current,
		timeZone: p.current
	}));
	var h = e.comment(), g = e.first_child(h), _ = (t) => {
		var n = u(), r = e.only_child(n, !0);
		e.template_effect(() => e.set_text(r, c.props.words.none)), e.append(t, n);
	}, v = (n) => {
		var r = f(), o = e.child(r), s = e.child(o), l = e.child(s), u = e.only_child(l, !0), p = e.sibling(l, 2);
		{
			let n = e.derived(() => c.props.venue ? "info" : "gray");
			t(p, {
				get color() {
					return e.get(n);
				},
				children: (t, n) => {
					e.next();
					var r = e.text();
					e.template_effect(() => e.set_text(r, c.props.venue ? c.props.words.inPerson : c.props.words.online)), e.append(t, r);
				},
				$$slots: { default: !0 }
			});
		}
		e.reset(s);
		var h = e.sibling(s, 2), g = e.child(h), _ = e.only_child(g, !0), v = e.sibling(g, 2), y = e.child(v), b = (t) => {
			var n = d(), r = e.only_child(n, !0);
			e.template_effect(() => {
				e.set_attribute(n, "datetime", e.get(m).machine), e.set_attribute(n, "title", e.get(m).full), e.set_text(r, e.get(m).text);
			}), e.append(t, n);
		};
		e.if(y, (t) => {
			e.get(m) && t(b);
		}), e.reset(v), e.reset(h);
		var x = e.sibling(h, 2), S = e.child(x), C = e.only_child(S, !0), w = e.sibling(S, 2), T = e.only_child(w, !0);
		e.reset(x);
		var E = e.sibling(x, 2), D = e.child(E), O = (e) => {
			a(e, {
				get location() {
					return c.props.location;
				},
				zoom: 15,
				get openMap() {
					return c.props.words.openMap;
				}
			});
		};
		e.if(D, (e) => {
			c.props.location && e(O);
		});
		var k = e.sibling(D, 2), A = (t) => {
			i(t, {
				get href() {
					return c.props.calendarUrl;
				},
				class: "relative hit-area underline underline-offset-4",
				children: (t, n) => {
					e.next();
					var r = e.text();
					e.template_effect(() => e.set_text(r, c.props.words.calendar)), e.append(t, r);
				},
				$$slots: { default: !0 }
			});
		};
		e.if(k, (e) => {
			c.props.calendarUrl && e(A);
		}), e.reset(E), e.reset(o), e.reset(r), e.template_effect(() => {
			e.set_text(u, c.props.title), e.set_text(_, c.props.words.when), e.set_text(C, c.props.words.where), e.set_text(T, c.props.venue ?? c.props.words.online);
		}), e.append(n, r);
	};
	e.if(g, (e) => {
		c.props.title ? e(v, -1) : e(_);
	}), e.append(o, h), e.pop();
}
export { p as default };
