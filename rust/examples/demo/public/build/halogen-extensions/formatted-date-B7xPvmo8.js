// ../../../packages/core/dist/formatted-date.js
var e = [
	["year", 31536e3],
	["month", 2592e3],
	["week", 604800],
	["day", 86400],
	["hour", 3600],
	["minute", 60],
	["second", 1]
];
function t(e, { format: t, locale: i, timeZone: a, now: o = Date.now(), dateStyle: s = "medium", timeStyle: c = "short" }) {
	let l = /^\d{4}-\d{2}-\d{2}$/.test(e), u = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), d = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(e), f = new Date(d ? `1970-01-01T${e}Z` : u ? `${e}Z` : e);
	if (Number.isNaN(f.getTime())) return null;
	let p = { timeZone: l || u || d ? "UTC" : a };
	if (d) {
		let t = c === "short" ? "short" : "medium", n = f.toLocaleTimeString(i, {
			timeStyle: "short",
			...p
		});
		return {
			text: f.toLocaleTimeString(i, {
				timeStyle: t,
				...p
			}),
			machine: e,
			full: n
		};
	}
	let m = {
		date: { dateStyle: s },
		dateTime: {
			dateStyle: s,
			timeStyle: c
		},
		time: { timeStyle: c }
	}, h = f.toLocaleString(i, {
		...l ? { dateStyle: "medium" } : {
			dateStyle: "medium",
			timeStyle: "short"
		},
		...p
	}), g = l || u ? e : f.toISOString();
	return t === "since" ? {
		text: r(u ? n(f, a) : f, o, i),
		machine: g,
		full: h
	} : {
		text: f.toLocaleString(i, {
			...m[t],
			...p
		}),
		machine: g,
		full: h
	};
}
function n(e, t) {
	let n = new Intl.DateTimeFormat("en-US", {
		timeZone: t,
		timeZoneName: "longOffset"
	}).formatToParts(e).find((e) => e.type === "timeZoneName")?.value, [, r, i, a] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(n ?? "") ?? [], o = r ? (r === "+" ? 1 : -1) * (Number(i) * 60 + Number(a)) : 0;
	return /* @__PURE__ */ new Date(e.getTime() - o * 6e4);
}
function r(t, n, r) {
	let i = Math.round((t.getTime() - n) / 1e3), [a, o] = e.find(([, e]) => Math.abs(i) >= e) ?? e[e.length - 1];
	return new Intl.RelativeTimeFormat(r, { numeric: "auto" }).format(Math.round(i / o), a);
}
export { t };
