import { formatDate as e } from "@halogenhq/core";
import { Badge as t, useTimeZone as n } from "@halogenhq/react";
import { Link as r } from "@inertiajs/react";
import { PlaceLink as i } from "./location.js";
import { jsx as a, jsxs as o } from "react/jsx-runtime";
// resources/js/halogen/components/next-meetup.tsx
function s({ data: e }) {
	return e.title ? /* @__PURE__ */ o("div", {
		className: "flex flex-col gap-2 text-sm",
		"data-next-meetup": "",
		children: [
			/* @__PURE__ */ o("div", {
				className: "flex items-start justify-between gap-2",
				children: [/* @__PURE__ */ a("p", {
					className: "font-medium",
					children: e.title
				}), /* @__PURE__ */ a(t, {
					variant: "outline",
					children: e.venue ? "In person" : "Online"
				})]
			}),
			/* @__PURE__ */ o("dl", {
				className: "grid grid-cols-[auto_1fr] gap-x-3 gap-y-1",
				children: [
					/* @__PURE__ */ a("dt", {
						className: "text-muted-foreground",
						children: "When"
					}),
					/* @__PURE__ */ a("dd", { children: /* @__PURE__ */ a(c, { startsAt: e.startsAt }) }),
					/* @__PURE__ */ a("dt", {
						className: "text-muted-foreground",
						children: "Where"
					}),
					/* @__PURE__ */ a("dd", { children: e.venue ?? "Online" })
				]
			}),
			e.location && /* @__PURE__ */ a(i, {
				value: e.location,
				zoom: 15
			}),
			e.calendarUrl && /* @__PURE__ */ a(r, {
				href: e.calendarUrl,
				className: "underline underline-offset-4",
				children: "See the month on the Calendar"
			})
		]
	}) : /* @__PURE__ */ a("p", {
		className: "text-sm text-muted-foreground",
		children: "No meetup is planned."
	});
}
function c({ startsAt: t }) {
	let r = n(), i = t ? e("dateTime", t, { timeZone: r }) : null;
	return i ? /* @__PURE__ */ a("time", {
		dateTime: i.machine,
		title: i.full,
		children: i.text
	}) : null;
}
export { s as default };
