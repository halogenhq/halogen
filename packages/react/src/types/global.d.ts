import '@inertiajs/core';
import type { Flash, LayoutProps, SharedData } from './index';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedData;
        layoutProps: LayoutProps;
    }
}
