import { StatusBadge as e, useFormattingLocale as t, useTimeZone as n } from "@halogenhq/react";
import { Link as r } from "@inertiajs/react";
import { jsx as i, jsxs as a } from "react/jsx-runtime";
function o(e, t) {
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
var s = 864e5, 
// ../../../packages/core/dist/formatted-date.js
c = 2592e6, l = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function u(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: u = "short" }) {
	let f = /^\d{4}-\d{2}-\d{2}$/.test(e), p = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), m = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), h = new Date(m ? `1970-01-01T${e}Z` : p ? `${e}Z` : e);
	if (Number.isNaN(h.getTime())) return null;
	let g = { timeZone: f || p || m ? "UTC" : r };
	if (m) {
		let t = u === "short" ? "short" : "medium", r = h.toLocaleTimeString(n, {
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
		date: { dateStyle: a },
		dateTime: {
			dateStyle: a,
			timeStyle: u
		},
		time: { timeStyle: u }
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
			let r = o(n - s, t), i = o(n + s, t), a = (e) => o(n - e, t) === e;
			return n - (a(r) || !a(i) ? r : i);
		}(e, r)) : h;
		return {
			text: (Math.abs(t.getTime() - i) > c ? d(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? function(e, t, n) {
				let r = Math.round((e.getTime() - t) / 1e3), [i, a] = l.find(([, e]) => Math.abs(r) >= e) ?? l[l.length - 1];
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
// react/components/next-meetup.tsx
function f({ props: t }) {
	let { words: n } = t;
	return t.title ? /* @__PURE__ */ i("div", {
		className: "@container text-sm",
		"data-next-meetup": "",
		children: /* @__PURE__ */ a("div", {
			className: "grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]",
			children: [
				/* @__PURE__ */ a("div", {
					className: "col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center",
					children: [/* @__PURE__ */ i("p", {
						className: "font-medium",
						children: t.title
					}), /* @__PURE__ */ i(e, {
						color: t.venue ? "info" : "gray",
						children: t.venue ? n.inPerson : n.online
					})]
				}),
				/* @__PURE__ */ i(m, {
					label: n.when,
					children: /* @__PURE__ */ i(h, { startsAt: t.startsAt })
				}),
				/* @__PURE__ */ i(m, {
					label: n.where,
					children: t.venue ?? n.online
				}),
				/* @__PURE__ */ a("div", {
					className: "col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1",
					children: [t.location && /* @__PURE__ */ i(p, {
						location: t.location,
						openMap: n.openMap
					}), t.calendarUrl && /* @__PURE__ */ i(r, {
						href: t.calendarUrl,
						className: "relative hit-area underline underline-offset-4",
						children: n.calendar
					})]
				})
			]
		})
	}) : /* @__PURE__ */ i("p", {
		className: "text-sm text-muted-foreground",
		children: n.none
	});
}
function p({ location: { lat: e, lng: t }, openMap: n }) {
	return /* @__PURE__ */ i("a", {
		href: `https://www.openstreetmap.org/?mlat=${e}&mlon=${t}#map=15/${e}/${t}`,
		target: "_blank",
		rel: "noreferrer",
		className: "relative hit-area underline underline-offset-4",
		children: n.replace(":place", `${e.toFixed(4)}, ${t.toFixed(4)}`)
	});
}
function m({ label: e, children: t }) {
	return /* @__PURE__ */ a("dl", {
		className: "flex min-w-0 flex-col gap-0.5",
		children: [/* @__PURE__ */ i("dt", {
			className: "text-xs text-muted-foreground",
			children: e
		}), /* @__PURE__ */ i("dd", { children: t })]
	});
}
function h({ startsAt: e }) {
	let r = t(), a = n(), o = e ? u(e, {
		format: "dateTime",
		locale: r,
		timeZone: a
	}) : null;
	return o ? /* @__PURE__ */ i("time", {
		dateTime: o.machine,
		title: o.full,
		children: o.text
	}) : null;
}
export { f as default };
