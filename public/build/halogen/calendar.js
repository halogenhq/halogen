import { formatDate as e } from "@halogenhq/core";
import { Button as t, EmptyState as n, Section as r, StatusBadge as i, toast as a, useIsRequesting as o, useTimeZone as s } from "@halogenhq/react";
import { HttpResponseError as c } from "@inertiajs/core";
import { Link as l, router as u, useHttp as d } from "@inertiajs/react";
import { useState as f } from "react";
import { Fragment as p, jsx as m, jsxs as h } from "react/jsx-runtime";
// resources/js/halogen/pages/calendar.tsx
function g({ props: e }) {
	let t = v(e.moveUrl), i = T(e.month), a = e.weeks.flat().filter((e) => e.inMonth && e.events.length > 0);
	return /* @__PURE__ */ h(r, {
		title: i,
		actions: /* @__PURE__ */ h("nav", {
			"aria-label": "Months",
			className: "flex items-center gap-2",
			children: [/* @__PURE__ */ m(_, {
				month: e.previousMonth,
				rel: "prev"
			}), /* @__PURE__ */ m(_, {
				month: e.nextMonth,
				rel: "next"
			})]
		}),
		children: [/* @__PURE__ */ h("table", {
			className: "hidden w-full table-fixed text-sm @2xl:table",
			"data-calendar": e.month,
			children: [
				/* @__PURE__ */ h("caption", {
					className: "sr-only",
					children: ["Posts and meetups in ", i]
				}),
				/* @__PURE__ */ m("thead", { children: /* @__PURE__ */ m("tr", { children: e.weeks[0].map((e) => /* @__PURE__ */ m("th", {
					scope: "col",
					className: "px-2 py-1 text-start font-medium text-muted-foreground",
					children: C(e.date)
				}, e.date)) }) }),
				/* @__PURE__ */ m("tbody", { children: e.weeks.map((e) => /* @__PURE__ */ m("tr", { children: e.map((e) => /* @__PURE__ */ m(b, {
					day: e,
					move: t
				}, e.date)) }, e[0].date)) })
			]
		}), /* @__PURE__ */ m("div", {
			className: "@2xl:hidden",
			children: a.length > 0 ? /* @__PURE__ */ m("ol", {
				"aria-label": `Posts and meetups in ${i}`,
				className: "flex flex-col divide-y",
				children: a.map((e) => /* @__PURE__ */ m(x, { day: e }, e.date))
			}) : /* @__PURE__ */ m(n, {
				title: "Nothing this month",
				description: `No post or meetup falls in ${i}.`
			})
		})]
	});
}
function _({ month: e, rel: n }) {
	let r = T(e, "short");
	return /* @__PURE__ */ h(t, {
		variant: "outline",
		size: "sm",
		className: "relative hit-area",
		render: /* @__PURE__ */ m(l, {
			href: `?month=${e}`,
			only: ["props"],
			preserveScroll: !0,
			rel: n
		}),
		children: [
			n === "prev" && /* @__PURE__ */ m("span", {
				"aria-hidden": "true",
				children: "←"
			}),
			r,
			n === "next" && /* @__PURE__ */ m("span", {
				"aria-hidden": "true",
				children: "→"
			})
		]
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
				children: /* @__PURE__ */ m(S, { event: e })
			}, t))
		})]
	});
}
function x({ day: t }) {
	let n = e("date", t.date);
	return /* @__PURE__ */ h("li", {
		className: "flex flex-col gap-2 py-3 first:pt-0 last:pb-0",
		children: [/* @__PURE__ */ m("time", {
			dateTime: t.date,
			title: n?.full,
			className: "text-label",
			children: w(t.date)
		}), /* @__PURE__ */ m("ul", {
			className: "flex flex-col gap-2 text-sm",
			children: t.events.map((e, t) => /* @__PURE__ */ m("li", { children: /* @__PURE__ */ m(S, { event: e }) }, t))
		})]
	});
}
function S({ event: t }) {
	let n = e("time", t.at, { timeZone: s() }), r = /* @__PURE__ */ h(p, { children: [
		/* @__PURE__ */ m(i, {
			color: t.kind === "meetup" ? "info" : "gray",
			className: "me-1",
			children: t.kind === "meetup" ? "Meetup" : "Post"
		}),
		n && /* @__PURE__ */ h("time", {
			dateTime: n.machine,
			title: n.full,
			className: "tabular-nums",
			children: [n.text, " "]
		}),
		t.title
	] });
	return t.url ? /* @__PURE__ */ m(l, {
		href: t.url,
		className: "block underline-offset-4 hover:underline",
		children: r
	}) : /* @__PURE__ */ m("span", {
		className: "block",
		children: r
	});
}
function C(e) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(void 0, {
		weekday: "short",
		timeZone: "UTC"
	});
}
function w(e) {
	return (/* @__PURE__ */ new Date(`${e}T00:00:00Z`)).toLocaleDateString(void 0, {
		weekday: "long",
		day: "numeric",
		month: "long",
		timeZone: "UTC"
	});
}
function T(e, t = "long") {
	return (/* @__PURE__ */ new Date(`${e}-01T00:00:00Z`)).toLocaleDateString(void 0, {
		month: t,
		year: "numeric",
		timeZone: "UTC"
	});
}
export { g as default };
