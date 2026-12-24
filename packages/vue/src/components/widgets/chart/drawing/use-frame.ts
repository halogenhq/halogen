import { computed } from 'vue';
import type { CartesianLayout } from './cartesian-layout';
import type { Plot, Size } from './scale';

const NO_BLEED = { top: 0, bottom: 0, left: 0, right: 0 };

// Holds Unovis's drawing to the plot that the axes lay out, which it would else size by its own marks and axes.
export function plotFrame(size: Size, { left, top, width, height }: Plot) {
    return {
        ...size,
        margin: { left, top, right: size.width - left - width, bottom: size.height - top - height },
        autoMargin: false,
        bleed: NO_BLEED,
        duration: 0,
    };
}

// For lines and areas, whose first and last points stand on the plot's edges. Unovis draws a mirrored scale's shapes
// wrong, so a right-to-left page mirrors the places instead.
export function usePointFrame(props: () => { size: Size; layout: CartesianLayout; rtl: boolean }) {
    const last = computed(() => props().layout.series[0].spans.length - 1);
    const frame = computed(() => {
        const { size, layout } = props();
        const xDomain: [number, number] = last.value === 0 ? [-0.5, 0.5] : [0, last.value];
        return { ...plotFrame(size, layout.plot), xDomain, yDomain: layout.domain, clipPathExtend: 4 };
    });
    const place = (row: number) => (props().rtl ? last.value - row : row);
    return { frame, place };
}
