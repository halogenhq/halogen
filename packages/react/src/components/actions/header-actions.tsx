import {
    builtinName,
    listOf,
    listUrl,
    recordUrl,
    type Action,
    type ActionGroup,
    type ActionItem,
    type BuiltinActionName,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { actionsOf, linkedAction } from '@halogenhq/core/action-run';
import type { ActionLink } from '@halogenhq/core/action-link';
import { usePage } from '@inertiajs/react';
import { Fragment, useRef, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { chunks } from '@/components/actions/action-chunks';
import { ActionGroupMenu, MenuItems } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { recordActionRun } from '@/components/actions/record-actions';
import { useFoldsActions, useIsPageHeader, usePageDock } from '@/components/patterns/page-header';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { useActionLink } from '@/hooks/use-action-link';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';

const ImportDialog = lazyExport(chunks.import, 'ImportDialog');
const ExportDialog = lazyExport(chunks.export, 'ExportDialog');

// Which action is filled: none, as on a form's page, whose Save is; the built-in action of that name when the page
// shows it and the schema fills no action with a colour; or with `auto`, the first that the schema fills.
export type PrimaryChoice = 'none' | 'auto' | BuiltinActionName;

export type HeaderSlots = { primary?: Action; rest: ActionItem[]; folded: ActionGroup[]; destructive: Action[] };

function groupKey(group: ActionGroup) {
    return `group:${actionsOf(group.group)
        .map((action) => action.name)
        .join(' ')}`;
}

export function isDestructive(action: Action): boolean {
    const builtin = builtinName(action);
    return action.color === 'danger' || builtin === 'delete' || builtin === 'force-delete';
}

// A group that sets nothing of its trigger would draw a second ellipsis beside the header's "More", so its actions join
// that menu as a section instead.
function isFolded(item: ActionItem): item is ActionGroup {
    if (!('group' in item)) return false;
    const { label, icon, view, tooltip, badge, color, buttonGroup } = item;
    return !label && !icon && !view && !tooltip && !badge && !color && !buttonGroup;
}

// The destructive actions go apart, at the end of the "More" menu, rather than beside the page's other actions (U8).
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
            : (candidates.find((action) => !!action.color && !action.outlined) ??
              candidates.find((action) => builtinName(action) === choice));
    const folded = shown.filter(isFolded);
    const rest = shown.filter(
        (item) => item !== primary && !destructive.includes(item as Action) && !folded.includes(item as ActionGroup),
    );
    return { primary, rest, folded, destructive };
}

type States = Record<string, RecordActionState>;

// A page's header keeps only the danger that an action declares, or that its record gives it: any other colour there
// would read as a state.
function dangerOnly(item: ActionItem, states: States): ActionItem {
    const declared = 'group' in item ? item.color : (states[item.name]?.color ?? item.color);
    const color = declared === 'danger' ? declared : undefined;
    return 'group' in item
        ? { ...item, color, group: item.group.map((member) => dangerOnly(member, states)) }
        : { ...item, color };
}

type BarProps = {
    items: ActionItem[];
    // The bar doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    running?: string;
    // A modal that the action opens returns the focus to `trigger`.
    run: (action: Action, trigger: HTMLElement | null) => void;
    choice: PrimaryChoice;
    // The page's own primary control, such as a list's New button, in place of an action's.
    primary?: ReactNode;
    // The page's own controls, such as its Discussion button, which sit before the primary one and never leave the row.
    controls?: ReactNode;
    // A bar that isn't the page's, as a relation manager's, names itself apart from the page header's.
    label?: string;
    className?: string;
};

export function HeaderActionBar({
    items: given,
    states: givenStates,
    running,
    run,
    choice,
    primary,
    controls,
    label,
    className,
}: BarProps) {
    const t = useTranslator();
    const isFolded = useFoldsActions();
    const isPage = useIsPageHeader();
    const size = isPage ? 'lg' : 'md';
    const more = useRef<HTMLButtonElement>(null);
    // A page's header has one filled action, in the panel's primary, and a colour there would read as a state. The
    // declared colours pick the main action before the header leaves them out.
    const slots = headerSlots(given, (action) => !!givenStates[action.name], choice);
    const drawn = <T extends ActionItem>(item: T) => (isPage ? (dangerOnly(item, givenStates) as T) : item);
    const states = isPage
        ? Object.fromEntries(Object.entries(givenStates).map(([name, state]) => [name, { ...state, color: undefined }]))
        : givenStates;
    const primaryAction = slots.primary && drawn(slots.primary);
    const folded = slots.folded.map(drawn);
    const destructive = slots.destructive.map(drawn);
    const trigger = (action: Action, style: Partial<Action>) => (
        <ActionTrigger
            action={{ ...action, size: action.size ?? size, ...style }}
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
    const toolbar: ToolbarItem[] = slots.rest.map(drawn).map((item) =>
        'group' in item
            ? {
                  key: groupKey(item),
                  control: (
                      <ActionGroupMenu
                          group={{ ...item, size: item.size ?? size }}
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
            : {
                  key: item.name,
                  control: trigger(item, { outlined: !(isPage && item.color === 'danger') || item.outlined }),
                  menuItem: menuItem(item),
              },
    );
    const filled =
        primaryAction && trigger(primaryAction, { color: primaryAction.color ?? 'primary', outlined: false });
    const end = primary ?? filled;
    if (toolbar.length === 0 && !end && !controls && folded.length === 0 && destructive.length === 0) return null;
    const menuEnd = (folded.length > 0 || destructive.length > 0) && (
        <>
            {folded.map((group, index) => (
                <Fragment key={groupKey(group)}>
                    {index > 0 && <DropdownMenuSeparator />}
                    <DropdownMenuGroup>
                        <MenuItems
                            items={group.group}
                            states={states}
                            running={running}
                            onRun={(action) => run(action, more.current)}
                        />
                    </DropdownMenuGroup>
                </Fragment>
            ))}
            {folded.length > 0 && destructive.length > 0 && <DropdownMenuSeparator />}
            {destructive.map(menuItem)}
        </>
    );
    return (
        <Toolbar
            items={toolbar}
            primary={
                controls ? (
                    // The toolbar's own gap, so that the page's controls sit as its actions do.
                    <div className="flex items-center gap-2">
                        {controls}
                        {end}
                    </div>
                ) : (
                    end
                )
            }
            menuEnd={menuEnd || undefined}
            label={label ?? t('layout.page_actions')}
            moreRef={more}
            size={isPage ? 'lg' : 'default'}
            isFolded={isFolded}
            className={className}
        />
    );
}

type Props = {
    resource: Resource;
    record: ResourceRecord;
    // Such as the edit page's Delete.
    actions: ActionItem[];
    // By the action's name.
    states: Record<string, RecordActionState>;
    choice: PrimaryChoice;
    controls?: ReactNode;
};

// The page's address may name an action's modal as a deep link. A phone leaves the page's own controls beside the title,
// and docks the actions at the bottom of the window: the main one at its width with the others in its menu, or all of
// them in the menu of the form's bar, whose Save is the main one.
export function HeaderActions({ resource, record, actions, states: given, choice, controls }: Props) {
    const panel = usePanel();
    const list = listOf(usePage().url);
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner({
        slug: resource.slug,
        resourceUrl: base,
        deepLinks: actions,
        uploads: { resource: resource.slug },
    });
    const { states, run, running } = recordActionRun(
        {
            items: actions,
            states: given,
            resource,
            record,
            recordUrl: recordUrl(base, resource, record),
            list,
            resourceUrl: base,
            runner,
        },
        t,
    );
    useActionKeyBindings(actionsOf(actions), { states, run, running });
    const { primary } = headerSlots(actions, (action) => !!states[action.name], choice);
    const dock = usePageDock(!!primary);
    const bar = { items: actions, states, running, run, choice };
    return (
        <>
            {dock ? (
                <>
                    {dock(<HeaderActionBar {...bar} />)}
                    {controls}
                </>
            ) : (
                <HeaderActionBar {...bar} controls={controls} />
            )}
            {runner.modal}
        </>
    );
}

type ResourceHeaderProps = {
    resource: Resource;
    // They run on no record.
    actions: ActionItem[];
    // The page doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    // Such as the list's New button.
    primary?: ReactNode;
    // Without `primary`.
    choice?: PrimaryChoice;
    // Whether the page's address may name one of the actions.
    deepLinks?: boolean;
    className?: string;
};

// The one of `actions`, of those that run on no record, that `link` names and the user may run.
export function linkedOnNone(link: ActionLink, actions: Action[], states: Record<string, RecordActionState>) {
    if (link.record !== null || link.records.length > 0) return undefined;
    const action = actions.find((action) => action.name === link.action);
    const state = action && states[action.name];
    return state && !state.disabled && state.url === undefined ? linkedAction(action) : undefined;
}

// An action that the policy denies with `authorizationNotification` shows the denial as a toast, and doesn't run.
export function ResourceHeaderActions({
    resource,
    actions,
    states,
    primary,
    choice = 'auto',
    deepLinks,
    className,
}: ResourceHeaderProps) {
    const panel = usePanel();
    const runner = useActionRunner({
        slug: resource.slug,
        resourceUrl: `${panel.path}/${resource.slug}`,
        uploads: { resource: resource.slug },
    });
    const resourceActions = useResourceActions(resource, runner);
    const flat = actionsOf(actions);
    const running = flat.find(resourceActions.isRunning)?.name;
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        resourceActions.run(action, trigger);
    };
    useActionKeyBindings(flat, { states, run, running });
    useActionLink((link) => {
        const action = deepLinks && linkedOnNone(link, flat, states);
        if (action) run(action, null);
        return Boolean(action);
    });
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

// Every matching record without `keys`.
type ExportSelection = { action: Action; keys?: string[]; except?: string[]; count?: number };

export type ResourceActionRunner = {
    run: (action: Action, trigger: HTMLElement | null) => void;
    isRunning: (action: Action) => boolean;
    exportSelection: (selection: ExportSelection) => void;
    // The page renders the import's and the export's dialogs once.
    dialog: ReactNode;
};

// The export is a write, so that no cross-site page can start one: the server sends the browser to a one-time link that
// downloads the file and leaves the page as it is, or back with a toast when the export is queued or refused. It holds
// what the list shows, so it starts at the list's own address. A relation manager's export and import run under its own
// `url`.
export function useResourceActions(resource: Resource, runner: ActionRunner, url?: string): ResourceActionRunner {
    const panel = usePanel();
    const base = url ?? `${panel.path}/${resource.slug}`;
    // The import's action and whether its dialog is open, or `undefined` until it first opens.
    const [importing, setImporting] = useState<{ action: Action; open: boolean }>();
    // The records of the export's open dialog, `null` once it closes, or `undefined` until it first opens.
    const [exporting, setExporting] = useState<ExportSelection | null>();
    const actionUrl = (action: Action) => `${base}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        switch (builtinName(action)) {
            case 'export':
                setExporting({ action });
                return;
            case 'import':
                setImporting({ action, open: true });
                return;
            default:
                runner.run(action, actionUrl(action), trigger);
        }
    };
    const isRunning = (action: Action) => runner.running === actionUrl(action);
    const { importer, exporter } = resource.table;
    const dialog = (
        <>
            {importer && importing && (
                <Suspense>
                    <ImportDialog
                        importer={importer}
                        url={`${base}/imports`}
                        resourceUrl={base}
                        slug={resource.slug}
                        label={resource.pluralModelLabel}
                        action={importing.action}
                        open={importing.open}
                        onOpenChange={(open) => setImporting({ ...importing, open })}
                    />
                </Suspense>
            )}
            {exporter && exporting && (
                <Suspense>
                    <ExportDialog
                        exporter={exporter}
                        url={`${url ?? listUrl(panel.path, resource)}/exports`}
                        resourceUrl={base}
                        label={resource.pluralModelLabel}
                        action={exporting.action}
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
