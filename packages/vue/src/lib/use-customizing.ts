import { customizeDashboard, customizedDashboard, subscribeToCustomizing } from '@halogenhq/core/dashboard-layout';
import { computed, onBeforeUnmount, watch, type ComputedRef } from 'vue';
import { useSnapshot } from '@/lib/use-snapshot';

const customizing = { subscribe: subscribeToCustomizing, getSnapshot: customizedDashboard };

// Whether the user customizes the dashboard at `url`.
export function useIsCustomizing(url: () => string | undefined): ComputedRef<boolean> {
    const customized = useSnapshot(customizing, (current) => current);
    return computed(() => customized.value !== undefined && customized.value === url());
}

// Ends it as the user leaves the dashboard.
export function useEndCustomizing(url: () => string | undefined): void {
    watch(url, () => customizeDashboard(undefined));
    onBeforeUnmount(() => customizeDashboard(undefined));
}
