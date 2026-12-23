import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('MaintenanceBannerNotice', 'maintenance-banner-notice', () => import('./maintenance-banner-notice.js'));
