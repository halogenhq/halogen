import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

export default function StockBadge({ props, value }: CustomColumnProps<{ color: Color }, number>) {
    return <span className={colorClass(props.color, 'subtle')}>{value ?? 0} in stock</span>;
}
