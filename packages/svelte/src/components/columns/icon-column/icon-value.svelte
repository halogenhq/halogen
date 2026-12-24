<script module lang="ts">
    import type { IconColumn, IconSize } from '@halogenhq/core';

    // The contract's scale: 12, 16, 18, 20, 24 and 32 pixels.
    const SIZES: Record<IconSize, string> = {
        xs: 'size-3',
        sm: 'size-4',
        md: 'size-4.5',
        lg: 'size-5',
        xl: 'size-6',
        '2xl': 'size-8',
    };

    // An entry's `labelBooleans` names a boolean's yes or no as a label would.
    export type IconFormat = Pick<
        IconColumn,
        | 'boolean'
        | 'trueIcon'
        | 'falseIcon'
        | 'trueColor'
        | 'falseColor'
        | 'icons'
        | 'colors'
        | 'labels'
        | 'iconOnly'
        | 'size'
    > & { labelBooleans?: boolean };
</script>

<script lang="ts">
    import { colorClass, iconLabel, type CellState, type Icon as IconName } from '@halogenhq/core';
    import { forValue } from '@/components/columns/color';
    import { isBlank, Placeholder } from '@/components/columns/placeholder';
    import { valueText } from '@/components/columns/text-column';
    import { Tip } from '@/components/patterns/tip';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import IconDrawing from './icon-drawing.svelte';

    // The icon is named by its value's label, or else by yes or no for a boolean and by the value itself.
    let {
        format,
        value,
        own,
        placeholder,
    }: { format: IconFormat; value: unknown; own?: CellState; placeholder?: string | null } = $props();
    const t = useTranslator();
    const named = $derived(forValue(format.labels, value)?.label);

    // `label` names the icon, and `text` stands beside it, or in its tooltip.
    const shown = $derived.by(() => {
        const size = SIZES[format.size ?? 'lg'];
        if (format.boolean) {
            if (typeof value !== 'boolean') return null;
            const tone = own?.color ?? (value ? (format.trueColor ?? 'success') : (format.falseColor ?? 'gray'));
            const label = named ?? t(value ? 'values.true' : 'values.false');
            return {
                name: own?.icon ?? (value ? format.trueIcon : format.falseIcon) ?? undefined,
                class: cn(size, colorClass(tone, 'text')),
                label,
                text: format.labelBooleans ? label : named,
            };
        }
        // Without `icons`, the value names its icon, as an icon picker stores it.
        const self = !format.icons && typeof value === 'string' && value !== '' ? (value as IconName) : undefined;
        const name = own?.icon ?? forValue(format.icons, value)?.icon ?? self;
        if (isBlank(value) || !name) return null;
        const tone = own?.color ?? forValue(format.colors, value)?.color;
        return {
            name,
            class: cn(size, tone && colorClass(tone, 'text')),
            label: named ?? (self ? iconLabel(self) : valueText(value)),
            text: named,
        };
    });

    // Without a label beside it, the icon alone names the value.
    const icon = $derived({
        name: shown?.name,
        boolean: format.boolean ? value === true : null,
        placeholder,
        class: shown?.class,
        ...(shown?.text === undefined || format.iconOnly
            ? { role: 'img' as const, 'aria-label': shown?.label, 'aria-hidden': undefined }
            : { 'aria-hidden': true as const }),
    });
</script>

{#if !shown}
    <Placeholder text={placeholder} />
{:else if shown.text === undefined}
    <IconDrawing {...icon} />
{:else if format.iconOnly}
    <Tip type="label" text={shown.text} class="inline-flex cursor-default rounded-sm">
        {#snippet render({ props })}
            <!-- The focus shows the tooltip. -->
            <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
            <span tabindex="0" {...props}><IconDrawing {...icon} /></span>
        {/snippet}
    </Tip>
{:else}
    <span class="inline-flex items-center gap-1.5"><IconDrawing {...icon} /><span>{shown.text}</span></span>
{/if}
