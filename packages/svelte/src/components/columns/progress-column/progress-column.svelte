<script lang="ts">
    import { cellState, type ProgressColumn, type ResourceRecord } from '@halogenhq/core';
    import { ownMaxValue } from '@halogenhq/core/progress';
    import CellDescription from '@/components/columns/cell-description.svelte';
    import CellLink, { type CellLinkSnippet } from '@/components/columns/cell-link.svelte';
    import ValueTip from '@/components/columns/value-tip.svelte';
    import ProgressFigure from './progress-figure.svelte';

    let {
        column,
        value,
        record,
        description,
        link,
    }: {
        column: ProgressColumn;
        value: unknown;
        record: ResourceRecord;
        description?: string;
        link?: CellLinkSnippet;
    } = $props();
</script>

<CellDescription text={description}>
    <CellLink {link}>
        <ValueTip
            text={cellState(record, column.name)?.tooltip}
            inLink={!!link}
            class="relative hit-area cursor-default text-start"
        >
            <ProgressFigure
                format={column}
                {value}
                max={ownMaxValue(record, column.name) ?? column.maxValue}
                label={column.label}
                placeholder={column.placeholder}
                class="w-16"
            />
        </ValueTip>
    </CellLink>
</CellDescription>
