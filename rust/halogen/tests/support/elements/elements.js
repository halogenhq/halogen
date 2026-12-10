// A host's custom-element module, which registers a page's element by its loader and imports no framework.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('Board', 'fixture-board', () => import('./board.js'));
