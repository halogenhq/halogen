import { registerHalogenComponent as e, registerHalogenPage as t } from "@halogenhq/core/registry";
// resources/js/halogen-extensions.ts
var n = () => import("./location-aY2HUQ0U.js");
e("MapPicker", () => import("./map-picker-BM1JwLVi.js")), e("LocationColumn", () => n().then((e) => ({ default: e.LocationColumn }))), e("LocationEntry", () => n().then((e) => ({ default: e.LocationEntry }))), e("NextMeetup", () => import("./next-meetup-34tnh_TU.js")), t("Calendar", () => import("./calendar-CJRkvxZF.js"));
