import type { Chart } from '@halogenhq/core';
import { CurveType } from '@unovis/ts';

export type Curve = NonNullable<Chart['curve']>;

export const CURVES: Record<Curve, CurveType> = {
    linear: CurveType.Linear,
    smooth: CurveType.MonotoneX,
    step: CurveType.Step,
};
