<script lang="ts">
    import {
        isAboveContent,
        renderHookClass,
        type RenderHook as Hook,
        type RenderHookComponent,
    } from '@halogenhq/core';
    import { usePage, WhenVisible } from '@inertiajs/svelte';
    import HostComponent from '@/components/host-component.svelte';
    import { cn } from '@/lib/cn';
    import { useRenderHook } from './hooks.svelte';

    // The props that each visit computes for the user come with the page above its content, in `pageHookProps`. Any other
    // component's are in the optional `renderHookProps`, which the page asks for once the component scrolls into view.
    let {
        hook,
        recordKey,
    }: {
        hook: Hook;
        // The row's, in a hook of each row of a table.
        recordKey?: string;
    } = $props();
    const page = usePage<{
        pageHookProps?: Record<string, unknown>;
        renderHookProps?: Record<string, unknown> | null;
    }>();
    const items = useRenderHook(() => hook);
    const place = $derived(renderHookClass(hook));

    const bound = (props: unknown) => (recordKey === undefined ? { props } : { props, recordKey });
    const computed = $derived(page.props[isAboveContent(hook) ? 'pageHookProps' : 'renderHookProps']);
    const propsOf = ({ props, propsKey }: RenderHookComponent) => (propsKey == null ? props : computed?.[propsKey]);
</script>

{#snippet drawn(item: RenderHookComponent)}
    {const props = $derived(propsOf(item))}
    {#if props !== undefined}<HostComponent name={item.component} props={bound(props)} />{/if}
{/snippet}

{#snippet component(item: RenderHookComponent)}
    {#if item.propsKey == null || isAboveContent(hook)}
        {@render drawn(item)}
    {:else}
        <WhenVisible data="renderHookProps">{@render drawn(item)}</WhenVisible>
    {/if}
{/snippet}

{#if items.current.length > 0 && place !== null}
    <div data-slot="render-hook" class={cn('not-has-[>:not(:empty)]:hidden', place)}>
        <!-- A block of its own, so that the column's gap applies and a button in it keeps its width. -->
        {#each items.current as item, index (`${item.component}-${index}`)}
            <div class="min-w-0 empty:hidden">{@render component(item)}</div>
        {/each}
    </div>
{:else}
    {#each items.current as item, index (`${item.component}-${index}`)}{@render component(item)}{/each}
{/if}
