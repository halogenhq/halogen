import { registerHalogenComponent as e, registerHalogenPage as t } from "@halogenhq/core/registry";
// resources/js/halogen-extensions.ts
var n = () => import("./location-DqR9Y_6V.js");
e("MapPicker", () => import("./map-picker-BUboGBHy.js")), e("LocationColumn", () => n().then((e) => ({ default: e.LocationColumn }))), e("LocationEntry", () => n().then((e) => ({ default: e.LocationEntry }))), e("NextMeetup", () => import("./next-meetup-DfmDSXTL.js")), t("Calendar", () => import("./calendar-DLfsMPaq.js"));
