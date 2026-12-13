// The notice as a React component, which a React panel loads.
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockAlertsNotice', () => import('./stock-alerts-notice.js'));
