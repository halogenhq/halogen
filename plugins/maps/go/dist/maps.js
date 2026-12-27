import { registerHalogenElement as e } from "@halogenhq/core/registry";
e("MapsPicker", "maps-picker", () => import("./maps-picker.js")), e("MapsEntry", "maps-entry", () => import("./maps-entry.js"));
