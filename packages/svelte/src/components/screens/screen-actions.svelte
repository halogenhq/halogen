<script module lang="ts">
    const TITLE_LIMIT = 120;
</script>

<script lang="ts">
    import type { ScreenSource, ScreensShowProps } from '@halogenhq/core';
    import { router, usePage } from '@inertiajs/svelte';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import { Button } from '@/components/patterns/button';
    import RenameDialog from '@/components/rename-dialog.svelte';
    import {
        DropdownMenu,
        DropdownMenuCheckboxItem,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuSeparator,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { toastErrors } from '@/lib/writes';

    // A screen's page reads it anew with **Refresh**. A screen of a conversation is saved, and another user's is copied,
    // each opening the user's own. The owner of a saved one shares, pins, renames and deletes it. Each write is a visit,
    // whose page brings the sidebar's pinned screens and the server's toast.
    const page = usePage<Pick<ScreensShowProps, 'saved' | 'source'>>();
    const { saved, source } = $derived(page.props);
    const t = useTranslator();
    const panel = usePanel();
    const assistant = $derived(panel.current.assistant);
    const screensUrl = $derived(assistant?.screensUrl);
    let busy = $state(false);
    let renaming = $state(false);
    let deleting = $state(false);

    const writing = {
        onStart: () => void (busy = true),
        onFinish: () => void (busy = false),
        onError: toastErrors,
    };
    const refresh = () => router.reload({ only: ['view'] });
    const save = (url: string, screen: ScreenSource) => router.post(url, { source: { ...screen } }, writing);
    const copy = (url: string, id: string) => router.post(url, { copy: id }, writing);
    const change = (url: string, changes: { shared?: boolean; pinned?: boolean }) =>
        router.patch(url, changes, { ...writing, preserveScroll: true, preserveState: true });
    const rename = (url: string, title: string) =>
        new Promise<boolean>((resolve) =>
            router.patch(
                url,
                { title },
                {
                    preserveScroll: true,
                    preserveState: true,
                    onSuccess: () => resolve(true),
                    onError: toastErrors,
                    onFinish: () => resolve(false),
                },
            ),
        );
</script>

<div class="flex items-center gap-2">
    <Button variant="outline" onclick={refresh}>
        <RefreshCwIcon aria-hidden="true" data-icon="inline-start" />{t('screens.refresh')}
    </Button>
    {#if source && screensUrl}
        <Button disabled={busy} aria-busy={busy || undefined} onclick={() => save(screensUrl, source)}>
            {t('screens.save')}
        </Button>
    {/if}
    <!-- The copy is the viewer's own and private. -->
    {#if saved && !saved.isOwn && screensUrl}
        <Button disabled={busy} aria-busy={busy || undefined} onclick={() => copy(screensUrl, saved.id)}>
            {t('screens.copy')}
        </Button>
    {/if}
    {#if saved?.isOwn && screensUrl}
        <DropdownMenu>
            <DropdownMenuTrigger>
                {#snippet render({ props, state, children })}
                    <Button variant="outline" size="icon" aria-label={t('actions.more')} disabled={busy} {...props}>
                        {@render children?.(state)}
                    </Button>
                {/snippet}
                <EllipsisIcon aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-auto min-w-48" align="end">
                <DropdownMenuGroup>
                    <!-- A user who may no longer share still stops sharing. -->
                    {#if assistant?.canShareScreens || saved.shared}
                        <DropdownMenuCheckboxItem
                            bind:checked={() => saved.shared === true, (shared) => change(saved.url, { shared })}
                        >
                            {t('screens.share')}
                        </DropdownMenuCheckboxItem>
                    {/if}
                    <DropdownMenuCheckboxItem
                        bind:checked={() => saved.pinned === true, (pinned) => change(saved.url, { pinned })}
                    >
                        {t('screens.pin')}
                    </DropdownMenuCheckboxItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem onclick={() => (renaming = true)}>{t('screens.rename')}</DropdownMenuItem>
                    <DropdownMenuItem variant="destructive" onclick={() => (deleting = true)}>
                        {t('actions.delete')}
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    {/if}
    {#if saved && screensUrl}
        {#if renaming}
            <RenameDialog
                title={saved.title}
                limit={TITLE_LIMIT}
                onRename={(title) => rename(saved.url, title)}
                onClose={() => (renaming = false)}
            />
        {/if}
        <ConfirmDialog
            bind:open={deleting}
            title={t('screens.delete.heading', { title: saved.title })}
            description={t(saved.shared ? 'screens.delete.shared' : 'screens.delete.description')}
            submit={t('actions.delete')}
            danger
            onConfirm={() => router.delete(saved.url, writing)}
        />
    {/if}
</div>
