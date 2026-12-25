<script lang="ts">
    import type { Snippet } from 'svelte';
    import { useIsOnCard } from './context';

    let { children }: { children: Snippet } = $props();

    // A band of the list's card: its toolbar, or what stands between that and the rows. One that shows nothing takes no room,
    // at a width of the list's where its only part hides either.
    const isOnCard = useIsOnCard();
</script>

{#if isOnCard}
    <div
        data-slot="list-card-band"
        class="flex min-w-0 flex-col gap-3 px-4 py-3 not-has-[>*:not(.hidden)]:hidden @max-3xl/list:not-has-[>*:not(.hidden,[data-shown-from='3xl'])]:hidden @3xl/list:not-has-[>*:not(.hidden,[data-hidden-from='3xl'])]:hidden @4xl/list:not-has-[>*:not(.hidden,[data-hidden-from])]:hidden"
    >
        {@render children()}
    </div>
{:else}
    {@render children()}
{/if}
