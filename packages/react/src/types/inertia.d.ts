import '@inertiajs/core';
import type { SharedData, Toast } from './index';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: { toast?: Toast };
        sharedPageProps: SharedData;
    }
}
