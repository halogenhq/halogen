// src/camera.js
var e = () => navigator.mediaDevices?.getUserMedia !== void 0, t = () => import("./barcodes-camera.js").then(() => !0, () => !1);
export { t as n, e as t };
