import { t as e } from "./formatted-date-B7xPvmo8.js";
import { DescriptionList as t, StatusBadge as n, useFormattingLocale as r, useTimeZone as i } from "@halogenhq/react";
import { Link as a } from "@inertiajs/react";
import { PlaceLink as o } from "./location-DqR9Y_6V.js";
import { jsx as s, jsxs as c } from "react/jsx-runtime";
// resources/js/halogen/components/next-meetup.tsx
function l({ data: e }) {
	let { words: r } = e;
	return e.title ? /* @__PURE__ */ c("div", {
		className: "flex flex-col gap-3 text-sm pointer-coarse:gap-6",
		"data-next-meetup": "",
		children: [
			/* @__PURE__ */ c("div", {
				className: "flex items-start justify-between gap-2",
				children: [/* @__PURE__ */ s("p", {
					className: "font-medium",
					children: e.title
				}), /* @__PURE__ */ s(n, {
					color: e.venue ? "info" : "gray",
					children: e.venue ? r.inPerson : r.online
				})]
			}),
			/* @__PURE__ */ s(t, { items: [{
				key: "when",
				label: r.when,
				value: /* @__PURE__ */ s(u, { startsAt: e.startsAt })
			}, {
				key: "where",
				label: r.where,
				value: e.venue ?? r.online
			}] }),
			e.location && /* @__PURE__ */ s(o, {
				location: e.location,
				zoom: 15,
				openMap: r.openMap
			}),
			e.calendarUrl && /* @__PURE__ */ s(a, {
				href: e.calendarUrl,
				className: "relative hit-area underline underline-offset-4",
				children: r.calendar
			})
		]
	}) : /* @__PURE__ */ s("p", {
		className: "text-sm text-muted-foreground",
		children: r.none
	});
}
function u({ startsAt: t }) {
	let n = r(), a = i(), o = t ? e(t, {
		format: "dateTime",
		locale: n,
		timeZone: a
	}) : null;
	return o ? /* @__PURE__ */ s("time", {
		dateTime: o.machine,
		title: o.full,
		children: o.text
	}) : null;
}
export { l as default };
