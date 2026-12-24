<script lang="ts">
    import type { Component } from 'svelte';
    import Suspense from '@/components/suspense.svelte';

    let { Part }: { Part: Component } = $props();
</script>

<Suspense>
    {#snippet fallback()}…{/snippet}
    <Part />
</Suspense>
