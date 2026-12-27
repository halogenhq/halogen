<script module lang="ts">
    import type { MessageKey, SaveFailure } from '@halogenhq/core';

    const FAILURES: Record<SaveFailure, MessageKey> = {
        offline: 'resources.form.offline',
        unreachable: 'resources.form.unreachable',
        refused: 'resources.form.not_saved',
    };
</script>

<script lang="ts">
    import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import { Button } from '@/components/patterns/button';
    import Spinner from '@/components/patterns/spinner.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The form's status, at the end of its actions, or over them on a phone: the first that holds, and with the errors
    // that the changes aren't saved. A screen reader hears it as it changes, and a failed save at once.
    let {
        saving,
        failure,
        errors,
        isDirty,
        saved,
        onRetry,
        onNextError,
    }: {
        saving: boolean;
        failure: SaveFailure | null;
        // How many fields have an error.
        errors: number;
        isDirty: boolean;
        saved: boolean;
        onRetry: () => void;
        // Focuses the next field with an error, as the count of the errors is pressed.
        onNextError?: () => void;
    } = $props();
    const t = useTranslator();
</script>

{#snippet count()}<CircleAlertIcon aria-hidden="true" />{t('forms.layouts.errors', { count: errors })}{/snippet}

<!-- Without a status it takes no line of a phone's bar, and its live region stays. -->
<div
    data-form-status=""
    class="ms-auto flex items-center gap-2 text-sm text-muted-foreground max-sm:order-first max-sm:basis-full max-sm:has-[>[role=status]:only-child:empty]:absolute [&_svg]:size-4 [&_svg]:shrink-0"
>
    <div
        role="status"
        class="flex items-center gap-1.5 not-has-[>svg]:gap-3 max-sm:grow max-sm:not-has-[>svg]:justify-between"
    >
        {#if saving}
            <Spinner />{t('resources.form.saving')}
        {:else if !failure}
            {#if errors > 0}
                {#if onNextError}
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        class="text-destructive hover:text-destructive max-sm:-ms-2.75"
                        onclick={onNextError}
                    >
                        {@render count()}
                    </Button>
                {:else}
                    <span class="flex items-center gap-1.5 text-destructive">{@render count()}</span>
                {/if}
                {#if isDirty}<span>{t('resources.form.dirty')}</span>{/if}
            {:else if isDirty}
                {t('resources.form.dirty')}
            {:else if saved}
                <CircleCheckIcon aria-hidden="true" class="text-success-text" />{t('resources.form.autosaved')}
            {/if}
        {/if}
    </div>
    {#if !saving && failure}
        <div role="alert" class="flex items-center gap-2 text-destructive">
            <span class="flex items-center gap-1.5">
                <CircleAlertIcon aria-hidden="true" />{t(FAILURES[failure])}
            </span>
            <Button type="button" variant="outline" size="sm" class="text-foreground" onclick={onRetry}>
                {t('network.retry')}
            </Button>
        </div>
    {/if}
</div>
