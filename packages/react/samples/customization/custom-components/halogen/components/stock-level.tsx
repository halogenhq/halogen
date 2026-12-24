import type { CustomColumnProps } from '@halogenhq/core';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

export default function StockLevel({ column, value }: CustomColumnProps<StockLevelProps, StockLevelValue>) {
    const { reorderAt, fullAt } = column.props;
    const units = value ?? 0;

    return <meter aria-label={`${units} units`} value={units} max={fullAt} low={reorderAt} optimum={fullAt} />;
}
