import type { Flash, LayoutProps, SharedProps } from '@halogenhq/core';
import type { PageProps } from '@inertiajs/core';

// A generated interface has no index signature, so the shared props join Inertia's `PageProps` to stand for any page's.
declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedProps & PageProps;
        layoutProps: LayoutProps;
    }
}
