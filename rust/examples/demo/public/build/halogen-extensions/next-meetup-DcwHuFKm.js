import { DescriptionList as e, StatusBadge as t, useFormattingLocale as n, useTimeZone as r } from "@halogenhq/react";
import { Link as i } from "@inertiajs/react";
import { PlaceLink as a } from "./location-DqR9Y_6V.js";
import { jsx as o, jsxs as s } from "react/jsx-runtime";
// ../../../packages/core/dist/formatted-date.js
var c = [
	["year", 31536e3],
	["month", 2592e3],
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function l(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let s = /^\d{4}-\d{2}-\d{2}$/.test(e), c = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), l = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), f = new Date(l ? `1970-01-01T${e}Z` : c ? `${e}Z` : e);
	if (Number.isNaN(f.getTime())) return null;
	let p = { timeZone: s || c || l ? "UTC" : r };
	if (l) {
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
		text: d(c ? u(f, r) : f, i, n),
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
function u(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		timeZoneName: "longOffset"
	}).formatToParts(e).find((e) => e.type === "timeZoneName")?.value, [, r, i, a] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(n ?? "") ?? [], o = r ? (r === "+" ? 1 : -1) * (Number(i) * 60 + Number(a)) : 0;
	return /* @__PURE__ */ new Date(e.getTime() - o * 6e4);
}
function d(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = c.find(([, e]) => Math.abs(r) >= e) ?? c[c.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// resources/js/halogen/components/next-meetup.tsx
function f({ data: n }) {
	let { words: r } = n;
	return n.title ? /* @__PURE__ */ s("div", {
		className: "flex flex-col gap-3 text-sm pointer-coarse:gap-6",
		"data-next-meetup": "",
		children: [
			/* @__PURE__ */ s("div", {
				className: "flex items-start justify-between gap-2",
				children: [/* @__PURE__ */ o("p", {
					className: "font-medium",
					children: n.title
				}), /* @__PURE__ */ o(t, {
					color: n.venue ? "info" : "gray",
					children: n.venue ? r.inPerson : r.online
				})]
			}),
			/* @__PURE__ */ o(e, { items: [{
				key: "when",
				label: r.when,
				value: /* @__PURE__ */ o(p, { startsAt: n.startsAt })
			}, {
				key: "where",
				label: r.where,
				value: n.venue ?? r.online
			}] }),
			n.location && /* @__PURE__ */ o(a, {
				location: n.location,
				zoom: 15,
				openMap: r.openMap
			}),
			n.calendarUrl && /* @__PURE__ */ o(i, {
				href: n.calendarUrl,
				className: "relative hit-area underline underline-offset-4",
				children: r.calendar
			})
		]
	}) : /* @__PURE__ */ o("p", {
		className: "text-sm text-muted-foreground",
		children: r.none
	});
}
function p({ startsAt: e }) {
	let t = n(), i = r(), a = e ? l(e, {
		format: "dateTime",
		locale: t,
		timeZone: i
	}) : null;
	return a ? /* @__PURE__ */ o("time", {
		dateTime: a.machine,
		title: a.full,
		children: a.text
	}) : null;
}
export { f as default };
