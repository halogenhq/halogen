import { registerHalogenComponent as e, registerHalogenIcon as t, registerHalogenPage as n } from "@halogenhq/core/registry";
// resources/js/halogen-extensions.ts
var r = () => import("./halogen/location.js");
e("MapPicker", () => import("./halogen/map-picker.js")), e("LocationColumn", () => r().then((e) => ({ default: e.LocationColumn }))), e("LocationEntry", () => r().then((e) => ({ default: e.LocationEntry }))), e("NextMeetup", () => import("./halogen/next-meetup.js")), n("Calendar", () => import("./halogen/calendar.js")), t("forge-anvil", [["path", {
	d: "M4.5 7.5h15v3H15V21H9V10.5H4.5z",
	fill: "currentColor",
	stroke: "none"
}], ["path", {
	d: "M6 3h12l1.5 3h-15z",
	fill: "currentColor",
	stroke: "none",
	opacity: .55
}]]);
