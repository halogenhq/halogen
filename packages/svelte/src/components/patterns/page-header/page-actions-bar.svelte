<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { cn } from '@/lib/cn';
    import { IN_ACTIONS_BAR } from './context.svelte';
    import InPageHeader from './in-page-header.svelte';

    // The same actions in a bar at the bottom of a phone's window, within the thumb's reach: at their own width once the
    // title has scrolled away, or as a dock that is always there, whose main action fills it. A form's own bar, which
    // holds the page's save, takes its place.
    let { isDock = false, children }: { isDock?: boolean; children: Snippet } = $props();
    setContext(IN_ACTIONS_BAR, true);
</script>

<!-- Two blocks that draw nothing leave the space between them, which keeps `empty:` from matching. -->
<div
    data-page-actions-bar=""
    class={cn(
        'fixed inset-x-0 bottom-0 z-20 flex flex-wrap items-center justify-end gap-2 border-t bg-background px-3 pt-2.5 pb-[calc(env(safe-area-inset-bottom)+(--spacing(2.5)))] not-has-[>*]:hidden [:root:has([data-sticky-action-bar])_&]:hidden',
        isDock
            ? '[&_[data-toolbar-primary]]:min-w-0 [&_[data-toolbar-primary]]:flex-1 [&_[data-toolbar-primary]>*]:flex-1 [&>[role=group]]:grow [&>[role=group]]:basis-40'
            : '[&>[role=group]]:justify-end',
    )}
>
    <InPageHeader {children} />
</div>
