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
import { EmptyState } from '@/components/patterns/empty-state';
import { RenderHook, useRenderHook } from '@/components/render-hook';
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
    const hasHook = useRenderHook('tableEmptyStateEnd').length > 0;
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

    if (narrowed) {
        return (
            <EmptyState
                icon={<SearchXIcon />}
                title={t('table.no_results.heading', { label })}
                titleAs="p"
                description={t('table.no_results.description')}
                actions={
                    <Button variant="outline" className={cn('h-control', controlSurface)} onClick={onReset}>
                        {t('table.no_results.clear')}
                    </Button>
                }
            />
        );
    }

    const heading = tab
        ? t('table.empty_state.heading_in_tab', { label, tab })
        : t('table.empty_state.heading', { label });
    return (
        <EmptyState
            icon={table.emptyStateIcon ? <Icon name={table.emptyStateIcon} /> : <InboxIcon />}
            title={table.emptyStateHeading ?? heading}
            titleAs="p"
            description={table.emptyStateDescription}
            actions={
                (createUrl || actions.length > 0 || hasHook) && (
                    <>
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
                        {hasHook && (
                            <div className="w-full">
                                <RenderHook hook="tableEmptyStateEnd" />
                            </div>
                        )}
                    </>
                )
            }
        />
    );
}
