import { registerHalogenElement as e } from "@halogenhq/core/registry";
// src/email-texts.js
e("EmailTextsPreview", "email-texts-preview", () => import("./email-texts-preview.js"));
