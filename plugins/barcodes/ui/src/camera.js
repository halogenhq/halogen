/** Whether the page may ask for a camera, which a browser lets no page without HTTPS do. */
export const hasCamera = () => navigator.mediaDevices?.getUserMedia !== undefined;

/** Whether the element loaded, which it does once someone opens the camera. */
export const loadCamera = () =>
    import('./barcodes-camera.js').then(
        () => true,
        () => false,
    );
