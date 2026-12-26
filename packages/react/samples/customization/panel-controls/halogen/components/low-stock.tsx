import type { CustomWidgetProps } from '@halogenhq/core';
import { ActionButton, Section, StatusBadge } from '@halogenhq/react';

type LowStockData = { products: { name: string; units: number }[] };

export default function LowStock({ props }: CustomWidgetProps<LowStockData>) {
    return (
        <Section title="Low stock" actions={<ActionButton view="link">Order more</ActionButton>}>
            <ul>
                {props.products.map(({ name, units }) => (
                    <li key={name}>
                        {name} <StatusBadge color="warning">{units}</StatusBadge>
                    </li>
                ))}
            </ul>
        </Section>
    );
}
