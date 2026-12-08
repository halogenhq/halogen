import { registerHalogenComponent as e, registerHalogenPage as t } from "@halogenhq/core/registry";
// resources/js/halogen-extensions.ts
var n = () => import("./halogen/location.js");
e("MapPicker", () => import("./halogen/map-picker.js")), e("LocationColumn", () => n().then((e) => ({ default: e.LocationColumn }))), e("LocationEntry", () => n().then((e) => ({ default: e.LocationEntry }))), e("NextMeetup", () => import("./halogen/next-meetup.js")), t("Calendar", () => import("./halogen/calendar.js"));
