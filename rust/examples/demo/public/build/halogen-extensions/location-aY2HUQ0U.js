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
	return /* @__PURE__ */ e(i, {
		location: n,
		zoom: t.props.zoom
	});
}
function i({ location: n, zoom: r }) {
	return n ? /* @__PURE__ */ t(a, {
		location: n,
		zoom: r,
		children: [
			"Open the map at ",
			n.lat.toFixed(4),
			", ",
			n.lng.toFixed(4)
		]
	}) : /* @__PURE__ */ e("span", {
		className: "text-muted-foreground",
		children: "No location"
	});
}
function a({ location: { lat: t, lng: n }, zoom: r, children: i }) {
	return /* @__PURE__ */ e("a", {
		href: `https://www.openstreetmap.org/?mlat=${t}&mlon=${n}#map=${r}/${t}/${n}`,
		target: "_blank",
		rel: "noreferrer",
		className: "underline underline-offset-4",
		children: i
	});
}
export { n as LocationColumn, r as LocationEntry, i as PlaceLink };
