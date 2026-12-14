import { formatDate as e } from "@halogenhq/core";
import { DescriptionList as t, StatusBadge as n, useTimeZone as r } from "@halogenhq/react";
import { Link as i } from "@inertiajs/react";
import { PlaceLink as a } from "./location-aY2HUQ0U.js";
import { jsx as o, jsxs as s } from "react/jsx-runtime";
// resources/js/halogen/components/next-meetup.tsx
function c({ data: e }) {
	return e.title ? /* @__PURE__ */ s("div", {
		className: "flex flex-col gap-3 text-sm",
		"data-next-meetup": "",
		children: [
			/* @__PURE__ */ s("div", {
				className: "flex items-start justify-between gap-2",
				children: [/* @__PURE__ */ o("p", {
					className: "font-medium",
					children: e.title
				}), /* @__PURE__ */ o(n, {
					color: e.venue ? "info" : "gray",
					children: e.venue ? "In person" : "Online"
				})]
			}),
			/* @__PURE__ */ o(t, { items: [{
				key: "when",
				label: "When",
				value: /* @__PURE__ */ o(l, { startsAt: e.startsAt })
			}, {
				key: "where",
				label: "Where",
				value: e.venue ?? "Online"
			}] }),
			e.location && /* @__PURE__ */ o(a, {
				location: e.location,
				zoom: 15
			}),
			e.calendarUrl && /* @__PURE__ */ o(i, {
				href: e.calendarUrl,
				className: "underline underline-offset-4",
				children: "See the month on the Calendar"
			})
		]
	}) : /* @__PURE__ */ o("p", {
		className: "text-sm text-muted-foreground",
		children: "No meetup is planned."
	});
}
function l({ startsAt: t }) {
	let n = r(), i = t ? e("dateTime", t, { timeZone: n }) : null;
	return i ? /* @__PURE__ */ o("time", {
		dateTime: i.machine,
		title: i.full,
		children: i.text
	}) : null;
}
export { c as default };
