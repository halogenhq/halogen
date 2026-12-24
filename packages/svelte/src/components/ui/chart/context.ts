import { getContext, setContext, type Component } from 'svelte';

// Format: { THEME_NAME: CSS_SELECTOR }
export const THEMES = { light: '', dark: '.dark' } as const;

export type ChartConfig = Record<
    string,
    {
        label?: string;
        icon?: Component;
    } & ({ color?: string; theme?: never } | { color?: never; theme: Record<keyof typeof THEMES, string> })
>;

type ChartContext = { readonly config: ChartConfig };

const key = Symbol('chart');

export const setChart = (context: ChartContext) => setContext(key, context);

export function useChart(): ChartContext {
    const context = getContext<ChartContext | undefined>(key);
    if (!context) {
        throw new Error('useChart must be used within a <ChartContainer />');
    }

    return context;
}
