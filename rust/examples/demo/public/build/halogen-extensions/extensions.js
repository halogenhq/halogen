import { registerHalogenComponent as e } from "@halogenhq/core/registry";
// resources/js/halogen-extensions.ts
var t = () => import("./location-DqR9Y_6V.js");
e("MapPicker", () => import("./map-picker-iGspce4r.js")), e("LocationColumn", () => t().then((e) => ({ default: e.LocationColumn }))), e("LocationEntry", () => t().then((e) => ({ default: e.LocationEntry }))), e("NextMeetup", () => import("./next-meetup-DcwHuFKm.js"));
