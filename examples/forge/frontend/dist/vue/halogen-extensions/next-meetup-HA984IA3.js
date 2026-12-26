import { computed as e, createBlock as t, createCommentVNode as n, createElementBlock as r, createElementVNode as i, createTextVNode as a, createVNode as o, defineComponent as s, openBlock as c, toDisplayString as l, unref as u, withCtx as d } from "vue";
import { StatusBadge as f, useFormattingLocale as p, useTimeZone as m } from "@halogenhq/vue";
import { Link as h } from "@inertiajs/vue3";
import { t as g } from "./place-link-83f5X-bv.js";
// ../../../packages/core/dist/wall-time-CLjszGRm.js
function _(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		hourCycle: "h23",
		year: "numeric",
		month: "2-digit",
		day: "2-digit",
		hour: "2-digit",
		minute: "2-digit",
		second: "2-digit"
	}), r = Object.fromEntries(n.formatToParts(e).map((e) => [e.type, e.value]));
	return `${r.year.padStart(4, "0")}-${r.month}-${r.day}T${r.hour}:${r.minute}:${r.second}`;
}
function v(e, t) {
	let n = Math.floor(e / 1e3) * 1e3;
	return Date.parse(`${_(n, t)}Z`) - n;
}
function y(e, t) {
	let n = Date.parse(`${e}Z`);
	return Number.isNaN(n) ? NaN : n - v(n - v(n, t), t);
}
// ../../../packages/core/dist/formatted-date.js
var b = 2592e6, x = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function S(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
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
	if (t === "since") {
		let t = c ? new Date(y(e, r)) : u;
		return {
			text: (Math.abs(t.getTime() - i) > b ? C(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? w(t, i, n),
			machine: m,
			full: p
		};
	}
	return {
		text: u.toLocaleString(n, {
			...f[t],
			...d
		}),
		machine: m,
		full: p
	};
}
function C(e, { locale: t, timeZone: n, now: r = Date.now() }) {
	let i = S(e, {
		format: "date",
		locale: t,
		timeZone: n,
		now: r
	});
	if (!i || !/^\d{4}-/.test(i.machine)) return null;
	let a = !i.machine.endsWith("Z"), o = { timeZone: a ? "UTC" : n }, s = new Date(a && i.machine.length > 10 ? `${i.machine}Z` : i.machine), c = new Intl.DateTimeFormat("en", {
		year: "numeric",
		...o
	}).format(s) === new Intl.DateTimeFormat("en", {
		year: "numeric",
		timeZone: n
	}).format(r) ? s.toLocaleDateString(t, {
		month: "short",
		day: "numeric",
		...o
	}) : i.text;
	return {
		...i,
		text: c
	};
}
function w(e, t, n) {
	let r = Math.round((e.getTime() - t) / 1e3), [i, a] = x.find(([, e]) => Math.abs(r) >= e) ?? x[x.length - 1];
	return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
}
// vue/components/next-meetup.vue?vue&type=script&setup=true&lang.ts
var T = {
	key: 0,
	class: "text-sm text-muted-foreground"
}, E = {
	key: 1,
	class: "@container text-sm",
	"data-next-meetup": ""
}, D = { class: "grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]" }, O = { class: "col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center" }, k = { class: "font-medium" }, A = { class: "flex min-w-0 flex-col gap-0.5" }, j = { class: "text-xs text-muted-foreground" }, M = ["datetime", "title"], N = { class: "flex min-w-0 flex-col gap-0.5" }, P = { class: "text-xs text-muted-foreground" }, F = { class: "col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1" }, I = /* @__PURE__ */ s({
	__name: "next-meetup",
	props: {
		widget: {},
		props: {}
	},
	setup(s) {
		let _ = p(), v = m(), y = e(() => s.props.startsAt && S(s.props.startsAt, {
			format: "dateTime",
			locale: _.value,
			timeZone: v.value
		}));
		return (e, p) => s.props.title ? (c(), r("div", E, [i("div", D, [
			i("div", O, [i("p", k, l(s.props.title), 1), o(u(f), { color: s.props.venue ? "info" : "gray" }, {
				default: d(() => [a(l(s.props.venue ? s.props.words.inPerson : s.props.words.online), 1)]),
				_: 1
			}, 8, ["color"])]),
			i("dl", A, [i("dt", j, l(s.props.words.when), 1), i("dd", null, [y.value ? (c(), r("time", {
				key: 0,
				datetime: y.value.machine,
				title: y.value.full
			}, l(y.value.text), 9, M)) : n("", !0)])]),
			i("dl", N, [i("dt", P, l(s.props.words.where), 1), i("dd", null, l(s.props.venue ?? s.props.words.online), 1)]),
			i("div", F, [s.props.location ? (c(), t(g, {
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
		])])) : (c(), r("p", T, l(s.props.words.none), 1));
	}
});
export { I as default };
