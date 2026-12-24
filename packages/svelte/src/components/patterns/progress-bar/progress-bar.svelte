<script lang="ts">
    import type { Color } from '@halogenhq/core';
    import { Progress } from '@/components/ui/progress';
    import { barStyle } from './bar-style';

    // A task's progress in percent, or `value` toward `max`: named by `label`, and read as `valueText` where the
    // percentage says too little. The bar takes its width from its class.
    let {
        value,
        max,
        label,
        valueText,
        color,
        class: className,
    }: {
        value: number;
        max?: number;
        label: string;
        valueText?: string;
        color?: Color;
        class?: string;
    } = $props();
</script>

<Progress
    {value}
    {max}
    aria-label={label}
    getValueLabel={valueText === undefined ? undefined : () => valueText}
    class={className}
    style={barStyle(color)}
/>
