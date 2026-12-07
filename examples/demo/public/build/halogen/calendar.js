import { formatDate as e } from "@halogenhq/core";
import { Badge as t, Button as n, Card as r, CardContent as i, toast as a, useIsRequesting as o, useTimeZone as s } from "@halogenhq/react";
import { HttpResponseError as c } from "@inertiajs/core";
import { Link as l, router as u, useHttp as d } from "@inertiajs/react";
import { useState as f } from "react";
import { Fragment as p, jsx as m, jsxs as h } from "react/jsx-runtime";
// resources/js/halogen/pages/calendar.tsx
function g({ props: e }) {
	let t = v(e.moveUrl);
	return /* @__PURE__ */ m(r, { children: /* @__PURE__ */ h(i, {
		className: "flex flex-col gap-3 overflow-x-auto",
		children: [/* @__PURE__ */ h("nav", {
			"aria-label": "Months",
			className: "flex items-center justify-between gap-2",
			children: [
				/* @__PURE__ */ m(_, {
					month: e.previousMonth,
					rel: "prev"
				}),
				/* @__PURE__ */ m("h2", {
					className: "font-medium",
					children: C(e.month)
				}),
				/* @__PURE__ */ m(_, {
					month: e.nextMonth,
					rel: "next"
				})
			]
		}), /* @__PURE__ */ h("table", {
			className: "w-full min-w-2xl table-fixed text-sm",
			"data-calendar": e.month,
			children: [
				/* @__PURE__ */ h("caption", {
					className: "sr-only",
					children: ["Posts and meetups in ", C(e.month)]
				}),
				/* @__PURE__ */ m("thead", { children: /* @__PURE__ */ m("tr", { children: e.weeks[0].map((e) => /* @__PURE__ */ m("th", {
					scope: "col",
					className: "px-2 py-1 text-start font-medium text-muted-foreground",
					children: S(e.date)
				}, e.date)) }) }),
				/* @__PURE__ */ m("tbody", { children: e.weeks.map((e) => /* @__PURE__ */ m("tr", { children: e.map((e) => /* @__PURE__ */ m(b, {
					day: e,
					move: t
				}, e.date)) }, e[0].date)) })
			]
		})]
	}) });
}
function _({ month: e, rel: t }) {
	return /* @__PURE__ */ m(n, {
		variant: "outline",
		size: "sm",
		render: /* @__PURE__ */ m(l, {
			href: `?month=${e}`,
			only: ["props"],
			preserveScroll: !0,
			rel: t,
			"aria-label": C(e)
		}),
		children: t === "prev" ? `← ${C(e)}` : `${C(e)} →`
	});
}
function v(e) {
	let [t, n] = f(null), r = o(), i = d({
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
				}), u.reload({ only: ["props"] });
			}, (e) => void a({
				status: "danger",
				title: y(e)
			}));
		}
	} : null;
}
function y(e) {
	if (e instanceof c) try {
		let { message: t } = JSON.parse(e.response.data);
		if (typeof t == "string" && t) return t;
	} catch {}
	return "The meetup stays on its day.";
}
function b({ day: t, move: n }) {
	let r = e("date", t.date), [i, a] = f(!1), o = n?.dragged != null;
	return /* @__PURE__ */ h("td", {
		className: `h-24 border p-1 align-top ${t.inMonth ? "" : "text-muted-foreground"} ${i ? "bg-muted" : ""}`,
		"data-day": t.date,
		onDragOver: (e) => {
			o && (e.preventDefault(), a(!0));
		},
		onDragLeave: () => a(!1),
		onDrop: (e) => {
			e.preventDefault(), a(!1), n?.drop(t.date);
		},
		children: [/* @__PURE__ */ m("time", {
			dateTime: t.date,
			title: r?.full,
			className: "tabular-nums",
			children: Number(t.date.slice(8))
		}), t.events.length > 0 && /* @__PURE__ */ m("ul", {
			className: "mt-1 flex flex-col gap-1",
			children: t.events.map((e, t) => /* @__PURE__ */ m("li", {
				draggable: !!n && e.meetup !== null,
				onDragStart: (t) => {
					t.dataTransfer.effectAllowed = "move", n?.drag(e.meetup);
				},
				onDragEnd: () => n?.drag(null),
				children: /* @__PURE__ */ m(x, { event: e })
			}, t))
		})]
	});
}
function x({ event: n }) {
	let r = e("time", n.at, { timeZone: s() }), i = /* @__PURE__ */ h(p, { children: [
		/* @__PURE__ */ m(t, {
			variant: "secondary",
			className: "me-1",
			children: n.kind === "meetup" ? "Meetup" : "Post"
		}),
		r && /* @__PURE__ */ h("time", {
			dateTime: r.machine,
			title: r.full,
			className: "tabular-nums",
			children: [r.text, " "]
		}),
		n.title
	] });
	return n.url ? /* @__PURE__ */ m(l, {
		href: n.url,
		className: "block underline-offset-4 hover:underline",
		children: i
	}) : /* @__PURE__ */ m("span", {
		className: "block",
		children: i
	});
}
function S(e) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(void 0, {
		weekday: "short",
		timeZone: "UTC"
	});
}
function C(e) {
	return (/* @__PURE__ */ new Date(`${e}-01T00:00:00Z`)).toLocaleDateString(void 0, {
		month: "long",
		year: "numeric",
		timeZone: "UTC"
	});
}
export { g as default };
