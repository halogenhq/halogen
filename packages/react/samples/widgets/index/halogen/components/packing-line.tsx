import type { CustomWidgetProps } from '@halogenhq/core';

type PackingLineData = { pending: number; processing: number };

export default function PackingLine({ props }: CustomWidgetProps<PackingLineData>) {
    return (
        <p>
            {props.pending} waiting, {props.processing} on the packing table
        </p>
    );
}
