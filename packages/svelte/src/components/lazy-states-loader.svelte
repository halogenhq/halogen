<script lang="ts">
    import { LAZY } from '@halogenhq/core/table';
    import { WhenVisible } from '@inertiajs/svelte';

    // Asks for the lazy columns' values of the rows that `keys` names, once the table shows.
    let { keys, onLoaded }: { keys: string[]; onLoaded: () => void } = $props();
</script>

<div aria-hidden="true" class="pointer-events-none absolute inset-0 *:h-full">
    <WhenVisible
        data="lazyStates"
        params={{ data: { [LAZY]: keys }, preserveUrl: true, onSuccess: () => onLoaded() }}
        always
    />
</div>
