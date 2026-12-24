import { createBlock as e, createElementBlock as t, createTextVNode as n, defineComponent as r, openBlock as i, toDisplayString as a, withCtx as o } from "vue";
import { t as s } from "./map-link-DkDblBe1.js";
// resources/vue/components/location-column.vue?vue&type=script&setup=true&lang.ts
var c = {
	key: 1,
	class: "text-muted-foreground"
}, l = /* @__PURE__ */ r({
	__name: "location-column",
	props: {
		column: {},
		value: {},
		record: {}
	},
	setup(r) {
		return (l, u) => r.value ? (i(), e(s, {
			key: 0,
			location: r.value,
			zoom: r.column.props.zoom
		}, {
			default: o(() => [n(a(r.value.lat.toFixed(4)) + ", " + a(r.value.lng.toFixed(4)), 1)]),
			_: 1
		}, 8, ["location", "zoom"])) : (i(), t("span", c, "—"));
	}
});
export { l as default };
