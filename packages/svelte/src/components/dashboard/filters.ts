import type { DashboardProps, FormValues } from '@halogenhq/core';

// Whether the page's dashboard has widgets for the user to arrange.
export function canCustomize({ dashboard }: DashboardProps): boolean {
    return !!dashboard?.layout && dashboard.widgets.length + dashboard.layout.hidden.length > 0;
}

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
