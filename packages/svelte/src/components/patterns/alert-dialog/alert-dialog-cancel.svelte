<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { AlertDialogCancel as RegistryAlertDialogCancel } from '@/components/ui/alert-dialog';

    let props: ComponentProps<typeof RegistryAlertDialogCancel> = $props();
</script>

<RegistryAlertDialogCancel {...props}>
    {#snippet render({ props, state, children })}
        <Button variant="outline" {...props}>{@render children?.(state)}</Button>
    {/snippet}
</RegistryAlertDialogCancel>
