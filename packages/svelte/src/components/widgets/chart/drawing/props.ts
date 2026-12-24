import type { Chart } from '@halogenhq/core';
import type { ChartFormats } from '@halogenhq/core/chart';
import type { Measure, Size } from '@halogenhq/core/chart-layout';

export type DrawingProps = {
    data: Chart;
    name: string;
    // One series over the groups of a column colours each group's bar.
    groups: boolean;
    marks: string[];
    format: ChartFormats;
    // The widget says which bucket is still in progress, so that this chunk shares no module with the chart's.
    partial: (row: number) => boolean;
    // Whether the bars say their totals above them, in place of an axis of values (`saysTotals`).
    withTotals?: boolean;
};

// A drawing in the box that `ChartDrawing` measures.
export type SizedProps = DrawingProps & { size: Size; measure: Measure };
