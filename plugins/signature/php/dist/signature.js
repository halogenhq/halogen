import { registerHalogenElement as e } from "@halogenhq/core/registry";
e("SignaturePad", "signature-field", () => import("./signature-field.js")), e("SignatureEntry", "signature-entry", () => import("./signature-entry.js"));
