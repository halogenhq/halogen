import {
    colorClass,
    type ActionItem,
    type RecordActionState,
    type RenderHookProps,
    type Resource,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { InboxIcon, SearchXIcon } from 'lucide-react';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { CreateLink } from '@/components/create-link';
import { controlSurface } from '@/components/fields/control-state';
import { HostComponent } from '@/components/host-component';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    resource: Resource;
    // A search or a filter narrows the list, so records may exist but not match: it offers Reset instead.
    narrowed: boolean;
    // The label of the tab that holds none, unless it is the one that the list opens on.
    tab: string | undefined;
    createUrl: string | null;
    // The empty state offers those that the table names.
    headerActions: ActionItem[];
    states: Record<string, RecordActionState>;
    onReset: () => void;
};

export function DataTableEmpty({ resource, narrowed, tab, createUrl, headerActions, states, onReset }: Props) {
    const t = useTranslator();
    const table = resource.table;
    const actions = actionsOf(headerActions)
        .filter((action) => table.emptyStateActions?.includes(action.name))
        // The page's header holds the actions' shortcuts.
        .map((action) => ({ ...action, keyBindings: undefined }));
    const label = resource.pluralModelLabel;
    const component = table.emptyStateComponent;
    const create = createUrl && (
        <Button className={cn('h-control', colorClass('primary', 'solid'))} render={<CreateLink href={createUrl} />}>
            {t('resources.actions.new', { label: resource.modelLabel })}
        </Button>
    );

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
                    : (table.emptyStateHeading ??
                      (tab
                          ? t('table.empty_state.heading_in_tab', { label, tab })
                          : t('table.empty_state.heading', { label })))}
            </p>
            {(narrowed || table.emptyStateDescription) && (
                <p className="max-w-sm text-sm text-muted-foreground">
                    {narrowed ? t('table.no_results.description') : table.emptyStateDescription}
                </p>
            )}
            {narrowed ? (
                <Button variant="outline" className={cn('mt-2 h-control', controlSurface)} onClick={onReset}>
                    {t('table.no_results.clear')}
                </Button>
            ) : (
                (createUrl || actions.length > 0) && (
                    <div className="mt-2 flex w-full flex-col items-center">
                        {actions.length > 0 ? (
                            <ResourceHeaderActions
                                resource={resource}
                                actions={actions}
                                states={states}
                                primary={create}
                                className="w-full justify-center"
                            />
                        ) : (
                            create
                        )}
                    </div>
                )
            )}
            {!narrowed && <RenderHook hook="tableEmptyStateEnd" />}
        </div>
    );
}
