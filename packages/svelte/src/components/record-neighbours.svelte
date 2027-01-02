<script lang="ts">
    import {
        formatNumber,
        recordCacheTag,
        resourceCacheTag,
        withList,
        type RecordNavigation,
        type Resource,
    } from '@halogenhq/core';
    import { config, Link, router } from '@inertiajs/svelte';
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { Button } from '@/components/patterns/button';
    import { NameTip, SharedTips } from '@/components/patterns/tip';
    import { ButtonGroup } from '@/components/ui/button-group';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useKeyBindings } from '@/lib/use-key-bindings.svelte';

    // The links of `RecordNavigation`, whose code loads for a page that a list led to.
    let {
        neighbours,
        resource,
        page,
        list,
    }: { neighbours: RecordNavigation; resource: Resource; page: 'view' | 'edit'; list: string } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const formattingLocale = useFormattingLocale();
    const { previous, next, position, total } = $derived(neighbours);

    function addressOf(key: string | null) {
        if (key === null) return null;
        const record = `${panel.current.path}/${resource.slug}/${encodeURIComponent(key)}`;
        return withList(page === 'edit' ? `${record}/edit` : record, record, list);
    }
    const links = $derived({ previous: addressOf(previous), next: addressOf(next) });

    const binding = (side: 'previous' | 'next', keys: string) => ({
        id: `halogen:${side}-record`,
        label: t(`resources.navigation.${side}`),
        keys,
        isEnabled: () => links[side] !== null,
        run: () => links[side] !== null && router.visit(links[side]),
    });
    useKeyBindings(() => [binding('previous', 'k'), binding('next', 'j')]);

    const count = (value: number) => formatNumber(value, { locale: formattingLocale.current }) ?? '';
</script>

{#snippet side(name: 'previous' | 'next', key: string | null, Icon: typeof ChevronLeftIcon)}
    {const url = $derived(links[name])}
    {#snippet link({ props, children, state }: any)}
        <Link
            {...props}
            href={url ?? undefined}
            prefetch="click"
            cacheFor={config.get('prefetch.cacheFor')}
            cacheTags={key === null ? [] : [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, key)]}
        >
            {@render children?.(state)}
        </Link>
    {/snippet}
    <NameTip name={t(`resources.navigation.${name}`)}>
        {#snippet render({ props })}
            <Button
                variant="outline"
                size="icon"
                {...props}
                disabled={url === null}
                focusableWhenDisabled
                render={url === null ? undefined : link}
            >
                <Icon aria-hidden="true" class="rtl:rotate-180" />
            </Button>
        {/snippet}
    </NameTip>
{/snippet}

{#if previous !== null || next !== null}
    <!-- One tooltip of both links, outside the button group, which rounds its last part. -->
    <SharedTips>
        <nav aria-label={t('resources.navigation.label')} class="flex items-center gap-2">
            {#if position !== null}
                <span class="text-sm whitespace-nowrap text-muted-foreground tabular-nums @max-lg:sr-only">
                    {total === null
                        ? count(position)
                        : t('resources.navigation.position', { position: count(position), total: count(total) })}
                </span>
            {/if}
            <ButtonGroup>
                {@render side('previous', previous, ChevronLeftIcon)}
                {@render side('next', next, ChevronRightIcon)}
            </ButtonGroup>
        </nav>
    </SharedTips>
{/if}
