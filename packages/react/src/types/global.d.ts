import '@inertiajs/core';
import type { FlashToast, LayoutProps, SharedData } from './index';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: { toast?: FlashToast };
        sharedPageProps: SharedData;
        layoutProps: LayoutProps;
    }
}
