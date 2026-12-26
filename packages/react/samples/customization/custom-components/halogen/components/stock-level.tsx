import type { CustomColumnProps } from '@halogenhq/core';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

export default function StockLevel({ props, value }: CustomColumnProps<StockLevelProps, StockLevelValue>) {
    const { reorderAt, fullAt } = props;
    const units = value ?? 0;

    return <meter aria-label={`${units} units`} value={units} max={fullAt} low={reorderAt} optimum={fullAt} />;
}
