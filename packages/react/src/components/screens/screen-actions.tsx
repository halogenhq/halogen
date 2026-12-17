import { colorClass, isBlankText, type SavedScreen, type SavedScreenWrite, type ScreenSource } from '@halogenhq/core';
import { changeScreen, deleteScreen, saveScreen } from '@halogenhq/core/screens';
import { router } from '@inertiajs/react';
import { EllipsisIcon, LoaderCircleIcon, RefreshCwIcon } from 'lucide-react';
import { useId, useState, type FormEvent } from 'react';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import { toastErrors } from '@/lib/writes';

const TITLE_LIMIT = 120;

// A screen's page reads it anew with **Refresh**. A screen of a conversation is saved, and another user's is copied.
// The owner of a saved one shares, pins, renames and deletes it. Each change reloads the page, whose sidebar lists the
// pinned screens.
export function ScreenActions({ saved, source }: { saved?: SavedScreen; source?: ScreenSource }) {
    const t = useTranslator();
    const { assistant } = usePanel();
    const screensUrl = assistant?.screensUrl;
    const [busy, setBusy] = useState(false);
    const [dialog, setDialog] = useState<'rename' | 'delete' | null>(null);

    const write = async <T,>(request: () => Promise<T>, then: (result: T) => void) => {
        setBusy(true);
        try {
            then(await request());
        } catch {
            void toast({ status: 'danger', title: t('screens.failed') });
        } finally {
            setBusy(false);
        }
    };
    const change = (changes: SavedScreenWrite) =>
        saved &&
        screensUrl &&
        write(
            () => changeScreen(screensUrl, saved.id, changes),
            () => router.reload(),
        );

    return (
        <div className="flex items-center gap-2">
            <Button
                variant="outline"
                className={cn('h-control', controlSurface)}
                onClick={() => router.reload({ only: ['view'] })}
            >
                <RefreshCwIcon aria-hidden="true" />
                {t('screens.refresh')}
            </Button>
            {source && screensUrl && (
                <Button
                    className={cn('h-control', colorClass('primary', 'solid'))}
                    disabled={busy}
                    aria-busy={busy || undefined}
                    onClick={() =>
                        void write(
                            () => saveScreen(screensUrl, { source }),
                            (screen) => router.visit(screen.url),
                        )
                    }
                >
                    {t('screens.save')}
                </Button>
            )}
            {saved && !saved.isOwn && screensUrl && (
                // The copy is the viewer's own and private, and the server redirects to its page.
                <Button
                    className={cn('h-control', colorClass('primary', 'solid'))}
                    disabled={busy}
                    aria-busy={busy || undefined}
                    onClick={() =>
                        router.post(
                            screensUrl,
                            { copy: saved.id },
                            {
                                onStart: () => setBusy(true),
                                onFinish: () => setBusy(false),
                                onError: toastErrors,
                            },
                        )
                    }
                >
                    {t('screens.copy')}
                </Button>
            )}
            {saved?.isOwn && screensUrl && (
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={
                            <Button
                                variant="outline"
                                size="icon"
                                className={cn('size-control', controlSurface)}
                                aria-label={t('actions.more')}
                                disabled={busy}
                            />
                        }
                    >
                        <EllipsisIcon aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                        {assistant?.canShareScreens && (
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
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onClick={() => setDialog('rename')}>{t('screens.rename')}</DropdownMenuItem>
                        <DropdownMenuItem variant="destructive" onClick={() => setDialog('delete')}>
                            {t('actions.delete')}
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            )}
            {saved && screensUrl && dialog === 'rename' && (
                <RenameDialog
                    title={saved.title}
                    onClose={() => setDialog(null)}
                    onSubmit={(title) => changeScreen(screensUrl, saved.id, { title }).then(() => router.reload())}
                />
            )}
            {saved && screensUrl && (
                <AlertDialog open={dialog === 'delete'} onOpenChange={(open) => !open && setDialog(null)}>
                    <AlertDialogContent data-halogen-modal="" className="modal">
                        <AlertDialogHeader>
                            <AlertDialogTitle>{t('screens.delete.heading', { title: saved.title })}</AlertDialogTitle>
                            <AlertDialogDescription>
                                {t(saved.shared ? 'screens.delete.shared' : 'screens.delete.description')}
                            </AlertDialogDescription>
                        </AlertDialogHeader>
                        <AlertDialogFooter>
                            <AlertDialogCancel className={cn('h-control', controlSurface)}>
                                {t('actions.cancel')}
                            </AlertDialogCancel>
                            <AlertDialogAction
                                variant="destructive"
                                className="h-control"
                                disabled={busy}
                                onClick={() =>
                                    void write(
                                        () => deleteScreen(screensUrl, saved.id),
                                        () => router.visit(screensUrl),
                                    )
                                }
                            >
                                {t('actions.delete')}
                            </AlertDialogAction>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                </AlertDialog>
            )}
        </div>
    );
}

function RenameDialog({
    title: current,
    onClose,
    onSubmit,
}: {
    title: string;
    onClose: () => void;
    onSubmit: (title: string) => Promise<unknown>;
}) {
    const t = useTranslator();
    const id = useId();
    const [open, setOpen] = useState(true);
    const [title, setTitle] = useState(current);
    const [processing, setProcessing] = useState(false);

    const submit = async (event: FormEvent) => {
        event.preventDefault();
        if (isBlankText(title) || processing) return;
        setProcessing(true);
        try {
            await onSubmit(title);
            setOpen(false);
        } catch {
            void toast({ status: 'danger', title: t('screens.failed') });
        } finally {
            setProcessing(false);
        }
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
                            className={fieldSurface}
                        />
                    </Field>
                    <DialogFooter>
                        <Button
                            type="button"
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            disabled={processing}
                            onClick={() => setOpen(false)}
                        >
                            {t('actions.cancel')}
                        </Button>
                        <Button
                            type="submit"
                            className={cn('h-control', colorClass('primary', 'solid'))}
                            disabled={isBlankText(title) || processing}
                            aria-busy={processing || undefined}
                        >
                            {processing && <LoaderCircleIcon className="animate-spin" />}
                            {t('screens.rename')}
                        </Button>
                    </DialogFooter>
                </form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
