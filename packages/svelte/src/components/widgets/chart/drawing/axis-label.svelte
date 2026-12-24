<script module lang="ts">
    import { CHART_LABELS_HOOK } from '@halogenhq/core';

    // How far the text's baseline lies under its place: a capital's height, or half of it.
    const DROP = { under: '0.71em', beside: '0.355em', above: '0em' } as const;
    const HOOK = { [CHART_LABELS_HOOK]: '' };
</script>

<script lang="ts">
    let {
        side = 'beside',
        x,
        y,
        text,
        anchor,
        category,
    }: {
        x: number;
        y: number;
        text: string;
        anchor: 'start' | 'middle' | 'end';
        side?: keyof typeof DROP;
        // Of a category, rather than of a value.
        category?: boolean;
    } = $props();
</script>

<text class="fill-muted-foreground" {...category ? HOOK : undefined} {x} {y} dy={DROP[side]} text-anchor={anchor}>
    {text}
</text>
