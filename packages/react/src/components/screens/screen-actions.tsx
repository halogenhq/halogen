import { isBlankText, type SavedScreen, type ScreenSource } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { EllipsisIcon, PencilIcon, PinIcon, RefreshCwIcon, Trash2Icon, UsersIcon } from 'lucide-react';
import { useId, useState, type FormEvent } from 'react';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { SubmitButton } from '@/components/submit-button';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/patterns/button';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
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

    return (
        <div className="flex items-center gap-2">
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
            <DropdownMenu>
                <DropdownMenuTrigger
                    render={<Button variant="outline" size="icon" aria-label={t('actions.more')} disabled={busy} />}
                >
                    <EllipsisIcon aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="w-auto min-w-48">
                    <DropdownMenuGroup>
                        <DropdownMenuItem onClick={() => router.reload({ only: ['view'] })}>
                            <RefreshCwIcon aria-hidden="true" />
                            {t('screens.refresh')}
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    {saved?.isOwn && screensUrl && (
                        <>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                {/* A user who may no longer share still stops sharing. */}
                                {(assistant?.canShareScreens || saved.shared) && (
                                    <DropdownMenuCheckboxItem
                                        checked={saved.shared === true}
                                        onCheckedChange={(shared) => void change({ shared })}
                                    >
                                        <UsersIcon aria-hidden="true" />
                                        {t('screens.share')}
                                    </DropdownMenuCheckboxItem>
                                )}
                                <DropdownMenuCheckboxItem
                                    checked={saved.pinned === true}
                                    onCheckedChange={(pinned) => void change({ pinned })}
                                >
                                    <PinIcon aria-hidden="true" />
                                    {t('screens.pin')}
                                </DropdownMenuCheckboxItem>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem onClick={() => setDialog('rename')}>
                                    <PencilIcon aria-hidden="true" />
                                    {t('screens.rename')}
                                </DropdownMenuItem>
                                <DropdownMenuItem variant="destructive" onClick={() => setDialog('delete')}>
                                    <Trash2Icon aria-hidden="true" />
                                    {t('actions.delete')}
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </>
                    )}
                </DropdownMenuContent>
            </DropdownMenu>
            {saved && screensUrl && dialog === 'rename' && (
                <RenameDialog title={saved.title} url={saved.url} onClose={() => setDialog(null)} />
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

function RenameDialog({ title: current, url, onClose }: { title: string; url: string; onClose: () => void }) {
    const t = useTranslator();
    const id = useId();
    const [open, setOpen] = useState(true);
    const [title, setTitle] = useState(current);
    const [processing, setProcessing] = useState(false);

    const submit = (event: FormEvent) => {
        event.preventDefault();
        if (isBlankText(title) || processing) return;
        router.patch(
            url,
            { title },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => setProcessing(true),
                onSuccess: () => setOpen(false),
                onError: toastErrors,
                onFinish: () => setProcessing(false),
            },
        );
    };

    return (
        <ResponsiveDialog
            open={open}
            onOpenChange={(next) => !processing && setOpen(next)}
            onOpenChangeComplete={(next) => !next && onClose()}
        >
            <ResponsiveDialogContent className="sm:max-w-md!">
                <form onSubmit={submit} className="contents">
                    <DialogHeader>
                        <DialogTitle>{t('screens.rename')}</DialogTitle>
                    </DialogHeader>
                    <Field>
                        <FieldLabel htmlFor={`${id}-title`}>{t('screens.title_label')}</FieldLabel>
                        <Input
                            id={`${id}-title`}
                            value={title}
                            onValueChange={setTitle}
                            maxLength={TITLE_LIMIT}
                            required
                            autoComplete="off"
                        />
                    </Field>
                    <DialogFooter>
                        <Button type="button" variant="outline" disabled={processing} onClick={() => setOpen(false)}>
                            {t('actions.cancel')}
                        </Button>
                        <SubmitButton pending={processing} disabled={isBlankText(title)}>
                            {t('screens.rename')}
                        </SubmitButton>
                    </DialogFooter>
                </form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
