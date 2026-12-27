import { customizeDashboard, customizedDashboard, subscribeToCustomizing } from '@halogenhq/core/dashboard-layout';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

const customizing = { subscribe: subscribeToCustomizing, getSnapshot: customizedDashboard };

// Whether the user customizes the dashboard at `url`.
export function useIsCustomizing(url: () => string | undefined): Current<boolean> {
    const customized = useSnapshot(customizing, (current) => current);
    return {
        get current() {
            return customized.current !== undefined && customized.current === url();
        },
    };
}

// Ends it as the user leaves the dashboard.
export function useEndCustomizing(url: () => string | undefined): void {
    const left = $derived(url());
    $effect(() => {
        void left;
        return () => customizeDashboard(undefined);
    });
}
