import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

export default function StockBadge({ column, value }: CustomColumnProps<{ color: Color }, number>) {
    return <span className={colorClass(column.props.color, 'subtle')}>{value ?? 0} in stock</span>;
}
