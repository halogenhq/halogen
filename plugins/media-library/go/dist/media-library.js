import { registerHalogenElement as e } from "@halogenhq/core/registry";
// src/media-library.js
e("MediaUpload", "media-library-upload", () => import("./media-upload.js").then((e) => e.t));
