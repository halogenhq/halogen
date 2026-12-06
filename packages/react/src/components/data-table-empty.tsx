import type { Resource } from '@halogenhq/core';
import { InboxIcon, PlusIcon, SearchXIcon } from 'lucide-react';
import { CreateLink } from '@/components/create-link';
import { Icon } from '@/components/icon';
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
    onReset: () => void;
};

/**
 * What a list without rows shows: the table's empty state, with its heading, description and icon, and the create
 * action, or when a search or filter narrows the list, that nothing matches, with a Reset.
 */
export function DataTableEmpty({ resource, narrowed, createUrl, onReset }: Props) {
    const t = useTranslator();
    const table = resource.table;
    const label = resource.pluralModelLabel;

    return (
        <div className="flex flex-col items-center gap-2 px-4 py-10 text-center">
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
                createUrl && (
                    <Button className="mt-2" render={<CreateLink href={createUrl} />}>
                        <PlusIcon />
                        {t('resources.actions.new', { label: resource.modelLabel })}
                    </Button>
                )
            )}
        </div>
    );
}
