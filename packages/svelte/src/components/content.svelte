<script lang="ts">
    import type { Content } from '@/types';

    let { of }: { of?: Content } = $props();
</script>

{#if typeof of === 'function'}{@render of()}{:else}{of}{/if}
