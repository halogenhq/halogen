import { registerHalogenElement as e } from "@halogenhq/core/registry";
e("MediaUpload", "media-library-upload", () => import("./media-upload.js").then((e) => e.t)), e("MediaTexts", "media-library-texts", () => import("./media-texts.js"));
