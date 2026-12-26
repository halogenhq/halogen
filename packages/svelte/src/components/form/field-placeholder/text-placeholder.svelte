<script lang="ts">
    import { richTextLines } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';

    // The room of a rich editor's text, in its type.
    let { value }: { value: FormDataConvertible } = $props();
</script>

<div class="invisible rich-content px-2.5 py-2 max-md:text-base/relaxed" aria-hidden="true">
    {#each richTextLines(value) as { tag, text }, index (index)}
        <svelte:element this={tag}>{text}</svelte:element>
    {/each}
</div>
