import { t as e } from "./formatted-date-B7xPvmo8.js";
import { Button as t, EmptyState as n, Section as r, StatusBadge as i, toast as a, useFormattingLocale as o, useIsWriting as s, useTimeZone as c } from "@halogenhq/react";
import { HttpResponseError as l } from "@inertiajs/core";
import { Link as u, router as d, useHttp as f } from "@inertiajs/react";
import { useState as p } from "react";
import { Fragment as m, jsx as h, jsxs as g } from "react/jsx-runtime";
// ../../../packages/core/dist/date-filter.js
function _(e, t = /* @__PURE__ */ new Date()) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: e,
		year: "numeric",
		month: "2-digit",
		day: "2-digit"
	}).formatToParts(t), r = (e) => n.find((t) => t.type === e)?.value ?? "";
	return `${r("year")}-${r("month")}-${r("day")}`;
}
// resources/js/halogen/pages/calendar.tsx
function v({ props: e }) {
	let t = b(e.moveUrl), i = o(), a = _(c()), s = O(e.month, i), l = e.weeks.flat().filter((e) => e.inMonth && e.events.length > 0);
	return /* @__PURE__ */ g(r, {
		title: s,
		actions: /* @__PURE__ */ g("nav", {
			"aria-label": "Months",
			className: "flex items-center gap-2",
			children: [/* @__PURE__ */ h(y, {
				month: e.previousMonth,
				rel: "prev",
				locale: i
			}), /* @__PURE__ */ h(y, {
				month: e.nextMonth,
				rel: "next",
				locale: i
			})]
		}),
		children: [/* @__PURE__ */ g("table", {
			className: "hidden w-full table-fixed text-sm @2xl:table",
			"data-calendar": e.month,
			children: [
				/* @__PURE__ */ g("caption", {
					className: "sr-only",
					children: ["Posts and meetups in ", s]
				}),
				/* @__PURE__ */ h("thead", { children: /* @__PURE__ */ h("tr", { children: e.weeks[0].map((e) => /* @__PURE__ */ h("th", {
					scope: "col",
					className: "p-2 text-start font-medium text-muted-foreground",
					children: E(e.date, i)
				}, e.date)) }) }),
				/* @__PURE__ */ h("tbody", { children: e.weeks.map((e) => /* @__PURE__ */ h("tr", { children: e.map((e) => /* @__PURE__ */ h(C, {
					day: e,
					isToday: e.date === a,
					move: t
				}, e.date)) }, e[0].date)) })
			]
		}), /* @__PURE__ */ h("div", {
			className: "@2xl:hidden",
			children: l.length > 0 ? /* @__PURE__ */ h("ol", {
				"aria-label": `Posts and meetups in ${s}`,
				className: "flex flex-col divide-y",
				children: l.map((e) => /* @__PURE__ */ h(w, {
					day: e,
					isToday: e.date === a
				}, e.date))
			}) : /* @__PURE__ */ h(n, {
				title: "Nothing this month",
				description: `No post or meetup falls in ${s}.`
			})
		})]
	});
}
function y({ month: e, rel: n, locale: r }) {
	let i = O(e, r, "short");
	return /* @__PURE__ */ g(t, {
		variant: "outline",
		size: "sm",
		className: "relative hit-area",
		render: /* @__PURE__ */ h(u, {
			href: `?month=${e}`,
			only: ["props"],
			preserveScroll: !0,
			rel: n
		}),
		children: [
			n === "prev" && /* @__PURE__ */ h("span", {
				"aria-hidden": "true",
				children: "←"
			}),
			i,
			n === "next" && /* @__PURE__ */ h("span", {
				"aria-hidden": "true",
				children: "→"
			})
		]
	});
}
function b(e) {
	let [t, n] = p(null), r = s(), i = f({
		meetup: 0,
		day: ""
	});
	return e ? {
		dragged: r ? null : t,
		drag: n,
		drop: (o) => {
			if (t === null || r) return;
			let s = t;
			n(null), i.transform(() => ({
				meetup: s,
				day: o
			})), i.post(e).then(({ message: e }) => {
				a({
					status: "success",
					title: e
				}), d.reload({ only: ["props"] });
			}, (e) => void a({
				status: "danger",
				title: x(e)
			}));
		}
	} : null;
}
function x(e) {
	if (e instanceof l) try {
		let { message: t } = JSON.parse(e.response.data);
		if (typeof t == "string" && t) return t;
	} catch {}
	return "The meetup stays on its day.";
}
var S = "bg-primary-subtle font-medium text-primary-text";
function C({ day: t, isToday: n, move: r }) {
	let i = e(t.date, {
		format: "date",
		locale: o()
	}), [a, s] = p(!1), c = r?.dragged != null;
	return /* @__PURE__ */ g("td", {
		className: `h-24 border p-2 align-top ${t.inMonth ? "" : "text-muted-foreground"} ${a ? "bg-muted" : ""}`,
		"data-day": t.date,
		"aria-current": n ? "date" : void 0,
		onDragOver: (e) => {
			c && (e.preventDefault(), s(!0));
		},
		onDragLeave: () => s(!1),
		onDrop: (e) => {
			e.preventDefault(), s(!1), r?.drop(t.date);
		},
		children: [/* @__PURE__ */ h("time", {
			dateTime: t.date,
			title: i?.full,
			className: `-ms-1.5 rounded-md px-1.5 tabular-nums ${n ? S : ""}`,
			children: Number(t.date.slice(8))
		}), t.events.length > 0 && /* @__PURE__ */ h("ul", {
			className: "mt-1 flex flex-col gap-1",
			children: t.events.map((e, t) => /* @__PURE__ */ h("li", {
				draggable: !!r && e.meetup !== null,
				onDragStart: (t) => {
					t.dataTransfer.effectAllowed = "move", r?.drag(e.meetup);
				},
				onDragEnd: () => r?.drag(null),
				children: /* @__PURE__ */ h(T, { event: e })
			}, t))
		})]
	});
}
function w({ day: t, isToday: n }) {
	let r = o(), i = e(t.date, {
		format: "date",
		locale: r
	});
	return /* @__PURE__ */ g("li", {
		className: "flex flex-col gap-2 py-3 first:pt-0 last:pb-0",
		"aria-current": n ? "date" : void 0,
		children: [/* @__PURE__ */ h("time", {
			dateTime: t.date,
			title: i?.full,
			className: `text-label ${n ? "text-primary-text" : ""}`,
			children: D(t.date, r)
		}), /* @__PURE__ */ h("ul", {
			className: "flex flex-col gap-2 text-sm",
			children: t.events.map((e, t) => /* @__PURE__ */ h("li", { children: /* @__PURE__ */ h(T, { event: e }) }, t))
		})]
	});
}
function T({ event: t }) {
	let n = e(t.at, {
		format: "time",
		locale: o(),
		timeZone: c()
	}), r = /* @__PURE__ */ g(m, { children: [
		/* @__PURE__ */ h(i, {
			color: t.kind === "meetup" ? "info" : "gray",
			className: "me-1",
			children: t.kind === "meetup" ? "Meetup" : "Post"
		}),
		n && /* @__PURE__ */ g("time", {
			dateTime: n.machine,
			title: n.full,
			className: "tabular-nums",
			children: [n.text, " "]
		}),
		t.title
	] }), a = "line-clamp-3 wrap-anywhere";
	return t.url ? /* @__PURE__ */ h(u, {
		href: t.url,
		title: t.title,
		className: `${a} underline-offset-4 hover:underline`,
		children: r
	}) : /* @__PURE__ */ h("span", {
		title: t.title,
		className: a,
		children: r
	});
}
function E(e, t) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(t, {
		weekday: "short",
		timeZone: "UTC"
	});
}
function D(e, t) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(t, {
		weekday: "long",
		day: "numeric",
		month: "long",
		timeZone: "UTC"
	});
}
function O(e, t, n = "long") {
	return (/* @__PURE__ */ new Date(`${e}-01T00:00:00Z`)).toLocaleDateString(t, {
		month: n,
		year: "numeric",
		timeZone: "UTC"
	});
}
export { v as default };
