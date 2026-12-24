import { h, render, type Component } from 'vue';
import type { ChartConfig } from './context';

// Unovis takes its tooltip as HTML, so this draws a component to a string, once for each datum.
export function componentToString(config: ChartConfig, component: Component, props?: Record<string, unknown>) {
    const drawn = new Map<unknown, string>();

    return (datum: unknown, x: number | Date): string => {
        const payload = typeof datum === 'object' && datum !== null && 'data' in datum ? datum.data : datum;
        const known = drawn.get(payload);
        if (known !== undefined) return known;

        const container = document.createElement('div');
        render(h(component, { ...props, payload, config, x }), container);
        const html = container.innerHTML;
        render(null, container);
        drawn.set(payload, html);
        return html;
    };
}
