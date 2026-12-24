// What a chart without a height of its own holds, so that the charts of a row and their placeholders agree. Those above
// a list are lower, as the list is what the user came for, and lower still beside its counts.
export const CHART_HEIGHT = { regular: 256, compact: 160, band: 148 } as const;

export type ChartSize = keyof typeof CHART_HEIGHT;
