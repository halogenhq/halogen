import { registerHalogenElement as e } from "@halogenhq/core/registry";
e("BarcodesImage", "barcodes-image", () => import("./barcodes-image.js")), e("BarcodesInput", "barcodes-input", () => import("./barcodes-input.js")), e("BarcodesScan", "barcodes-scan", () => import("./barcodes-scan.js")), e("BarcodesLabels", "barcodes-labels", () => import("./barcodes-labels.js"));
