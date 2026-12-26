import { createBlock as e, defineComponent as t, openBlock as n } from "vue";
import { t as r } from "./place-link-83f5X-bv.js";
// vue/components/location-entry.vue
var i = /* @__PURE__ */ t({
	__name: "location-entry",
	props: {
		component: {},
		props: {},
		value: {}
	},
	setup(t) {
		return (i, a) => (n(), e(r, {
			location: t.value,
			zoom: t.props.zoom,
			"open-map": t.props.openMap,
			"no-location": t.props.noLocation
		}, null, 8, [
			"location",
			"zoom",
			"open-map",
			"no-location"
		]));
	}
});
export { i as default };
