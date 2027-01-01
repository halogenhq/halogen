/** Whether the page may ask for a camera, which a browser lets no page without HTTPS do. */
export const hasCamera = () => navigator.mediaDevices?.getUserMedia !== undefined;

// The element and the reader load once someone opens the camera.
export const loadCamera = () => import('./barcodes-camera.js');
