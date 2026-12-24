<script lang="ts">
    import { ComboboxStatus } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';

    // What a list that isn't empty says under its options, as a request that failed beside those found before.
    let props: ComponentProps<typeof ComboboxStatus> = $props();
</script>

<ComboboxStatus {...props} class="border-t border-border px-2 py-1.5 text-xs text-muted-foreground" />
