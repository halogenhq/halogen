<script lang="ts">
    import type { DateTimePicker } from '@halogenhq/core';
    import { partsOf, zoneNote } from '@halogenhq/core/date-time';
    import { Tip } from '@/components/patterns/tip';
    import { FieldTitle } from '@/components/ui/field';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { usePickerZone } from './parts.svelte';

    // The zone of `inputs`. Where their dates have different offsets in it, as across a clock change, each names its own.
    let { id, inputs, values }: { id: string; inputs: DateTimePicker[]; values: unknown[] } = $props();
    const t = useTranslator();
    const zone = usePickerZone(() => inputs[0]);
    const locale = useFormattingLocale();
    const lines = $derived.by(() => {
        const offsets = inputs.map((input, index) => {
            const value = values[index];
            const parts = partsOf(typeof value === 'string' ? value : '', input, zone.current);
            return zoneNote(input, parts, zone.current, locale.current)?.offset ?? zone.current;
        });
        return new Set(offsets).size === 1
            ? offsets.slice(0, 1)
            : offsets.map((offset, index) => `${inputs[index].label}: ${offset}`);
    });
</script>

<div data-halogen-time-zone="" class="flex flex-col gap-2">
    <FieldTitle class="min-h-5">{t('forms.fields.date.time_zone')}</FieldTitle>
    <Tip
        type="label"
        text={zone.current}
        class="flex min-h-8 flex-col justify-center text-sm text-muted-foreground tabular-nums"
    >
        {#snippet render({ props })}
            <span {...props} {id}>
                {#each lines as line (line)}<span>{line}</span>{/each}
            </span>
        {/snippet}
    </Tip>
</div>
