<script lang="ts">
    import { THEMES, type ChartConfig } from './context';

    let { id, config }: { id: string; config: ChartConfig } = $props();

    const colors = $derived(Object.entries(config).filter(([, item]) => item.theme ?? item.color));
    const css = $derived(
        Object.entries(THEMES)
            .map(([theme, prefix]) => {
                const lines = colors.map(
                    ([key, item]) => `  --color-${key}: ${item.theme?.[theme as keyof typeof THEMES] ?? item.color};`,
                );
                return `${prefix} [data-chart=${id}] {\n${lines.join('\n')}\n}`;
            })
            .join('\n'),
    );
</script>

{#if colors.length > 0}
    <!-- A literal style tag would be the component's own, which takes no expression. -->
    <svelte:element this={'style'}>{css}</svelte:element>
{/if}
