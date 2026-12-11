import type { ActionItem, RecordActionState, RenderHookProps, Resource } from '@halogenhq/core';
import { InboxIcon, PlusIcon, SearchXIcon } from 'lucide-react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { CreateLink } from '@/components/create-link';
import { HostComponent } from '@/components/host-component';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

type Props = {
    resource: Resource;
    /**
     * Whether a search or a filter narrows the list, so that its records may exist but not match: it then says so
     * and offers to reset them, rather than the table's empty state.
     */
    narrowed: boolean;
    /** The create page's URL, when the user may create a record. */
    createUrl: string | null;
    /** The list page's header actions, of which the empty state offers those that the table names. */
    headerActions: ActionItem[];
    /** What each of the toolbar's actions that run on no record is for the user, by name. */
    states: Record<string, RecordActionState>;
    onReset: () => void;
};

/**
 * What a list without rows shows: the table's empty state, with its heading, description and icon, the create action
 * and the actions that the table names, or the host's component in their place, then the `tableEmptyStateEnd` render
 * hook; or, when a search or filter narrows the list, that nothing matches, with a Reset.
 */
export function DataTableEmpty({ resource, narrowed, createUrl, headerActions, states, onReset }: Props) {
    const t = useTranslator();
    const table = resource.table;
    const actions = actionsOf(headerActions)
        .filter((action) => table.emptyStateActions?.includes(action.name))
        // The page's header holds the actions' shortcuts.
        .map((action) => ({ ...action, keyBindings: undefined }));
    const label = resource.pluralModelLabel;
    const component = table.emptyStateComponent;

    if (!narrowed && component) {
        return (
            <>
                <HostComponent<RenderHookProps> name={component.component} props={{ props: component.props }} />
                <RenderHook hook="tableEmptyStateEnd" />
            </>
        );
    }

    return (
        <div data-halogen-empty-state="" className="flex flex-col items-center gap-2 px-4 py-10 text-center">
            <div className="mb-2 flex size-12 items-center justify-center rounded-full bg-muted text-muted-foreground">
                {narrowed ? (
                    <SearchXIcon aria-hidden="true" className="size-6" />
                ) : table.emptyStateIcon ? (
                    <Icon name={table.emptyStateIcon} aria-hidden="true" className="size-6" />
                ) : (
                    <InboxIcon aria-hidden="true" className="size-6" />
                )}
            </div>
            <p className="font-medium">
                {narrowed
                    ? t('table.no_results.heading', { label })
                    : (table.emptyStateHeading ?? t('table.empty_state.heading', { label }))}
            </p>
            {(narrowed || table.emptyStateDescription) && (
                <p className="max-w-sm text-sm text-muted-foreground">
                    {narrowed ? t('table.no_results.description') : table.emptyStateDescription}
                </p>
            )}
            {narrowed ? (
                <Button variant="outline" className="mt-2" onClick={onReset}>
                    {t('table.filters.reset')}
                </Button>
            ) : (
                (createUrl || actions.length > 0) && (
                    <div className="mt-2 flex flex-wrap items-center justify-center gap-3">
                        {actions.length > 0 && (
                            <ResourceHeaderActions resource={resource} actions={actions} states={states} />
                        )}
                        {createUrl && (
                            <Button render={<CreateLink href={createUrl} />}>
                                <PlusIcon />
                                {t('resources.actions.new', { label: resource.modelLabel })}
                            </Button>
                        )}
                    </div>
                )
            )}
            {!narrowed && <RenderHook hook="tableEmptyStateEnd" />}
        </div>
    );
}
