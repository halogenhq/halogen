import { StatusBadge as e, useFormattingLocale as t, useTimeZone as n } from "@halogenhq/react";
import { Link as r } from "@inertiajs/react";
import { PlaceLink as i } from "./location-BFZaycK-.js";
import { jsx as a, jsxs as o } from "react/jsx-runtime";
// ../../../packages/core/dist/wall-time-CLjszGRm.js
function s(e, t) {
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
function c(e, t) {
	let n = Math.floor(e / 1e3) * 1e3;
	return Date.parse(`${s(n, t)}Z`) - n;
}
function l(e, t) {
	let n = Date.parse(`${e}Z`);
	return Number.isNaN(n) ? NaN : n - c(n - c(n, t), t);
}
// ../../../packages/core/dist/formatted-date.js
var u = 2592e6, d = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function f(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let s = /^\d{4}-\d{2}-\d{2}$/.test(e), c = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), d = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), f = new Date(d ? `1970-01-01T${e}Z` : c ? `${e}Z` : e);
	if (Number.isNaN(f.getTime())) return null;
	let h = { timeZone: s || c || d ? "UTC" : r };
	if (d) {
		let t = o === "short" ? "short" : "medium", r = f.toLocaleTimeString(n, {
			timeStyle: "short",
			...h
		});
		return {
			text: f.toLocaleTimeString(n, {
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
	}, _ = f.toLocaleString(n, {
		...s ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...h
	}), v = s || c ? e : f.toISOString();
	if (t === "since") {
		let t = c ? new Date(l(e, r)) : f;
		return {
			text: (Math.abs(t.getTime() - i) > u ? p(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? m(t, i, n),
			machine: v,
			full: _
		};
	}
	return {
		text: f.toLocaleString(n, {
			...g[t],
			...h
		}),
		machine: v,
		full: _
	};
}
function p(e, { locale: t, timeZone: n, now: r = Date.now() }) {
	let i = f(e, {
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
function m(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = d.find(([, e]) => Math.abs(r) >= e) ?? d[d.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// react/components/next-meetup.tsx
function h({ props: t }) {
	let { words: n } = t;
	return t.title ? /* @__PURE__ */ a("div", {
		className: "@container text-sm",
		"data-next-meetup": "",
		children: /* @__PURE__ */ o("div", {
			className: "grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]",
			children: [
				/* @__PURE__ */ o("div", {
					className: "col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center",
					children: [/* @__PURE__ */ a("p", {
						className: "font-medium",
						children: t.title
					}), /* @__PURE__ */ a(e, {
						color: t.venue ? "info" : "gray",
						children: t.venue ? n.inPerson : n.online
					})]
				}),
				/* @__PURE__ */ a(g, {
					label: n.when,
					children: /* @__PURE__ */ a(_, { startsAt: t.startsAt })
				}),
				/* @__PURE__ */ a(g, {
					label: n.where,
					children: t.venue ?? n.online
				}),
				/* @__PURE__ */ o("div", {
					className: "col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1",
					children: [t.location && /* @__PURE__ */ a(i, {
						location: t.location,
						zoom: 15,
						openMap: n.openMap
					}), t.calendarUrl && /* @__PURE__ */ a(r, {
						href: t.calendarUrl,
						className: "relative hit-area underline underline-offset-4",
						children: n.calendar
					})]
				})
			]
		})
	}) : /* @__PURE__ */ a("p", {
		className: "text-sm text-muted-foreground",
		children: n.none
	});
}
function g({ label: e, children: t }) {
	return /* @__PURE__ */ o("dl", {
		className: "flex min-w-0 flex-col gap-0.5",
		children: [/* @__PURE__ */ a("dt", {
			className: "text-xs text-muted-foreground",
			children: e
		}), /* @__PURE__ */ a("dd", { children: t })]
	});
}
function _({ startsAt: e }) {
	let r = t(), i = n(), o = e ? f(e, {
		format: "dateTime",
		locale: r,
		timeZone: i
	}) : null;
	return o ? /* @__PURE__ */ a("time", {
		dateTime: o.machine,
		title: o.full,
		children: o.text
	}) : null;
}
export { h as default };
