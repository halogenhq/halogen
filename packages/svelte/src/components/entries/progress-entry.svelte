<script lang="ts">
    import type { ProgressEntry } from '@halogenhq/core';
    import { ownMaxValue } from '@halogenhq/core/progress';
    import { ProgressFigure } from '@/components/columns/progress-column';

    let {
        component,
        value,
        values,
    }: { component: ProgressEntry; value: unknown; values?: Readonly<Record<string, unknown>> } = $props();
</script>

<div class="flex text-sm text-foreground">
    <ProgressFigure
        format={component}
        {value}
        max={(values && ownMaxValue(values, component.name)) ?? component.maxValue}
        label={component.label}
        placeholder={component.placeholder}
        class="w-32"
    />
</div>
