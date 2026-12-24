import { createBlock as e, defineComponent as t, openBlock as n } from "vue";
import { t as r } from "./place-link-DmtFEB55.js";
// resources/vue/components/location-entry.vue
var i = /* @__PURE__ */ t({
	__name: "location-entry",
	props: {
		component: {},
		value: {}
	},
	setup(t) {
		return (i, a) => (n(), e(r, {
			location: t.value,
			zoom: t.component.props.zoom,
			"open-map": t.component.props.openMap,
			"no-location": t.component.props.noLocation
		}, null, 8, [
			"location",
			"zoom",
			"open-map",
			"no-location"
		]));
	}
});
export { i as default };
