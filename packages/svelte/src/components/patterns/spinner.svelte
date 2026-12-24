<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Spinner as RegistrySpinner } from '@/components/ui/spinner';

    // What waits says so in its own words, in the panel's language, so the registry's status and its English name go.
    let props: ComponentProps<typeof RegistrySpinner> = $props();
</script>

<RegistrySpinner role={undefined} aria-label={undefined} aria-hidden="true" {...props} />
