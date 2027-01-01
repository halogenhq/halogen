// The Barcodes plugin's asset module, which the plugin embeds and the panel serves at `/vendor/barcodes-panel/`.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('BarcodesImage', 'barcodes-image', () => import('./barcodes-image.js'));
registerHalogenElement('BarcodesInput', 'barcodes-input', () => import('./barcodes-input.js'));
registerHalogenElement('BarcodesScan', 'barcodes-scan', () => import('./barcodes-scan.js'));
registerHalogenElement('BarcodesLabels', 'barcodes-labels', () => import('./barcodes-labels.js'));
