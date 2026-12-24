<script lang="ts">
    import type { CustomLayoutProps } from '@halogenhq/core';
    import type { Component } from 'svelte';

    let { component, slots }: CustomLayoutProps<{ currency: string }, Component> = $props();
</script>

<div class="grid gap-4 border border-dashed p-4">
    <span>{component.props.currency}</span>
    {#each slots as Field, index (index)}
        <Field />
    {/each}
</div>
