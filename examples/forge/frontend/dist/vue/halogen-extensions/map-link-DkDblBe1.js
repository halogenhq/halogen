import { createElementBlock as e, defineComponent as t, openBlock as n, renderSlot as r } from "vue";
// resources/vue/components/map-link.vue?vue&type=script&setup=true&lang.ts
var i = ["href"], a = /* @__PURE__ */ t({
	__name: "map-link",
	props: {
		location: {},
		zoom: {}
	},
	setup(t) {
		return (a, o) => (n(), e("a", {
			href: `https://www.openstreetmap.org/?mlat=${t.location.lat}&mlon=${t.location.lng}#map=${t.zoom}/${t.location.lat}/${t.location.lng}`,
			target: "_blank",
			rel: "noreferrer",
			class: "relative hit-area underline underline-offset-4"
		}, [r(a.$slots, "default")], 8, i));
	}
});
export { a as t };
