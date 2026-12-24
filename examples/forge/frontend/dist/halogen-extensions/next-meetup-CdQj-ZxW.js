import { StatusBadge as e, useFormattingLocale as t, useTimeZone as n } from "@halogenhq/react";
import { Link as r } from "@inertiajs/react";
import { PlaceLink as i } from "./location-DqR9Y_6V.js";
import { jsx as a, jsxs as o } from "react/jsx-runtime";
// ../../../packages/core/dist/formatted-date.js
var s = [
	["year", 31536e3],
	["month", 2592e3],
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function c(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let s = /^\d{4}-\d{2}-\d{2}$/.test(e), c = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), d = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), f = new Date(d ? `1970-01-01T${e}Z` : c ? `${e}Z` : e);
	if (Number.isNaN(f.getTime())) return null;
	let p = { timeZone: s || c || d ? "UTC" : r };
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
	}), g = s || c ? e : f.toISOString();
	return t === "since" ? {
		text: u(c ? l(f, r) : f, i, n),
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
function l(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		timeZoneName: "longOffset"
	}).formatToParts(e).find((e) => e.type === "timeZoneName")?.value, [, r, i, a] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(n ?? "") ?? [], o = r ? (r === "+" ? 1 : -1) * (Number(i) * 60 + Number(a)) : 0;
	return /* @__PURE__ */ new Date(e.getTime() - o * 6e4);
}
function u(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = s.find(([, e]) => Math.abs(r) >= e) ?? s[s.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// resources/js/halogen/components/next-meetup.tsx
function d({ data: t }) {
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
				/* @__PURE__ */ a(f, {
					label: n.when,
					children: /* @__PURE__ */ a(p, { startsAt: t.startsAt })
				}),
				/* @__PURE__ */ a(f, {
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
function f({ label: e, children: t }) {
	return /* @__PURE__ */ o("dl", {
		className: "flex min-w-0 flex-col gap-0.5",
		children: [/* @__PURE__ */ a("dt", {
			className: "text-xs text-muted-foreground",
			children: e
		}), /* @__PURE__ */ a("dd", { children: t })]
	});
}
function p({ startsAt: e }) {
	let r = t(), i = n(), o = e ? c(e, {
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
export { d as default };
