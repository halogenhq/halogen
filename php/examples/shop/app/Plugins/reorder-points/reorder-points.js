// The reorder points' asset module, which the panel serves at `/vendor/reorder-points/`. A plain ES module that imports no
// framework, so that it runs on whatever renderer draws the panel, which loads the element's module the first time a page
// shows it.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockAlertsReorderPoint', 'stock-alerts-reorder-point', () => import('./reorder-point-field.js'));
