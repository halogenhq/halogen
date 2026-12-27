import { customizedDashboard, subscribeToCustomizing } from '@halogenhq/core/dashboard-layout';
import { useSyncExternalStore } from 'react';

// Whether the user customizes the dashboard at `url`.
export function useIsCustomizing(url: string): boolean {
    return useSyncExternalStore(subscribeToCustomizing, customizedDashboard, () => undefined) === url;
}
