import { inject, type Component, type ComputedRef, type InjectionKey } from 'vue';

// Format: { THEME_NAME: CSS_SELECTOR }
export const THEMES = { light: '', dark: '.dark' } as const;

export type ChartConfig = Record<
    string,
    {
        label?: string;
        icon?: Component;
    } & ({ color?: string; theme?: never } | { color?: never; theme: Record<keyof typeof THEMES, string> })
>;

export const CHART_CONTEXT: InjectionKey<{ config: ComputedRef<ChartConfig> }> = Symbol('chart');

export function useChart() {
    const context = inject(CHART_CONTEXT, null);
    if (!context) {
        throw new Error('useChart must be used within a <ChartContainer />');
    }

    return context;
}
