import type { CustomWidgetProps } from '@halogenhq/core';

type PackingLineData = { pending: number; processing: number };

export default function PackingLine({ data }: CustomWidgetProps<PackingLineData>) {
    return (
        <p>
            {data.pending} waiting, {data.processing} on the packing table
        </p>
    );
}
