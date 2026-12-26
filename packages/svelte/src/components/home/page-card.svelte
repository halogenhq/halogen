<script lang="ts">
    import type { HomeItem } from '@halogenhq/core';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import PanelLink from '@/components/panel-link.svelte';
    import { Button } from '@/components/patterns/button';
    import { NavIcon, NavLinkElement } from '@/components/shell/nav-main';
    import { Item, ItemContent, ItemMedia, ItemTitle } from '@/components/ui/item';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The page's link covers its card, under the button that creates a record.
    let { item, create }: HomeItem = $props();
    const t = useTranslator();
    const panel = usePanel();
</script>

<Item
    role="listitem"
    variant="outline"
    data-halogen-card=""
    class="relative flex-nowrap rounded-xl bg-card px-4 has-[a:hover]:bg-muted/50"
>
    <ItemMedia variant="icon" class="text-muted-foreground"><NavIcon link={item} /></ItemMedia>
    <ItemContent class="min-h-7 min-w-0 justify-center">
        <ItemTitle class="line-clamp-2 wrap-anywhere">
            <NavLinkElement
                path={panel.current.path}
                item={{ url: item.url, newTab: item.openUrlInNewTab, active: false }}
                class="outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-2 focus-visible:after:ring-ring"
            >
                {item.label}
            </NavLinkElement>
        </ItemTitle>
    </ItemContent>
    {#if create}
        <Button
            variant="outline"
            size="sm"
            class="relative z-1 shrink-0"
            aria-label={t('resources.actions.new', { label: create.modelLabel })}
        >
            {#snippet render({ props, children, state })}
                <PanelLink {...props} href={create.url}>{@render children?.(state)}</PanelLink>
            {/snippet}
            <PlusIcon data-icon="inline-start" />
            {t('home.new')}
        </Button>
    {/if}
</Item>
