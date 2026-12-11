import type { SavedView, SavedViews, TableLayout } from '@halogenhq/core';
import { activeView, savedViewsUrl, viewGroups, viewQuery, viewUrl, type SavedViewBody } from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/react';
import { BookmarkIcon, LoaderCircleIcon } from 'lucide-react';
import { useEffect, useId, useState, type FormEvent } from 'react';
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
import { useTranslator } from '@/lib/i18n';
import { useIsRequesting } from '@/lib/writes';

/** The longest name that a view takes, as the server validates it. */
const MAX_NAME_LENGTH = 255;

type Props = {
    views: SavedViews;
    /** The list's address, without its query. */
    base: string;
    /** The viewer's layout of the table, which a view that the user saves keeps. */
    layout: TableLayout;
    /** Shows the list at `url`, its address with a view's query string. */
    onApply: (url: string) => void;
    /** Lays the table out as a view does. */
    onLayout: (layout: TableLayout) => void;
};

/** What the name dialog does: saves the list as a view, saves a copy of a view, or renames one. */
type Naming = { kind: 'save' } | { kind: 'copy'; view: SavedView } | { kind: 'rename'; view: SavedView };

/**
 * Lays the table out as the user's own default view does when a visit without a query opens the list with it, before
 * the menu ever opens. It draws nothing.
 */
export function SavedViewLayout({ views, onLayout }: Pick<Props, 'views' | 'onLayout'>) {
    const { url } = usePage();
    useEffect(() => {
        const active = activeView(views.views, url);
        if (active?.isDefault && active.isOwn && active.state.layout) onLayout(active.state.layout);
    }, []);
    return null;
}

/**
 * The list's Views menu: the user's own views and those that the team shares with them, each of which shows the list
 * with its query and lays its columns out as it does. The user saves the list as a view, and saves it into one of
 * theirs, renames it, opens the list with it, shares it when the resource's policy allows, or deletes it; a view that
 * someone else shares they apply or copy. Each change waits until no request is in flight, as the session that it
 * writes would race another for its toast (see `isRequesting`).
 */
export function SavedViewsMenu({ views, base, layout, onApply, onLayout }: Props) {
    const t = useTranslator();
    const { url } = usePage();
    const requesting = useIsRequesting();
    const [chosen, setChosen] = useState<string>();
    const [naming, setNaming] = useState<Naming>();
    const [deleting, setDeleting] = useState<SavedView>();
    const active = activeView(views.views, url);
    // The view that the list shows, or the one that the user last applied and has changed the list from since.
    const selected = active ?? views.views.find((view) => view.id === chosen);
    const { mine, shared } = viewGroups(views.views);

    const apply = (id: string) => {
        const view = views.views.find((candidate) => candidate.id === id);
        if (!view) return;
        setChosen(view.id);
        onApply(viewUrl(base, view.state.query));
        if (view.state.layout) onLayout(view.state.layout);
    };

    const change = (view: SavedView, body: SavedViewBody) => write('patch', savedViewsUrl(base, view.id), body);

    const groups = [
        { name: 'mine', label: t('table.views.mine'), views: mine },
        { name: 'shared', label: t('table.views.shared'), views: shared },
    ].filter((group) => group.views.length > 0);

    return (
        <>
            <DropdownMenu>
                <DropdownMenuTrigger render={<Button variant="outline" />}>
                    <BookmarkIcon />
                    <span className="max-w-40 truncate">
                        {active ? t('table.views.trigger', { name: active.name }) : t('table.views.label')}
                    </span>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="w-72">
                    {groups.length === 0 && (
                        <p className="px-2 py-1.5 text-sm text-muted-foreground">{t('table.views.empty')}</p>
                    )}
                    {groups.map((group) => (
                        <DropdownMenuGroup key={group.name}>
                            <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
                            <DropdownMenuRadioGroup name={group.name} value={active?.id ?? ''} onValueChange={apply}>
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
                    <DropdownMenuItem disabled={requesting} onSelect={() => setNaming({ kind: 'save' })}>
                        {t('table.views.save')}
                    </DropdownMenuItem>
                    {selected?.isOwn && (
                        <>
                            <DropdownMenuItem
                                disabled={requesting}
                                onSelect={() => change(selected, { query: viewQuery(url), layout })}
                            >
                                <span className="truncate">{t('table.views.update', { name: selected.name })}</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem
                                disabled={requesting}
                                onSelect={() => setNaming({ kind: 'rename', view: selected })}
                            >
                                {t('table.views.rename')}
                            </DropdownMenuItem>
                            <DropdownMenuItem
                                disabled={requesting}
                                onSelect={() => change(selected, { isDefault: !selected.isDefault })}
                            >
                                {selected.isDefault ? t('table.views.remove_default') : t('table.views.make_default')}
                            </DropdownMenuItem>
                            {(views.canShare || selected.shared) && (
                                <DropdownMenuItem
                                    disabled={requesting}
                                    onSelect={() => change(selected, { shared: !selected.shared })}
                                >
                                    {selected.shared ? t('table.views.unshare') : t('table.views.share')}
                                </DropdownMenuItem>
                            )}
                            <DropdownMenuItem
                                variant="destructive"
                                disabled={requesting}
                                onSelect={() => setDeleting(selected)}
                            >
                                {t('table.views.delete')}
                            </DropdownMenuItem>
                        </>
                    )}
                    {selected && !selected.isOwn && (
                        <DropdownMenuItem
                            disabled={requesting}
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
                <AlertDialogContent data-halogen-modal="">
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {t('table.views.delete_dialog.heading', { name: deleting?.name ?? '' })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>{t('table.views.delete_dialog.description')}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            disabled={requesting}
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
    onSubmit: (body: SavedViewBody) => Promise<Record<string, string> | undefined>;
};

/** The dialog that names a view that the user saves or copies, with whether it opens the list and is shared, or renames one. */
function NameDialog({ naming, canShare, onClose, onSubmit }: NameDialogProps) {
    const t = useTranslator();
    const id = useId();
    const requesting = useIsRequesting();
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
        if (!name.trim() || requesting || processing) return;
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
                        <Button type="button" variant="outline" disabled={processing} onClick={() => setOpen(false)}>
                            {t('actions.cancel')}
                        </Button>
                        <Button
                            type="submit"
                            disabled={!name.trim() || requesting || processing}
                            aria-busy={processing || undefined}
                        >
                            {processing && <LoaderCircleIcon className="animate-spin" />}
                            {t('table.views.dialog.submit')}
                        </Button>
                    </DialogFooter>
                </form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

/**
 * Sends a change of the user's views, which reloads the list's `savedViews` alone, and resolves once it lands: with
 * the errors of its input, if any. A partial reload also keeps the server from opening the list with the user's
 * default view, as a visit to the list without a query does.
 */
function write(method: 'post' | 'patch' | 'delete', url: string, data: SavedViewBody) {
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
