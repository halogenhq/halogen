// The Signature plugin's asset module, which the panel serves at `/vendor/signature-panel/`.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('SignaturePad', 'signature-field', () => import('./signature-field.js'));
registerHalogenElement('SignatureEntry', 'signature-entry', () => import('./signature-entry.js'));
