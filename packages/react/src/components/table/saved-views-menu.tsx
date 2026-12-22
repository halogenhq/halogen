import { isBlankText, type SavedView, type SavedViewWrite, type SavedViews, type TableLayout } from '@halogenhq/core';
import { activeView, savedViewsUrl, viewGroups, viewQuery, viewUrl, type shownView } from '@halogenhq/core/table';
import { router } from '@inertiajs/react';
import { BookmarkIcon, ChevronDownIcon } from 'lucide-react';
import { useEffect, useEffectEvent, useId, useState, type FormEvent } from 'react';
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
import { Checkbox } from '@/components/ui/checkbox';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field, FieldContent, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsVisiting } from '@/lib/writes';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { SubmitButton } from '@/components/submit-button';

// As the server validates it.
const MAX_NAME_LENGTH = 255;

type Props = {
    views: SavedViews;
    // The view that the list is in.
    shown: ReturnType<typeof shownView>;
    // The page's URL, whose query a view keeps.
    url: string;
    // The list's address, without its query.
    base: string;
    layout: TableLayout;
    onApply: (url: string) => void;
    onLayout: (layout: TableLayout) => void;
    className?: string;
};

type Naming = { kind: 'save' } | { kind: 'copy'; view: SavedView } | { kind: 'rename'; view: SavedView };

// Lays the table out as the user's default view does when a visit without a query opens the list with it.
export function SavedViewLayout({ views, url, onLayout }: Pick<Props, 'views' | 'url' | 'onLayout'>) {
    const layOut = useEffectEvent(() => {
        const active = activeView(views.views, url);
        if (active?.isDefault && active.isOwn && active.state.layout) onLayout(active.state.layout);
    });
    useEffect(() => layOut(), []);
    return null;
}

// A change waits for a write or a visit in flight, which it would interrupt.
export function SavedViewsMenu({ views, shown, url, base, layout, onApply, onLayout, className }: Props) {
    const t = useTranslator();
    const visiting = useIsVisiting();
    const [naming, setNaming] = useState<Naming>();
    const [deleting, setDeleting] = useState<SavedView>();
    const selected = shown?.view;
    // The layout of a view that opens comes before its records.
    const isEdited = shown?.isEdited === true && !visiting;
    const { mine, shared } = viewGroups(views.views);

    const apply = (id: string) => {
        const view = views.views.find((candidate) => candidate.id === id);
        if (!view) return;
        onApply(viewUrl(base, view.state.query));
        if (view.state.layout) onLayout(view.state.layout);
    };

    const change = (view: SavedView, body: SavedViewWrite) => write('patch', savedViewsUrl(base, view.id), body);

    const groups = [
        { name: 'mine', label: t('table.views.mine'), views: mine },
        { name: 'shared', label: t('table.views.shared'), views: shared },
    ].filter((group) => group.views.length > 0);

    return (
        <>
            <DropdownMenu>
                <DropdownMenuTrigger
                    render={<Button variant="outline" className={cn('h-control min-w-0', controlSurface, className)} />}
                    aria-label={
                        selected &&
                        [t('table.views.trigger', { name: selected.name }), isEdited && t('table.views.edited')]
                            .filter(Boolean)
                            .join(', ')
                    }
                >
                    <BookmarkIcon aria-hidden="true" className={cn(selected && 'fill-current')} />
                    <span className="max-w-40 truncate">{selected?.name ?? t('table.views.label')}</span>
                    {isEdited && (
                        <span className="text-xs font-normal text-muted-foreground">{t('table.views.edited')}</span>
                    )}
                    <ChevronDownIcon aria-hidden="true" className="ms-auto text-muted-foreground" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="start" className="w-72">
                    {groups.length === 0 && (
                        <p className="px-2 py-1.5 text-sm text-muted-foreground">{t('table.views.empty')}</p>
                    )}
                    {groups.map((group) => (
                        <DropdownMenuGroup key={group.name}>
                            <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
                            <DropdownMenuRadioGroup
                                name={group.name}
                                value={(!shown?.isEdited && selected?.id) || ''}
                                onValueChange={apply}
                            >
                                {group.views.map((view) => (
                                    <DropdownMenuRadioItem key={view.id} value={view.id} closeOnSelect>
                                        <span className="min-w-0 truncate text-start">{view.name}</span>
                                        {view.isOwn && (view.isDefault || view.shared) && (
                                            <span className="ms-auto shrink-0 text-xs text-muted-foreground">
                                                {view.isDefault
                                                    ? t('table.views.default')
                                                    : t('table.views.shared_badge')}
                                            </span>
                                        )}
                                    </DropdownMenuRadioItem>
                                ))}
                            </DropdownMenuRadioGroup>
                        </DropdownMenuGroup>
                    ))}
                    <DropdownMenuSeparator />
                    <DropdownMenuItem disabled={visiting} onSelect={() => setNaming({ kind: 'save' })}>
                        {t('table.views.save')}
                    </DropdownMenuItem>
                    {selected?.isOwn && (
                        <>
                            <DropdownMenuItem
                                disabled={visiting}
                                onSelect={() => change(selected, { query: viewQuery(url), layout })}
                            >
                                <span className="truncate">{t('table.views.update', { name: selected.name })}</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem
                                disabled={visiting}
                                onSelect={() => setNaming({ kind: 'rename', view: selected })}
                            >
                                {t('table.views.rename')}
                            </DropdownMenuItem>
                            <DropdownMenuItem
                                disabled={visiting}
                                onSelect={() => change(selected, { isDefault: !selected.isDefault })}
                            >
                                {selected.isDefault ? t('table.views.remove_default') : t('table.views.make_default')}
                            </DropdownMenuItem>
                            {(views.canShare || selected.shared) && (
                                <DropdownMenuItem
                                    disabled={visiting}
                                    onSelect={() => change(selected, { shared: !selected.shared })}
                                >
                                    {selected.shared ? t('table.views.unshare') : t('table.views.share')}
                                </DropdownMenuItem>
                            )}
                            <DropdownMenuItem
                                variant="destructive"
                                disabled={visiting}
                                onSelect={() => setDeleting(selected)}
                            >
                                {t('table.views.delete')}
                            </DropdownMenuItem>
                        </>
                    )}
                    {selected && !selected.isOwn && (
                        <DropdownMenuItem
                            disabled={visiting}
                            onSelect={() => setNaming({ kind: 'copy', view: selected })}
                        >
                            {t('table.views.copy')}
                        </DropdownMenuItem>
                    )}
                </DropdownMenuContent>
            </DropdownMenu>
            {naming && (
                <NameDialog
                    key={naming.kind === 'save' ? 'save' : `${naming.kind}-${naming.view.id}`}
                    naming={naming}
                    canShare={views.canShare}
                    onClose={() => setNaming(undefined)}
                    onSubmit={(body) =>
                        naming.kind === 'rename'
                            ? change(naming.view, { name: body.name })
                            : write('post', savedViewsUrl(base), {
                                  ...body,
                                  ...(naming.kind === 'copy'
                                      ? { query: naming.view.state.query, layout: naming.view.state.layout }
                                      : { query: viewQuery(url), layout }),
                              })
                    }
                />
            )}
            <AlertDialog open={!!deleting} onOpenChange={(open) => !open && setDeleting(undefined)}>
                <AlertDialogContent data-halogen-modal="" className="modal">
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {t('table.views.delete_dialog.heading', { name: deleting?.name ?? '' })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>{t('table.views.delete_dialog.description')}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel className={cn('h-control', controlSurface)}>
                            {t('actions.cancel')}
                        </AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            className="h-control"
                            disabled={visiting}
                            onClick={() => deleting && write('delete', savedViewsUrl(base, deleting.id), {})}
                        >
                            {t('table.views.delete_dialog.confirm')}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </>
    );
}

type NameDialogProps = {
    naming: Naming;
    canShare: boolean;
    onClose: () => void;
    onSubmit: (body: SavedViewWrite) => Promise<Record<string, string> | undefined>;
};

function NameDialog({ naming, canShare, onClose, onSubmit }: NameDialogProps) {
    const t = useTranslator();
    const id = useId();
    const visiting = useIsVisiting();
    const [open, setOpen] = useState(true);
    const [name, setName] = useState(naming.kind === 'save' ? '' : naming.view.name);
    const [isDefault, setIsDefault] = useState(false);
    const [shared, setShared] = useState(false);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const renaming = naming.kind === 'rename';
    const heading =
        naming.kind === 'save'
            ? t('table.views.dialog.save')
            : t(renaming ? 'table.views.dialog.rename' : 'table.views.dialog.copy', { name: naming.view.name });

    const submit = async (event: FormEvent) => {
        event.preventDefault();
        if (isBlankText(name) || visiting || processing) return;
        setProcessing(true);
        const failed = await onSubmit(renaming ? { name } : { name, isDefault, shared: canShare && shared });
        setProcessing(false);
        if (failed) setErrors(failed);
        else setOpen(false);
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
                        <DialogTitle>{heading}</DialogTitle>
                        {!renaming && <DialogDescription>{t('table.views.dialog.description')}</DialogDescription>}
                    </DialogHeader>
                    <FieldGroup>
                        <Field data-invalid={!!errors.name || undefined}>
                            <FieldLabel htmlFor={`${id}-name`}>{t('table.views.dialog.name')}</FieldLabel>
                            <Input
                                id={`${id}-name`}
                                value={name}
                                onValueChange={setName}
                                maxLength={MAX_NAME_LENGTH}
                                required
                                autoComplete="off"
                                aria-invalid={!!errors.name || undefined}
                                className={fieldSurface}
                            />
                            <FieldError>{errors.name}</FieldError>
                        </Field>
                        {!renaming && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id={`${id}-default`}
                                    checked={isDefault}
                                    onCheckedChange={(on) => setIsDefault(on === true)}
                                />
                                <FieldContent>
                                    <FieldLabel htmlFor={`${id}-default`} className="font-normal">
                                        {t('table.views.dialog.default')}
                                    </FieldLabel>
                                </FieldContent>
                            </Field>
                        )}
                        {!renaming && canShare && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id={`${id}-shared`}
                                    checked={shared}
                                    onCheckedChange={(on) => setShared(on === true)}
                                />
                                <FieldContent>
                                    <FieldLabel htmlFor={`${id}-shared`} className="font-normal">
                                        {t('table.views.dialog.share')}
                                    </FieldLabel>
                                </FieldContent>
                            </Field>
                        )}
                    </FieldGroup>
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
                        <SubmitButton pending={processing} disabled={isBlankText(name) || visiting}>
                            {t('table.views.dialog.submit')}
                        </SubmitButton>
                    </DialogFooter>
                </form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

// A partial reload also keeps the server from opening the list with the user's default view.
function write(method: 'post' | 'patch' | 'delete', url: string, data: SavedViewWrite) {
    return new Promise<Record<string, string> | undefined>((resolve) => {
        let failed: Record<string, string> | undefined;
        router.visit(url, {
            method,
            data: { ...data, layout: data.layout && { ...data.layout } },
            only: ['savedViews'],
            preserveState: true,
            preserveScroll: true,
            onError: (errors) => {
                failed = errors;
            },
            onFinish: () => resolve(failed),
        });
    });
}
