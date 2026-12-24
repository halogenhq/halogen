import type { DashboardProps, FormValues } from '@halogenhq/core';

// What the filters of the page's dashboard draw from, if it has any.
export function dashboardFilters({ dashboard, filters, filterErrors, optionLabels }: DashboardProps) {
    if (!dashboard?.filters) return undefined;
    return {
        dashboard,
        values: (filters ?? {}) as FormValues,
        errors: filterErrors ?? {},
        optionLabels: optionLabels ?? undefined,
    };
}
