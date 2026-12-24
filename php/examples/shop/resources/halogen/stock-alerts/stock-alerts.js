// The Stock alerts plugin's asset module, which the plugin embeds with the files it imports, and which the panel serves
// at `/vendor/stock-alerts/`. A plain ES module that imports no framework, so that the plugin runs on whatever renderer
// draws the panel, which loads each element's module the first time a page shows it.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('StockAlertsNotice', 'stock-alerts-notice', () => import('./stock-alerts-notice.js'));
registerHalogenElement('StockAlertsReorderPoint', 'stock-alerts-reorder-point', () =>
    import('./stock-alerts-reorder-point.js'),
);
