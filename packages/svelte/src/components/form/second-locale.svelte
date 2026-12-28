<script lang="ts">
    import { userStorageKey, type ContentLocale, type FormStore } from '@halogenhq/core';
    import { restoreSecondLocale, showSecondLocale } from '@halogenhq/core/content-locales';
    import Columns2Icon from '@lucide/svelte/icons/columns-2';
    import { onMount, untrack } from 'svelte';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { NameTip } from '@/components/patterns/tip';
    import { Toggle } from '@/components/ui/toggle';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';

    // Shows the translatable fields in a second locale too, which the browser keeps for the panel's other forms.
    let {
        store: given,
        locales,
        first,
    }: { store: FormStore; locales: readonly ContentLocale[]; first: string } = $props();
    const store = untrack(() => given);
    const t = useTranslator();
    const auth = useAuth();
    const panel = usePanel();
    const second = useFormSelector(store, (form) => form.secondLocale);
    const others = $derived(locales.filter(({ code }) => code !== first));
    const key = userStorageKey('second-locale', { auth: auth.current, panel: panel.current }, panel.current.path);
    onMount(() => restoreSecondLocale(store, key));
</script>

<NameTip name={t('forms.locales.show_second')}>
    {#snippet render({ props })}
        <Toggle
            {...props}
            size="sm"
            variant="outline"
            bind:pressed={
                () => second.current !== null,
                (pressed) => showSecondLocale(store, key, pressed ? locales[0].code : null)
            }
        >
            <Columns2Icon aria-hidden="true" />
        </Toggle>
    {/snippet}
</NameTip>
{#if second.current !== null && others.length > 1}
    <Segmented
        aria-label={t('forms.locales.second')}
        size="sm"
        bind:value={() => second.current ?? '', (code) => showSecondLocale(store, key, code)}
    >
        {#each others as { code, label } (code)}
            <Segment value={code} class="h-7 text-muted-foreground aria-pressed:text-foreground">{label}</Segment>
        {/each}
    </Segmented>
{/if}
