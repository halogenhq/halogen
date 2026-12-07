import { Button as e, Input as t } from "@halogenhq/react";
import { jsx as n, jsxs as r } from "react/jsx-runtime";
// resources/js/halogen/components/map-picker.tsx
function i({ component: i, value: a, onChange: o, onBlur: s, id: c, ariaDescribedBy: l, error: u, disabled: d }) {
	let { center: f, zoom: p } = i.props, m = a && typeof a == "object" && !Array.isArray(a) ? a : null, h = (e, t) => o({
		lat: m?.lat ?? null,
		lng: m?.lng ?? null,
		[e]: t === "" ? null : Number(t)
	}), g = (e, r, i) => /* @__PURE__ */ n(t, {
		id: i,
		type: "number",
		step: "any",
		"aria-label": r,
		"aria-describedby": l,
		"aria-invalid": !!u,
		value: m?.[e]?.toString() ?? "",
		disabled: d,
		onBlur: s,
		onChange: (t) => h(e, t.target.value)
	});
	return /* @__PURE__ */ r("div", {
		className: "flex flex-col gap-2",
		"data-map-picker": "",
		children: [/* @__PURE__ */ r("div", {
			className: "grid grid-cols-2 gap-2",
			children: [g("lat", "Latitude", c), g("lng", "Longitude", `${c}-lng`)]
		}), /* @__PURE__ */ r("div", {
			className: "flex items-center gap-2",
			children: [/* @__PURE__ */ n(e, {
				type: "button",
				variant: "outline",
				disabled: d,
				onClick: () => o({
					lat: f[0],
					lng: f[1]
				}),
				children: "Use the center"
			}), /* @__PURE__ */ r("span", {
				className: "text-sm text-muted-foreground",
				children: ["Zoom ", p]
			})]
		})]
	});
}
export { i as default };
