<script lang="ts">
    import type { PasswordConfirmation } from '@halogenhq/core';
    import { dismissConfirmation } from '@halogenhq/core/password-confirmation';
    import PasswordConfirmationContent from '@/components/password-confirmation-content.svelte';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';

    // Over the page whose action asks for it, with what the confirm page offers.
    let {
        open,
        confirmation,
        panelPath,
        loading,
    }: { open: boolean; confirmation: PasswordConfirmation; panelPath: string; loading: boolean } = $props();
</script>

<ResponsiveDialog bind:open={() => open, (next) => next || dismissConfirmation()}>
    <ResponsiveDialogContent class="gap-5 sm:max-w-sm! [&_[data-slot=field-separator-content]]:bg-popover">
        <PasswordConfirmationContent {confirmation} {panelPath} {loading} />
    </ResponsiveDialogContent>
</ResponsiveDialog>
