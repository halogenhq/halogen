import { computed as e, createBlock as t, createCommentVNode as n, createElementBlock as r, createElementVNode as i, createTextVNode as a, createVNode as o, defineComponent as s, openBlock as c, toDisplayString as l, unref as u, withCtx as d } from "vue";
import { StatusBadge as f, useFormattingLocale as p, useTimeZone as m } from "@halogenhq/vue";
import { Link as h } from "@inertiajs/vue3";
import { t as g } from "./place-link-83f5X-bv.js";
// ../../../packages/core/dist/formatted-date.js
var _ = [
	["year", 31536e3],
	["month", 2592e3],
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function v(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
	let s = /^\d{4}-\d{2}-\d{2}$/.test(e), c = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), l = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), u = new Date(l ? `1970-01-01T${e}Z` : c ? `${e}Z` : e);
	if (Number.isNaN(u.getTime())) return null;
	let d = { timeZone: s || c || l ? "UTC" : r };
	if (l) {
		let t = o === "short" ? "short" : "medium", r = u.toLocaleTimeString(n, {
			timeStyle: "short",
			...d
		});
		return {
			text: u.toLocaleTimeString(n, {
				timeStyle: t,
				...d
			}),
			machine: e,
			full: r
		};
	}
	let f = {
		date: { dateStyle: a },
		dateTime: {
			dateStyle: a,
			timeStyle: o
		},
		time: { timeStyle: o }
	}, p = u.toLocaleString(n, {
		...s ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...d
	}), m = s || c ? e : u.toISOString();
	return t === "since" ? {
		text: b(c ? y(u, r) : u, i, n),
		machine: m,
		full: p
	} : {
		text: u.toLocaleString(n, {
			...f[t],
			...d
		}),
		machine: m,
		full: p
	};
}
function y(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		timeZoneName: "longOffset"
	}).formatToParts(e).find((e) => e.type === "timeZoneName")?.value, [, r, i, a] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(n ?? "") ?? [], o = r ? (r === "+" ? 1 : -1) * (Number(i) * 60 + Number(a)) : 0;
	return /* @__PURE__ */ new Date(e.getTime() - o * 6e4);
}
function b(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = _.find(([, e]) => Math.abs(r) >= e) ?? _[_.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// vue/components/next-meetup.vue?vue&type=script&setup=true&lang.ts
var x = {
	key: 0,
	class: "text-sm text-muted-foreground"
}, S = {
	key: 1,
	class: "@container text-sm",
	"data-next-meetup": ""
}, C = { class: "grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]" }, w = { class: "col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center" }, T = { class: "font-medium" }, E = { class: "flex min-w-0 flex-col gap-0.5" }, D = { class: "text-xs text-muted-foreground" }, O = ["datetime", "title"], k = { class: "flex min-w-0 flex-col gap-0.5" }, A = { class: "text-xs text-muted-foreground" }, j = { class: "col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1" }, M = /* @__PURE__ */ s({
	__name: "next-meetup",
	props: {
		widget: {},
		props: {}
	},
	setup(s) {
		let _ = p(), y = m(), b = e(() => s.props.startsAt && v(s.props.startsAt, {
			format: "dateTime",
			locale: _.value,
			timeZone: y.value
		}));
		return (e, p) => s.props.title ? (c(), r("div", S, [i("div", C, [
			i("div", w, [i("p", T, l(s.props.title), 1), o(u(f), { color: s.props.venue ? "info" : "gray" }, {
				default: d(() => [a(l(s.props.venue ? s.props.words.inPerson : s.props.words.online), 1)]),
				_: 1
			}, 8, ["color"])]),
			i("dl", E, [i("dt", D, l(s.props.words.when), 1), i("dd", null, [b.value ? (c(), r("time", {
				key: 0,
				datetime: b.value.machine,
				title: b.value.full
			}, l(b.value.text), 9, O)) : n("", !0)])]),
			i("dl", k, [i("dt", A, l(s.props.words.where), 1), i("dd", null, l(s.props.venue ?? s.props.words.online), 1)]),
			i("div", j, [s.props.location ? (c(), t(g, {
				key: 0,
				location: s.props.location,
				zoom: 15,
				"open-map": s.props.words.openMap
			}, null, 8, ["location", "open-map"])) : n("", !0), s.props.calendarUrl ? (c(), t(u(h), {
				key: 1,
				href: s.props.calendarUrl,
				class: "relative hit-area underline underline-offset-4"
			}, {
				default: d(() => [a(l(s.props.words.calendar), 1)]),
				_: 1
			}, 8, ["href"])) : n("", !0)])
		])])) : (c(), r("p", x, l(s.props.words.none), 1));
	}
});
export { M as default };
