import '@halogenhq/core/fonts.css';
import './preview.css';
import * as icons from 'lucide-react';
import { createElement, Fragment, type ElementType, type ReactNode } from 'react';
import * as Recharts from 'recharts';
import { createRoot } from 'react-dom/client';
import { config, months } from './chart';
import { scene } from './frame';
import { scenes, type Draw, type Props, type ToastOptions } from './scenes';

const files = import.meta.glob<Record<string, ElementType>>('../../react/src/components/ui/*.tsx', { eager: true });
const parts = { ...icons, ...Object.assign({}, ...Object.values(files)) } as Record<string, ElementType>;

// A part spreads its props over its own, so it gets a `className` only where the scene has one.
const propsOf = ({ class: className, ...props }: Props = {}) => (className ? { ...props, className } : props);

const draw: Draw<ReactNode> = (type, given, ...children) => {
    const { as, ...props } = given ?? {};
    const element = as ? { render: createElement(parts[as[0]] ?? as[0], propsOf(as[1])) } : {};
    return createElement(parts[type] ?? type, { ...propsOf(props), ...element }, ...children);
};

const chart = () =>
    draw(
        'div',
        { class: 'p-6' },
        draw(
            'ChartContainer',
            { config, class: 'max-w-lg' },
            createElement(
                Recharts.LineChart,
                { data: months, accessibilityLayer: true },
                createElement(Recharts.CartesianGrid, { vertical: false }),
                createElement(Recharts.XAxis, { dataKey: 'month', tickLine: false, axisLine: false }),
                draw('ChartTooltip', { content: draw('ChartTooltipContent') }),
                draw('ChartLegend', { content: draw('ChartLegendContent') }),
                ...Object.keys(config).map((key) =>
                    createElement(Recharts.Line, {
                        key,
                        dataKey: key,
                        stroke: `var(--color-${key})`,
                        isAnimationActive: false,
                    }),
                ),
            ),
        ),
    );

const show = ({ title, ...options }: ToastOptions) =>
    void (parts.toast as unknown as (title: string, options: object) => void)(title, options);

createRoot(document.getElementById('app')!).render(
    createElement(Fragment, null, (scene === 'chart' ? chart() : scenes[scene ?? '']?.(draw, show)) ?? 'No such scene'),
);
