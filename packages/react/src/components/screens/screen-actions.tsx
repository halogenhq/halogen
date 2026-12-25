import type { SavedScreen, ScreenSource } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { EllipsisIcon, RefreshCwIcon } from 'lucide-react';
import { useState } from 'react';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/patterns/button';
import { RenameDialog } from '@/components/rename-dialog';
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
import { usePanel } from '@/lib/panel-context';
import { toastErrors } from '@/lib/writes';

const TITLE_LIMIT = 120;

// A screen's page reads it anew with **Refresh**. A screen of a conversation is saved, and another user's is copied,
// each opening the user's own. The owner of a saved one shares, pins, renames and deletes it. Each write is a visit,
// whose page brings the sidebar's pinned screens and the server's toast.
export function ScreenActions({ saved, source }: { saved?: SavedScreen; source?: ScreenSource }) {
    const t = useTranslator();
    const { assistant } = usePanel();
    const screensUrl = assistant?.screensUrl;
    const [busy, setBusy] = useState(false);
    const [dialog, setDialog] = useState<'rename' | 'delete' | null>(null);

    const writing = { onStart: () => setBusy(true), onFinish: () => setBusy(false), onError: toastErrors };
    const change = (changes: { shared?: boolean; pinned?: boolean }) =>
        saved && router.patch(saved.url, changes, { ...writing, preserveScroll: true, preserveState: true });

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

    return (
        <div className="flex items-center gap-2">
            <Button variant="outline" onClick={() => router.reload({ only: ['view'] })}>
                <RefreshCwIcon aria-hidden="true" data-icon="inline-start" />
                {t('screens.refresh')}
            </Button>
            {source && screensUrl && (
                <Button
                    disabled={busy}
                    aria-busy={busy || undefined}
                    onClick={() => router.post(screensUrl, { source: { ...source } }, writing)}
                >
                    {t('screens.save')}
                </Button>
            )}
            {saved && !saved.isOwn && screensUrl && (
                // The copy is the viewer's own and private.
                <Button
                    disabled={busy}
                    aria-busy={busy || undefined}
                    onClick={() => router.post(screensUrl, { copy: saved.id }, writing)}
                >
                    {t('screens.copy')}
                </Button>
            )}
            {saved?.isOwn && screensUrl && (
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={<Button variant="outline" size="icon" aria-label={t('actions.more')} disabled={busy} />}
                    >
                        <EllipsisIcon aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-auto min-w-48">
                        <DropdownMenuGroup>
                            {/* A user who may no longer share still stops sharing. */}
                            {(assistant?.canShareScreens || saved.shared) && (
                                <DropdownMenuCheckboxItem
                                    checked={saved.shared === true}
                                    onCheckedChange={(shared) => void change({ shared })}
                                >
                                    {t('screens.share')}
                                </DropdownMenuCheckboxItem>
                            )}
                            <DropdownMenuCheckboxItem
                                checked={saved.pinned === true}
                                onCheckedChange={(pinned) => void change({ pinned })}
                            >
                                {t('screens.pin')}
                            </DropdownMenuCheckboxItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem onClick={() => setDialog('rename')}>
                                {t('screens.rename')}
                            </DropdownMenuItem>
                            <DropdownMenuItem variant="destructive" onClick={() => setDialog('delete')}>
                                {t('actions.delete')}
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            )}
            {saved && screensUrl && dialog === 'rename' && (
                <RenameDialog
                    title={saved.title}
                    limit={TITLE_LIMIT}
                    onRename={(title) => rename(saved.url, title)}
                    onClose={() => setDialog(null)}
                />
            )}
            {saved && screensUrl && (
                <ConfirmDialog
                    open={dialog === 'delete'}
                    onClose={() => setDialog(null)}
                    title={t('screens.delete.heading', { title: saved.title })}
                    description={t(saved.shared ? 'screens.delete.shared' : 'screens.delete.description')}
                    submit={t('actions.delete')}
                    danger
                    onConfirm={() => router.delete(saved.url, writing)}
                />
            )}
        </div>
    );
}
