import { computed as e, createBlock as t, createElementBlock as n, createTextVNode as r, defineComponent as i, openBlock as a, toDisplayString as o, withCtx as s } from "vue";
import { t as c } from "./map-link-DkDblBe1.js";
// resources/vue/components/place-link.vue?vue&type=script&setup=true&lang.ts
var l = {
	key: 1,
	class: "text-muted-foreground"
}, u = /* @__PURE__ */ i({
	__name: "place-link",
	props: {
		location: {},
		zoom: {},
		openMap: {},
		noLocation: {}
	},
	setup(i) {
		let u = e(() => i.location && i.openMap.replace(":place", `${i.location.lat.toFixed(4)}, ${i.location.lng.toFixed(4)}`));
		return (e, d) => i.location ? (a(), t(c, {
			key: 0,
			location: i.location,
			zoom: i.zoom
		}, {
			default: s(() => [r(o(u.value), 1)]),
			_: 1
		}, 8, ["location", "zoom"])) : (a(), n("span", l, o(i.noLocation), 1));
	}
});
export { u as t };
