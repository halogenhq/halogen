import { jsx as e, jsxs as t } from "react/jsx-runtime";
// resources/js/halogen/components/location.tsx
function n({ column: n, value: r }) {
	return r ? /* @__PURE__ */ t(a, {
		location: r,
		zoom: n.props.zoom,
		children: [
			r.lat.toFixed(4),
			", ",
			r.lng.toFixed(4)
		]
	}) : /* @__PURE__ */ e("span", {
		className: "text-muted-foreground",
		children: "—"
	});
}
function r({ component: t, value: n }) {
	let { zoom: r, openMap: a, noLocation: o } = t.props;
	return /* @__PURE__ */ e(i, {
		location: n,
		zoom: r,
		openMap: a,
		noLocation: o
	});
}
function i({ location: t, zoom: n, openMap: r, noLocation: i }) {
	if (!t) return /* @__PURE__ */ e("span", {
		className: "text-muted-foreground",
		children: i
	});
	let o = `${t.lat.toFixed(4)}, ${t.lng.toFixed(4)}`;
	return /* @__PURE__ */ e(a, {
		location: t,
		zoom: n,
		children: r.replace(":place", o)
	});
}
function a({ location: { lat: t, lng: n }, zoom: r, children: i }) {
	return /* @__PURE__ */ e("a", {
		href: `https://www.openstreetmap.org/?mlat=${t}&mlon=${n}#map=${r}/${t}/${n}`,
		target: "_blank",
		rel: "noreferrer",
		className: "relative hit-area underline underline-offset-4",
		children: i
	});
}
export { n as LocationColumn, r as LocationEntry, i as PlaceLink };
