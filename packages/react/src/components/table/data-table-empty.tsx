import {
    activeItem,
    type ActionItem,
    type RecordActionState,
    type RenderHookProps,
    type Resource,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { blankListDescription } from '@halogenhq/core/table';
import { InboxIcon, SearchXIcon } from 'lucide-react';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { CreateButton } from '@/components/create-button';
import { HostComponent } from '@/components/host-component';
import { Icon } from '@/components/icon';
import { EmptyState } from '@/components/patterns/empty-state';
import { RenderHook } from '@/components/render-hook';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type Props = {
    resource: Resource;
    // A search or a filter narrows the list, so records may exist but not match: it offers Reset instead.
    narrowed: boolean;
    // The label of the tab that holds none, unless it is the one that the list opens on.
    tab: string | undefined;
    // The resource has no record yet, so its New button stands here rather than in the page's header.
    isBlank: boolean;
    canCreate: boolean;
    isSimple: boolean;
    // The page's address.
    url: string;
    // The empty state offers those that the table names.
    headerActions: ActionItem[];
    states: Record<string, RecordActionState>;
    onReset: () => void;
};

export function DataTableEmpty({
    resource,
    narrowed,
    tab,
    isBlank,
    canCreate,
    isSimple,
    url,
    headerActions,
    states,
    onReset,
}: Props) {
    const t = useTranslator();
    const panel = usePanel();
    const table = resource.table;
    const actions = actionsOf(headerActions)
        .filter((action) => table.emptyStateActions?.includes(action.name))
        // The page's header holds the actions' shortcuts.
        .map((action) => ({ ...action, keyBindings: undefined }));
    const label = resource.pluralModelLabel;
    const component = table.emptyStateComponent;
    const create = isBlank && canCreate && <CreateButton resource={resource} isSimple={isSimple} />;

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
                    <Button variant="outline" onClick={onReset}>
                        {t('table.no_results.clear')}
                    </Button>
                }
            />
        );
    }

    const heading = tab
        ? t('table.empty_state.heading_in_tab', { label, tab })
        : t(isBlank ? 'table.empty_state.heading_blank' : 'table.empty_state.heading', { label });
    const icon = table.emptyStateIcon ?? (isBlank ? activeItem(panel.navigation, url)?.icon : undefined);
    return (
        <EmptyState
            icon={icon ? <Icon name={icon} /> : <InboxIcon />}
            title={table.emptyStateHeading ?? heading}
            titleAs="p"
            description={
                table.emptyStateDescription ??
                (create && !table.emptyStateHeading ? blankListDescription(t, resource, panel.locale) : undefined)
            }
            actions={
                actions.length > 0 ? (
                    <ResourceHeaderActions
                        resource={resource}
                        actions={actions}
                        states={states}
                        primary={create}
                        className="w-full justify-center"
                    />
                ) : (
                    create
                )
            }
            end={<RenderHook hook="tableEmptyStateEnd" />}
        />
    );
}
