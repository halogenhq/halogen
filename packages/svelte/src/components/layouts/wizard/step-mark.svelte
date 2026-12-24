<script lang="ts">
    import type { Step, Wizard } from '@halogenhq/core';
    import CheckIcon from '@lucide/svelte/icons/check';
    import Icon from '@/components/icon.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // A step that the user passed without errors shows the completed icon.
    let {
        step,
        wizard,
        position,
        index,
        errors,
    }: { step: Step; wizard: Wizard; position: number; index: number; errors: number } = $props();
    const t = useTranslator();
</script>

<span
    class={cn(
        'flex size-8 shrink-0 items-center justify-center rounded-full border text-sm font-medium tabular-nums [&_svg]:size-4',
        position === index && 'border-primary bg-primary text-primary-foreground',
        position < index && 'border-primary text-primary-text',
        position > index && 'text-muted-foreground',
        errors > 0 && 'border-destructive bg-transparent text-destructive',
    )}
>
    {#if position < index && errors === 0}
        {#if wizard.completedIcon}
            <Icon name={wizard.completedIcon} aria-hidden="true" />
        {:else}
            <CheckIcon aria-hidden="true" />
        {/if}
        <span class="sr-only">{t('forms.wizard.completed')}</span>
    {:else if step.icon}
        <Icon name={step.icon} />
    {:else}
        {position + 1}
    {/if}
</span>
