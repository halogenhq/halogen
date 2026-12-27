<script lang="ts">
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
    import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import { useTranslator } from '@/lib/i18n';
    import MoveButton from './move-button.svelte';

    // They move an item one place each, for who can't drag it. `inline` ones fit in a chip, whose list runs along a line.
    let { value, label, inline = false }: { value: string; label: string; inline?: boolean } = $props();
    const t = useTranslator();
</script>

{#if inline}
    <MoveButton {value} by={-1} size="icon-xs" name={t('forms.fields.chips.move_back', { label })}>
        <ArrowLeftIcon aria-hidden="true" class="rtl:rotate-180" />
    </MoveButton>
    <MoveButton {value} by={1} size="icon-xs" name={t('forms.fields.chips.move_forward', { label })}>
        <ArrowRightIcon aria-hidden="true" class="rtl:rotate-180" />
    </MoveButton>
{:else}
    <MoveButton {value} by={-1} name={t('forms.fields.sortable.move_up', { label })}>
        <ArrowUpIcon aria-hidden="true" />
    </MoveButton>
    <MoveButton {value} by={1} name={t('forms.fields.sortable.move_down', { label })}>
        <ArrowDownIcon aria-hidden="true" />
    </MoveButton>
{/if}
