import { jsx as e, jsxs as t } from "react/jsx-runtime";
// resources/js/halogen/components/location.tsx
function n(e) {
	if (!e || typeof e != "object") return null;
	let { lat: t, lng: n } = e;
	return typeof t == "number" && typeof n == "number" ? {
		lat: t,
		lng: n
	} : null;
}
function r({ column: r, value: i }) {
	let a = n(i);
	return a ? /* @__PURE__ */ t(o, {
		point: a,
		zoom: r.props.zoom,
		children: [
			a.lat.toFixed(4),
			", ",
			a.lng.toFixed(4)
		]
	}) : /* @__PURE__ */ e("span", {
		className: "text-muted-foreground",
		children: "—"
	});
}
function i({ component: t, value: n }) {
	return /* @__PURE__ */ e(a, {
		value: n,
		zoom: t.props.zoom
	});
}
function a({ value: r, zoom: i }) {
	let a = n(r);
	return a ? /* @__PURE__ */ t(o, {
		point: a,
		zoom: i,
		children: [
			"Open the map at ",
			a.lat.toFixed(4),
			", ",
			a.lng.toFixed(4)
		]
	}) : /* @__PURE__ */ e("span", {
		className: "text-muted-foreground",
		children: "No location"
	});
}
function o({ point: { lat: t, lng: n }, zoom: r, children: i }) {
	return /* @__PURE__ */ e("a", {
		href: `https://www.openstreetmap.org/?mlat=${t}&mlon=${n}#map=${r}/${t}/${n}`,
		target: "_blank",
		rel: "noreferrer",
		className: "underline underline-offset-4",
		children: i
	});
}
export { r as LocationColumn, i as LocationEntry, a as PlaceLink };
