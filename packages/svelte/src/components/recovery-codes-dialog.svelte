<script lang="ts">
    import { usePage } from '@inertiajs/svelte';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import DownloadIcon from '@lucide/svelte/icons/download';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';

    // Turning the authenticator app on, or replacing the codes, flashes them as `recoveryCodes`. Neither clicking away
    // nor a reload that carries no flash, such as the navigation's badges right after the page, closes the dialog, since
    // the server never shows them again.
    const page = usePage();
    const t = useTranslator();
    let last: string[] | undefined;
    const codes = $derived.by(() => {
        const flashed = page.flash.recoveryCodes;
        if (flashed?.length) last = flashed;
        return last;
    });
    let saved = $state.raw<string[]>();

    function download(text: string) {
        const url = URL.createObjectURL(new Blob([`${text}\n`], { type: 'text/plain' }));
        const link = document.createElement('a');
        link.href = url;
        link.download = 'recovery-codes.txt';
        link.click();
        URL.revokeObjectURL(url);
    }
</script>

{#if codes}
    <ResponsiveDialog bind:open={() => saved !== codes, () => {}} closeOnOutsidePress={false}>
        <ResponsiveDialogContent showCloseButton={false}>
            <DialogHeader>
                <DialogTitle>{t('auth.multi_factor.recovery_codes.title')}</DialogTitle>
                <DialogDescription>{t('auth.multi_factor.recovery_codes.description')}</DialogDescription>
            </DialogHeader>
            <ul class="grid grid-cols-2 gap-2 rounded-md bg-muted p-4 font-mono text-sm">
                {#each codes as code (code)}
                    <li><bdi>{code}</bdi></li>
                {/each}
            </ul>
            <DialogFooter>
                <Button variant="outline" onclick={() => void copyText(codes.join('\n'), t)}>
                    <CopyIcon data-icon="inline-start" aria-hidden="true" />
                    {t('auth.multi_factor.recovery_codes.copy')}
                </Button>
                <Button variant="outline" onclick={() => download(codes.join('\n'))}>
                    <DownloadIcon data-icon="inline-start" aria-hidden="true" />
                    {t('auth.multi_factor.recovery_codes.download')}
                </Button>
                <Button onclick={() => (saved = codes)}>{t('auth.multi_factor.recovery_codes.saved')}</Button>
            </DialogFooter>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
{/if}
