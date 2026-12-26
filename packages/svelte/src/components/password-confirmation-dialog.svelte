<script lang="ts">
    import type { AskedConfirmation } from '@halogenhq/core/password-confirmation';
    import PasswordConfirmationContent from '@/components/password-confirmation-content.svelte';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';

    // Over the page whose action asks for it, with what the confirm page offers.
    let { question }: { question: AskedConfirmation } = $props();
</script>

<ResponsiveDialog bind:open={() => question.open, (next) => next || question.dismiss()}>
    <ResponsiveDialogContent class="gap-5 sm:max-w-sm! [&_[data-slot=field-separator-content]]:bg-popover">
        {#key question.id}
            <PasswordConfirmationContent {question} />
        {/key}
    </ResponsiveDialogContent>
</ResponsiveDialog>
