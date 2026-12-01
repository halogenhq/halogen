import '@inertiajs/core';
import type { FlashToast, SharedData } from './index';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: { toast?: FlashToast };
        sharedPageProps: SharedData;
    }
}
