import type { Dashboard, FormValues, OptionLabels } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';

export type DashboardFiltersProps = {
    dashboard: Dashboard;
    // Validated, or the request's own values when they are invalid.
    values: FormValues;
    errors: Record<string, string>;
    optionLabels?: OptionLabels;
};

export function visit(dashboard: Dashboard, filters: FormValues) {
    router.get(dashboard.url, { filters }, { preserveState: true, preserveScroll: true });
}
