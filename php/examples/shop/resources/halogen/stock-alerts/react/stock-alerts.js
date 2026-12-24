// The notice for a panel that React draws. `react` is the panel's own copy.
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockAlertsNotice', () => import('./stock-alerts-notice.js'));
