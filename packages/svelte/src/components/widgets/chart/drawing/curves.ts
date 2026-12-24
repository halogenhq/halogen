import type { Chart } from '@halogenhq/core';
import { curveLinear, curveMonotoneX, curveStep, type CurveFactory } from 'd3-shape';

export type Curve = NonNullable<Chart['curve']>;

export const CURVES: Record<Curve, CurveFactory> = {
    linear: curveLinear,
    smooth: curveMonotoneX,
    step: curveStep,
};
