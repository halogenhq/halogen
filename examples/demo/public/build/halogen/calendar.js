import { formatDate as e } from "@halogenhq/core";
import { Button as t, EmptyState as n, Section as r, StatusBadge as i, toast as a, useFormattingLocale as o, useIsRequesting as s, useTimeZone as c } from "@halogenhq/react";
import { HttpResponseError as l } from "@inertiajs/core";
import { Link as u, router as d, useHttp as f } from "@inertiajs/react";
import { useState as p } from "react";
import { Fragment as m, jsx as h, jsxs as g } from "react/jsx-runtime";
// resources/js/halogen/pages/calendar.tsx
function _({ props: e }) {
	let t = y(e.moveUrl), i = o(), a = E(e.month, i), s = e.weeks.flat().filter((e) => e.inMonth && e.events.length > 0);
	return /* @__PURE__ */ g(r, {
		title: a,
		actions: /* @__PURE__ */ g("nav", {
			"aria-label": "Months",
			className: "flex items-center gap-2",
			children: [/* @__PURE__ */ h(v, {
				month: e.previousMonth,
				rel: "prev",
				locale: i
			}), /* @__PURE__ */ h(v, {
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
					children: ["Posts and meetups in ", a]
				}),
				/* @__PURE__ */ h("thead", { children: /* @__PURE__ */ h("tr", { children: e.weeks[0].map((e) => /* @__PURE__ */ h("th", {
					scope: "col",
					className: "px-2 py-1 text-start font-medium text-muted-foreground",
					children: w(e.date, i)
				}, e.date)) }) }),
				/* @__PURE__ */ h("tbody", { children: e.weeks.map((e) => /* @__PURE__ */ h("tr", { children: e.map((e) => /* @__PURE__ */ h(x, {
					day: e,
					move: t
				}, e.date)) }, e[0].date)) })
			]
		}), /* @__PURE__ */ h("div", {
			className: "@2xl:hidden",
			children: s.length > 0 ? /* @__PURE__ */ h("ol", {
				"aria-label": `Posts and meetups in ${a}`,
				className: "flex flex-col divide-y",
				children: s.map((e) => /* @__PURE__ */ h(S, { day: e }, e.date))
			}) : /* @__PURE__ */ h(n, {
				title: "Nothing this month",
				description: `No post or meetup falls in ${a}.`
			})
		})]
	});
}
function v({ month: e, rel: n, locale: r }) {
	let i = E(e, r, "short");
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
function y(e) {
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
				title: b(e)
			}));
		}
	} : null;
}
function b(e) {
	if (e instanceof l) try {
		let { message: t } = JSON.parse(e.response.data);
		if (typeof t == "string" && t) return t;
	} catch {}
	return "The meetup stays on its day.";
}
function x({ day: t, move: n }) {
	let r = e("date", t.date, { locale: o() }), [i, a] = p(!1), s = n?.dragged != null;
	return /* @__PURE__ */ g("td", {
		className: `h-24 border p-1 align-top ${t.inMonth ? "" : "text-muted-foreground"} ${i ? "bg-muted" : ""}`,
		"data-day": t.date,
		onDragOver: (e) => {
			s && (e.preventDefault(), a(!0));
		},
		onDragLeave: () => a(!1),
		onDrop: (e) => {
			e.preventDefault(), a(!1), n?.drop(t.date);
		},
		children: [/* @__PURE__ */ h("time", {
			dateTime: t.date,
			title: r?.full,
			className: "tabular-nums",
			children: Number(t.date.slice(8))
		}), t.events.length > 0 && /* @__PURE__ */ h("ul", {
			className: "mt-1 flex flex-col gap-1",
			children: t.events.map((e, t) => /* @__PURE__ */ h("li", {
				draggable: !!n && e.meetup !== null,
				onDragStart: (t) => {
					t.dataTransfer.effectAllowed = "move", n?.drag(e.meetup);
				},
				onDragEnd: () => n?.drag(null),
				children: /* @__PURE__ */ h(C, { event: e })
			}, t))
		})]
	});
}
function S({ day: t }) {
	let n = o(), r = e("date", t.date, { locale: n });
	return /* @__PURE__ */ g("li", {
		className: "flex flex-col gap-2 py-3 first:pt-0 last:pb-0",
		children: [/* @__PURE__ */ h("time", {
			dateTime: t.date,
			title: r?.full,
			className: "text-label",
			children: T(t.date, n)
		}), /* @__PURE__ */ h("ul", {
			className: "flex flex-col gap-2 text-sm",
			children: t.events.map((e, t) => /* @__PURE__ */ h("li", { children: /* @__PURE__ */ h(C, { event: e }) }, t))
		})]
	});
}
function C({ event: t }) {
	let n = e("time", t.at, {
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
function w(e, t) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(t, {
		weekday: "short",
		timeZone: "UTC"
	});
}
function T(e, t) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(t, {
		weekday: "long",
		day: "numeric",
		month: "long",
		timeZone: "UTC"
	});
}
function E(e, t, n = "long") {
	return (/* @__PURE__ */ new Date(`${e}-01T00:00:00Z`)).toLocaleDateString(t, {
		month: n,
		year: "numeric",
		timeZone: "UTC"
	});
}
export { _ as default };
