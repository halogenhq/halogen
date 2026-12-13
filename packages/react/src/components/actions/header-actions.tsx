import {
    recordUrl,
    type Action,
    type ActionItem,
    type BuiltinActionName,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { lazy, useRef, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { ActionGroupMenu, actionsOf, MenuItems } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { recordActionRun } from '@/components/actions/record-actions';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { DropdownMenuGroup, DropdownMenuLabel } from '@/components/ui/dropdown-menu';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// Loaded when the import first opens, since it brings the CSV reader and the mapping form.
const ImportDialog = lazy(() =>
    import('@/components/import-dialog').then((module) => ({ default: module.ImportDialog })),
);

// Loaded when the export first opens, with its choice of columns and formats.
const ExportDialog = lazy(() =>
    import('@/components/export-dialog').then((module) => ({ default: module.ExportDialog })),
);

/**
 * Which of a page's actions is its primary one, filled: none, as on a form's page, whose Save is; the built-in action
 * of that name when the page shows it, as Edit on a View page; or else, as with `auto`, the first action that the
 * schema fills with a colour.
 */
export type PrimaryChoice = 'none' | 'auto' | BuiltinActionName;

/** A page header's actions by their place: the primary one, the others in order, and the destructive ones. */
export type HeaderSlots = { primary?: Action; rest: ActionItem[]; destructive: Action[] };

/** Whether `action` destroys what it runs on: a danger action, or the built-in Delete or Force delete. */
function isDestructive(action: Action): boolean {
    const builtin = builtinName(action);
    return action.color === 'danger' || builtin === 'delete' || builtin === 'force-delete';
}

/**
 * How a page's header lays its actions out (U8): at most one is primary and filled (see `PrimaryChoice`), the others
 * that `isShown` keeps are outlined in their order, and the destructive ones go apart, at the end of the "More" menu,
 * rather than beside the page's other actions. A group keeps its own menu.
 */
export function headerSlots(
    items: ActionItem[],
    isShown: (action: Action) => boolean,
    choice: PrimaryChoice,
): HeaderSlots {
    const shown = items.filter((item) => ('group' in item ? actionsOf(item.group).some(isShown) : isShown(item)));
    const destructive = shown.filter((item): item is Action => !('group' in item) && isDestructive(item));
    const candidates = shown.filter(
        (item): item is Action => !('group' in item) && !isDestructive(item) && (item.view ?? 'button') === 'button',
    );
    const primary =
        choice === 'none'
            ? undefined
            : (candidates.find((action) => builtinName(action) === choice) ??
              candidates.find((action) => !!action.color && !action.outlined));
    const rest = shown.filter((item) => item !== primary && !destructive.includes(item as Action));
    return { primary, rest, destructive };
}

type BarProps = {
    items: ActionItem[];
    /** What each action is, by name. The bar doesn't show an action without one. */
    states: Record<string, RecordActionState>;
    /** The name of the action that is running, if any. */
    running?: string;
    /** Runs an action, or opens its modal, which returns the focus to `trigger`. */
    run: (action: Action, trigger: HTMLElement | null) => void;
    choice: PrimaryChoice;
    /** The page's own primary control, such as a list's New button, in place of an action's. */
    primary?: ReactNode;
    className?: string;
};

/**
 * A page header's actions (U8) in one toolbar: the primary action filled at its end, the others outlined, in the
 * "More" menu once the header has no room for them (priority-plus), and the destructive ones apart at that menu's end.
 */
export function HeaderActionBar({ items, states, running, run, choice, primary, className }: BarProps) {
    const t = useTranslator();
    const more = useRef<HTMLButtonElement>(null);
    const slots = headerSlots(items, (action) => !!states[action.name], choice);
    const trigger = (action: Action, style: Partial<Action>) => (
        <ActionTrigger
            action={{ ...action, size: action.size ?? 'md', ...style }}
            state={states[action.name]}
            view="button"
            running={running === action.name}
            onRun={(element) => run(action, element)}
        />
    );
    const menuItem = (action: Action) => (
        <ActionMenuItem
            key={action.name}
            action={action}
            state={states[action.name]}
            running={running === action.name}
            onRun={() => run(action, more.current)}
        />
    );
    const toolbar: ToolbarItem[] = slots.rest.map((item, index) =>
        'group' in item
            ? {
                  key: `group:${index}`,
                  control: (
                      <ActionGroupMenu
                          group={{ ...item, size: item.size ?? 'md' }}
                          states={states}
                          running={running}
                          onRun={run}
                      />
                  ),
                  menuItem: (
                      <DropdownMenuGroup>
                          {item.label && <DropdownMenuLabel>{item.label}</DropdownMenuLabel>}
                          <MenuItems
                              items={item.group}
                              states={states}
                              running={running}
                              onRun={(action) => run(action, more.current)}
                          />
                      </DropdownMenuGroup>
                  ),
              }
            : { key: item.name, control: trigger(item, { outlined: true }), menuItem: menuItem(item) },
    );
    const filled =
        slots.primary && trigger(slots.primary, { color: slots.primary.color ?? 'primary', outlined: false });
    if (toolbar.length === 0 && !primary && !filled && slots.destructive.length === 0) return null;
    return (
        <Toolbar
            items={toolbar}
            primary={primary ?? filled}
            menuEnd={slots.destructive.length > 0 ? slots.destructive.map(menuItem) : undefined}
            label={t('layout.page_actions')}
            moreRef={more}
            className={className}
        />
    );
}

type Props = {
    resource: Resource;
    record: ResourceRecord;
    /** The page's header actions, such as the edit page's Delete. */
    actions: ActionItem[];
    /** What each is on the record, by name. */
    states: Record<string, RecordActionState>;
    /** Which action is the page's primary one: Edit on a View page, none on the edit page, whose Save is. */
    choice: PrimaryChoice;
};

/**
 * The actions in a record page's header (see `HeaderActionBar`), with the modal they open, which the page's address may
 * name as a deep link. An action without a modal runs at once, spinning its trigger; the built-in Edit and View are
 * links to the record's pages, and the built-in Delete asks to confirm the record's deletion.
 */
export function HeaderActions({ resource, record, actions, states: given, choice }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner(resource.slug, base, actions, 'resource');
    const { states, url, run } = recordActionRun(
        {
            items: actions,
            states: given,
            resource,
            record,
            recordUrl: recordUrl(base, resource, record),
            resourceUrl: base,
            runner,
        },
        t,
    );
    const flat = actionsOf(actions);
    const running = flat.find((action) => runner.running === url(action))?.name;
    useActionKeyBindings(flat, states, run, running);
    return (
        <>
            <HeaderActionBar items={actions} states={states} running={running} run={run} choice={choice} />
            {runner.modal}
        </>
    );
}

type ResourceHeaderProps = {
    resource: Resource;
    /** The header actions of the list or the create page, which run on no record. */
    actions: ActionItem[];
    /** What each is for the user, by name. The page doesn't show an action without one. */
    states: Record<string, RecordActionState>;
    /** The page's own primary control, such as the list's New button. */
    primary?: ReactNode;
    /** Which action is the page's primary one without `primary`: none on the create page, whose Save is. */
    choice?: PrimaryChoice;
    className?: string;
};

/**
 * The actions in the header of a resource's list or create page (see `HeaderActionBar`), which run on no record, with
 * what they open. An action that the policy denies with `authorizationNotification` shows the denial as a toast, and
 * doesn't run.
 */
export function ResourceHeaderActions({
    resource,
    actions,
    states,
    primary,
    choice = 'auto',
    className,
}: ResourceHeaderProps) {
    const { panel } = usePage().props;
    const runner = useActionRunner(resource.slug, `${panel.path}/${resource.slug}`, undefined, 'resource');
    const resourceActions = useResourceActions(resource, runner);
    const flat = actionsOf(actions);
    const running = flat.find(resourceActions.isRunning)?.name;
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        resourceActions.run(action, trigger);
    };
    useActionKeyBindings(flat, states, run, running);
    return (
        <>
            <HeaderActionBar
                items={actions}
                states={states}
                running={running}
                run={run}
                choice={primary ? 'none' : choice}
                primary={primary}
                className={className}
            />
            {runner.modal}
            {resourceActions.dialog}
        </>
    );
}

/** The records that the export's dialog exports: the selected ones, or every matching record without keys. */
type ExportSelection = { keys?: string[]; except?: string[]; count?: number };

/** Runs a resource's actions that run on no record, through a page's action runner. */
export type ResourceActionRunner = {
    run: (action: Action, trigger: HTMLElement | null) => void;
    isRunning: (action: Action) => boolean;
    /** Opens the export's dialog for the selected records, as the bulk export does. */
    exportSelection: (selection: ExportSelection) => void;
    /** The import's and the export's dialogs, which the page renders once. */
    dialog: ReactNode;
};

/**
 * The runner of a resource's actions that run on no record: its own run at `{resource}/actions/{name}` through
 * `runner`, and the export's and the import's dialogs. The export's dialog chooses the columns and the kind of file of
 * the records that the list's search, filters, tab and sort select, or of the selected ones. The export is a write, so
 * that no cross-site page can start one: the server sends the browser to a one-time link that downloads the file and
 * leaves the page as it is, or back with a toast when the export is queued or refused. A relation manager's export and
 * import run under its own URL, `url`.
 */
export function useResourceActions(resource: Resource, runner: ActionRunner, url?: string): ResourceActionRunner {
    const { panel } = usePage().props;
    const base = url ?? `${panel.path}/${resource.slug}`;
    // Whether the import's dialog is open, or `undefined` until it first opens.
    const [importing, setImporting] = useState<boolean>();
    // The records of the export's open dialog, `null` once it closes, or `undefined` until it first opens.
    const [exporting, setExporting] = useState<ExportSelection | null>();
    const actionUrl = (action: Action) => `${base}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        switch (builtinName(action)) {
            case 'export':
                setExporting({});
                return;
            case 'import':
                setImporting(true);
                return;
            default:
                runner.run(action, actionUrl(action), trigger);
        }
    };
    const isRunning = (action: Action) => runner.running === actionUrl(action);
    const { importer, exporter } = resource.table;
    const dialog = (
        <>
            {importer && importing !== undefined && (
                <Suspense>
                    <ImportDialog
                        importer={importer}
                        url={`${base}/imports`}
                        slug={resource.slug}
                        label={resource.pluralModelLabel}
                        open={importing}
                        onOpenChange={setImporting}
                    />
                </Suspense>
            )}
            {exporter && exporting && (
                <Suspense>
                    <ExportDialog
                        exporter={exporter}
                        url={`${base}/exports`}
                        label={resource.pluralModelLabel}
                        keys={exporting.keys}
                        except={exporting.except}
                        count={exporting.count}
                        open
                        onOpenChange={(open) => !open && setExporting(null)}
                    />
                </Suspense>
            )}
        </>
    );
    return { run, isRunning, exportSelection: setExporting, dialog };
}
