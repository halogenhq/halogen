<script lang="ts">
    import { afterVisits, type RevealedValues } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import CopyOnce from '@/components/copy-once.svelte';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { useTranslator } from '@/lib/i18n';

    // The values that an action's run reveals, over the page that the run comes back to once its modal has given the
    // focus back. Neither clicking away nor a reload that carries no flash closes the dialog, since the server never
    // shows them again.
    const page = usePage();
    const t = useTranslator();
    let revealed = $state.raw<RevealedValues>();
    let open = $state(false);
    const flashed = $derived(page.flash.revealedValues);
    $effect(() => {
        const values = flashed;
        if (!values) return;
        void afterVisits().then(() => {
            revealed = values;
            open = true;
        });
    });
</script>

{#if revealed}
    <ResponsiveDialog bind:open={() => open, () => {}} closeOnOutsidePress={false}>
        <ResponsiveDialogContent showCloseButton={false}>
            <CopyOnce
                title={revealed.title}
                description={revealed.description ?? t('actions.reveal.copy_once')}
                values={revealed.values}
                onDone={() => (open = false)}
            />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
{/if}
