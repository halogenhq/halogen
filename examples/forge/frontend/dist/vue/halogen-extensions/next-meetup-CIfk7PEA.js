import { computed as e, createBlock as t, createCommentVNode as n, createElementBlock as r, createElementVNode as i, createTextVNode as a, createVNode as o, defineComponent as s, openBlock as c, toDisplayString as l, unref as u, withCtx as d } from "vue";
import { StatusBadge as f, useFormattingLocale as p, useTimeZone as m } from "@halogenhq/vue";
import { Link as h } from "@inertiajs/vue3";
function g(e, t) {
	let n = Math.floor(e / 1e3) * 1e3;
	return Date.parse(`${(
	// ../../../packages/core/dist/wall-time-CmKlwgxz.js
	function(e, t) {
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
	})(n, t)}Z`) - n;
}
var _ = 864e5, 
// ../../../packages/core/dist/formatted-date.js
v = 2592e6, y = [
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function b(e, { format: t, locale: n, timeZone: r, now: i = Date.now(), dateStyle: a = "medium", timeStyle: o = "short" }) {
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
		let t = c ? new Date(function(e, t) {
			let n = Date.parse(`${e}Z`);
			if (Number.isNaN(n)) return NaN;
			let r = g(n - _, t), i = g(n + _, t), a = (e) => g(n - e, t) === e;
			return n - (a(r) || !a(i) ? r : i);
		}(e, r)) : u;
		return {
			text: (Math.abs(t.getTime() - i) > v ? x(e, {
				locale: n,
				timeZone: r,
				now: i
			}) : null)?.text ?? function(e, t, n) {
				let r = Math.round((e.getTime() - t) / 1e3), [i, a] = y.find(([, e]) => Math.abs(r) >= e) ?? y[y.length - 1];
				return new Intl.RelativeTimeFormat(n, { numeric: "auto" }).format(Math.round(r / a), i);
			}(t, i, n),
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
function x(e, { locale: t, timeZone: n, now: r = Date.now() }) {
	let i = b(e, {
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
// vue/components/place-link.vue?vue&type=script&setup=true&lang.ts
var S = ["href"], 
// vue/components/place-link.vue
C = /*@__PURE__*/ s({
	__name: "place-link",
	props: {
		location: {},
		openMap: {}
	},
	setup(t) {
		let n = e(() => t.openMap.replace(":place", `${t.location.lat.toFixed(4)}, ${t.location.lng.toFixed(4)}`));
		return (e, i) => (c(), r("a", {
			href: `https://www.openstreetmap.org/?mlat=${t.location.lat}&mlon=${t.location.lng}#map=15/${t.location.lat}/${t.location.lng}`,
			target: "_blank",
			rel: "noreferrer",
			class: "relative hit-area underline underline-offset-4"
		}, l(n.value), 9, S));
	}
}), 
// vue/components/next-meetup.vue?vue&type=script&setup=true&lang.ts
w = {
	key: 0,
	class: "text-sm text-muted-foreground"
}, T = {
	key: 1,
	class: "@container text-sm",
	"data-next-meetup": ""
}, E = { class: "grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]" }, D = { class: "col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center" }, O = { class: "font-medium" }, k = { class: "flex min-w-0 flex-col gap-0.5" }, A = { class: "text-xs text-muted-foreground" }, j = ["datetime", "title"], M = { class: "flex min-w-0 flex-col gap-0.5" }, N = { class: "text-xs text-muted-foreground" }, P = { class: "col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1" }, 
// vue/components/next-meetup.vue
F = /*@__PURE__*/ s({
	__name: "next-meetup",
	props: {
		widget: {},
		props: {}
	},
	setup(s) {
		let g = p(), _ = m(), v = e(() => s.props.startsAt && b(s.props.startsAt, {
			format: "dateTime",
			locale: g.value,
			timeZone: _.value
		}));
		return (e, p) => s.props.title ? (c(), r("div", T, [i("div", E, [
			i("div", D, [i("p", O, l(s.props.title), 1), o(u(f), { color: s.props.venue ? "info" : "gray" }, {
				default: d(() => [a(l(s.props.venue ? s.props.words.inPerson : s.props.words.online), 1)]),
				_: 1
			}, 8, ["color"])]),
			i("dl", k, [i("dt", A, l(s.props.words.when), 1), i("dd", null, [v.value ? (c(), r("time", {
				key: 0,
				datetime: v.value.machine,
				title: v.value.full
			}, l(v.value.text), 9, j)) : n("", !0)])]),
			i("dl", M, [i("dt", N, l(s.props.words.where), 1), i("dd", null, l(s.props.venue ?? s.props.words.online), 1)]),
			i("div", P, [s.props.location ? (c(), t(C, {
				key: 0,
				location: s.props.location,
				"open-map": s.props.words.openMap
			}, null, 8, ["location", "open-map"])) : n("", !0), s.props.calendarUrl ? (c(), t(u(h), {
				key: 1,
				href: s.props.calendarUrl,
				class: "relative hit-area underline underline-offset-4"
			}, {
				default: d(() => [a(l(s.props.words.calendar), 1)]),
				_: 1
			}, 8, ["href"])) : n("", !0)])
		])])) : (c(), r("p", w, l(s.props.words.none), 1));
	}
});
export { F as default };
