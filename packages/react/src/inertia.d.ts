import '@inertiajs/core';
import type { Shared, Toast } from './types';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: { toast?: Toast };
        sharedPageProps: Shared;
    }
}
