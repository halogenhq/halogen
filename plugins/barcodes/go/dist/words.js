// src/parts.js
var e = "inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center gap-1.5 rounded-lg px-2.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50", t = "border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!", n = "bg-primary text-primary-foreground hover:bg-primary/80!", 
// src/words.js
r = () => document.documentElement.lang || void 0;
function i(e) {
	return (t, n = {}) => {
		let i = (e[t] ?? t).split("|");
		return i[function(e, t) {
			if (typeof e != "number" || t === 1) return 0;
			let n = new Intl.PluralRules(r()), i = n.resolvedOptions().pluralCategories, a = [
				"zero",
				"one",
				"two",
				"few",
				"many",
				"other"
			].filter((e) => i.includes(e));
			return Math.min(a.indexOf(n.select(e)), t - 1);
		}(n.count, i.length)].replace(/:(\w+)/g, (e, t) => {
			let i = n[t];
			return i === void 0 ? e : typeof i == "number" ? i.toLocaleString(r()) : String(i);
		});
	};
}
export { n as i, e as n, t as r, i as t };
