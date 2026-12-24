<script lang="ts">
    import type { RenderHook as Hook, RenderHookComponent } from '@halogenhq/core';
    import { usePage, WhenVisible } from '@inertiajs/svelte';
    import HostComponent from '@/components/host-component.svelte';
    import { cn } from '@/lib/cn';
    import { useRenderHook } from './hooks.svelte';
    import { PLACES } from './places';

    // A component whose props each visit computes for the user on the page waits for the optional shared prop
    // `renderHookProps`, which the page asks for once the component scrolls into view.
    let {
        hook,
        recordKey,
    }: {
        hook: Hook;
        // The row's, in a hook of each row of a table.
        recordKey?: string;
    } = $props();
    const page = usePage<{ renderHookProps?: Record<string, unknown> | null }>();
    const items = useRenderHook(() => hook);
    const place = $derived(PLACES[hook]);

    const bound = (props: unknown) => (recordKey === undefined ? { props } : { props, recordKey });
    const loaded = (key: string) => page.props.renderHookProps?.[key];
</script>

{#snippet component(item: RenderHookComponent)}
    {#if item.propsKey == null}
        <HostComponent name={item.component} props={bound(item.props)} />
    {:else}
        {@const { propsKey } = item}
        <WhenVisible data="renderHookProps">
            {#if loaded(propsKey) !== undefined}
                <HostComponent name={item.component} props={bound(loaded(propsKey))} />
            {/if}
        </WhenVisible>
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
