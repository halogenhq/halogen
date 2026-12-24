<script module lang="ts">
    export function colorsOf(value: unknown): string[] {
        return (Array.isArray(value) ? value : [value]).filter(
            (color): color is string => typeof color === 'string' && color !== '',
        );
    }
</script>

<script lang="ts">
    import { cn } from '@/lib/cn';

    // The text names the color to everyone who can't tell the swatch apart.
    let { colors, wrap }: { colors: string[]; wrap?: boolean | null } = $props();
</script>

<span data-cell-values="" class={cn('inline-flex items-center gap-x-2 gap-y-1', wrap && 'flex-wrap')}>
    {#each colors as color, index (index)}
        <!-- The text sets the baseline, which an empty swatch would set at its bottom edge. -->
        <span class="inline-flex items-baseline gap-1.5">
            <!-- Set through the element's style, which a strict CSP allows, and ignored when not a color. -->
            <span
                aria-hidden="true"
                class="size-4 shrink-0 self-center rounded-sm border"
                style:background-color={color}
            ></span>
            <span class="font-mono text-xs">{color}</span>
        </span>
    {/each}
</span>
