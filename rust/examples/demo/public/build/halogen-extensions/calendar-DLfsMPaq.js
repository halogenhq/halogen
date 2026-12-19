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
	let { words: t } = e, i = b(e.moveUrl, t.stays), a = o(), s = _(c()), l = k(e.month, a), u = e.weeks.flat().filter((e) => e.inMonth && e.events.length > 0);
	return /* @__PURE__ */ g(r, {
		title: l,
		actions: /* @__PURE__ */ g("nav", {
			"aria-label": t.months,
			className: "flex items-center gap-2",
			children: [/* @__PURE__ */ h(y, {
				month: e.previousMonth,
				rel: "prev",
				locale: a
			}), /* @__PURE__ */ h(y, {
				month: e.nextMonth,
				rel: "next",
				locale: a
			})]
		}),
		children: [/* @__PURE__ */ g("table", {
			className: "hidden w-full table-fixed text-sm @2xl:table",
			"data-calendar": e.month,
			children: [
				/* @__PURE__ */ h("caption", {
					className: "sr-only",
					children: S(t.eventsIn, l)
				}),
				/* @__PURE__ */ h("thead", { children: /* @__PURE__ */ h("tr", { children: e.weeks[0].map((e) => /* @__PURE__ */ h("th", {
					scope: "col",
					className: "p-2 text-start font-medium text-muted-foreground",
					children: D(e.date, a)
				}, e.date)) }) }),
				/* @__PURE__ */ h("tbody", { children: e.weeks.map((e) => /* @__PURE__ */ h("tr", { children: e.map((e) => /* @__PURE__ */ h(w, {
					day: e,
					isToday: e.date === s,
					move: i,
					words: t
				}, e.date)) }, e[0].date)) })
			]
		}), /* @__PURE__ */ h("div", {
			className: "@2xl:hidden",
			children: u.length > 0 ? /* @__PURE__ */ h("ol", {
				"aria-label": S(t.eventsIn, l),
				className: "flex flex-col divide-y",
				children: u.map((e) => /* @__PURE__ */ h(T, {
					day: e,
					isToday: e.date === s,
					words: t
				}, e.date))
			}) : /* @__PURE__ */ h(n, {
				title: t.empty,
				description: S(t.emptyDescription, l)
			})
		})]
	});
}
function y({ month: e, rel: n, locale: r }) {
	let i = k(e, r, "short");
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
function b(e, t) {
	let [n, r] = p(null), i = s(), o = f({
		meetup: 0,
		day: ""
	});
	return e ? {
		dragged: i ? null : n,
		drag: r,
		drop: (s) => {
			if (n === null || i) return;
			let c = n;
			r(null), o.transform(() => ({
				meetup: c,
				day: s
			})), o.post(e).then(({ message: e }) => {
				a({
					status: "success",
					title: e
				}), d.reload({ only: ["props"] });
			}, (e) => void a({
				status: "danger",
				title: x(e, t)
			}));
		}
	} : null;
}
function x(e, t) {
	if (e instanceof l) try {
		let { message: t } = JSON.parse(e.response.data);
		if (typeof t == "string" && t) return t;
	} catch {}
	return t;
}
function S(e, t) {
	return e.replace(":month", t);
}
var C = "bg-primary-subtle font-medium text-primary-text";
function w({ day: t, isToday: n, move: r, words: i }) {
	let a = e(t.date, {
		format: "date",
		locale: o()
	}), [s, c] = p(!1), l = r?.dragged != null;
	return /* @__PURE__ */ g("td", {
		className: `h-24 border p-2 align-top ${t.inMonth ? "" : "text-muted-foreground"} ${s ? "bg-muted" : ""}`,
		"data-day": t.date,
		"aria-current": n ? "date" : void 0,
		onDragOver: (e) => {
			l && (e.preventDefault(), c(!0));
		},
		onDragLeave: () => c(!1),
		onDrop: (e) => {
			e.preventDefault(), c(!1), r?.drop(t.date);
		},
		children: [/* @__PURE__ */ h("time", {
			dateTime: t.date,
			title: a?.full,
			className: `-ms-1.5 rounded-md px-1.5 tabular-nums ${n ? C : ""}`,
			children: Number(t.date.slice(8))
		}), t.events.length > 0 && /* @__PURE__ */ h("ul", {
			className: "mt-1 flex flex-col gap-1",
			children: t.events.map((e, t) => /* @__PURE__ */ h("li", {
				draggable: !!r && e.meetup !== null,
				onDragStart: (t) => {
					t.dataTransfer.effectAllowed = "move", r?.drag(e.meetup);
				},
				onDragEnd: () => r?.drag(null),
				children: /* @__PURE__ */ h(E, {
					event: e,
					words: i
				})
			}, t))
		})]
	});
}
function T({ day: t, isToday: n, words: r }) {
	let i = o(), a = e(t.date, {
		format: "date",
		locale: i
	});
	return /* @__PURE__ */ g("li", {
		className: "flex flex-col gap-2 py-3 first:pt-0 last:pb-0",
		"aria-current": n ? "date" : void 0,
		children: [/* @__PURE__ */ h("time", {
			dateTime: t.date,
			title: a?.full,
			className: `text-label ${n ? "text-primary-text" : ""}`,
			children: O(t.date, i)
		}), /* @__PURE__ */ h("ul", {
			className: "flex flex-col gap-2 text-sm",
			children: t.events.map((e, t) => /* @__PURE__ */ h("li", { children: /* @__PURE__ */ h(E, {
				event: e,
				words: r
			}) }, t))
		})]
	});
}
function E({ event: t, words: n }) {
	let r = e(t.at, {
		format: "time",
		locale: o(),
		timeZone: c()
	}), a = /* @__PURE__ */ g(m, { children: [
		/* @__PURE__ */ h(i, {
			color: t.kind === "meetup" ? "info" : "gray",
			className: "me-1",
			children: t.kind === "meetup" ? n.meetup : n.post
		}),
		r && /* @__PURE__ */ g("time", {
			dateTime: r.machine,
			title: r.full,
			className: "tabular-nums",
			children: [r.text, " "]
		}),
		t.title
	] }), s = "line-clamp-3 wrap-anywhere";
	return t.url ? /* @__PURE__ */ h(u, {
		href: t.url,
		title: t.title,
		className: `${s} underline-offset-4 hover:underline`,
		children: a
	}) : /* @__PURE__ */ h("span", {
		title: t.title,
		className: s,
		children: a
	});
}
function D(e, t) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(t, {
		weekday: "short",
		timeZone: "UTC"
	});
}
function O(e, t) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(t, {
		weekday: "long",
		day: "numeric",
		month: "long",
		timeZone: "UTC"
	});
}
function k(e, t, n = "long") {
	return (/* @__PURE__ */ new Date(`${e}-01T00:00:00Z`)).toLocaleDateString(t, {
		month: n,
		year: "numeric",
		timeZone: "UTC"
	});
}
export { v as default };
