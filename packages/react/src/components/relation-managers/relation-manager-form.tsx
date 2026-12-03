import { LoaderCircleIcon } from 'lucide-react';
import { useState } from 'react';
import { failed } from '@/components/actions/action-runner';
import { ConflictDialog } from '@/components/conflict-dialog';
import { FormRenderer } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useFormStore, type FormEndpoint } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { recordTitle, recordUrl } from '@/lib/record';
import type { OptionLabels, Resource, ResourceRecord } from '@/types';

type Props = {
    /** The manager's schema, whose form the modal shows. */
    resource: Resource;
    /** The manager's URL, under which it creates and updates records and its relationship selects search. */
    managerUrl: string;
    /** The record to edit, with its version, or none to create one. */
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    /** The page prop of the manager's table, which a save reloads alone. */
    prop: string;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * A relation manager's create or edit modal: its form on a store of its own, which saves to the manager and comes back
 * to the page with the manager's table alone. It stays open with the fields' errors when the save fails, and a save
 * that another overtook asks which values to keep, as the edit page does.
 */
export function RelationManagerForm({ resource, managerUrl, record, optionLabels, prop, onClosed }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const endpoint: FormEndpoint = record
        ? { method: 'patch', url: recordUrl(managerUrl, resource, record) }
        : { method: 'post', url: managerUrl };
    const store = useFormStore(resource.form.components, record ? 'edit' : 'create', record, endpoint);
    const title = record
        ? t('resources.pages.edit.title', { title: recordTitle(resource, record) })
        : t('resources.pages.create.title', { label: resource.modelLabel });

    return (
        <Dialog
            open={open}
            onOpenChange={(next) => !store.processing && setOpen(next)}
            onOpenChangeComplete={(next) => !next && onClosed()}
        >
            <DialogContent className="sm:max-w-2xl!">
                <DialogHeader className="pr-8">
                    <DialogTitle>{title}</DialogTitle>
                </DialogHeader>
                <form
                    className="contents"
                    onSubmit={(event) => {
                        event.preventDefault();
                        store.submit(endpoint.method, endpoint.url, {
                            only: [prop],
                            preserveScroll: true,
                            invalidateCacheTags: resourceCacheTag(resource.slug),
                            onSuccess: (page) => !failed(page) && setOpen(false),
                        });
                    }}
                >
                    <FieldGroup className="max-h-[60vh] overflow-y-auto">
                        <FormRenderer
                            store={store}
                            resourceUrl={managerUrl}
                            optionLabels={optionLabels}
                            columns={resource.form.columns}
                        />
                    </FieldGroup>
                    <DialogFooter>
                        <Button
                            type="button"
                            variant="outline"
                            disabled={store.processing}
                            onClick={() => setOpen(false)}
                        >
                            {t('actions.cancel')}
                        </Button>
                        <Button type="submit" disabled={store.processing} aria-busy={store.processing || undefined}>
                            {store.processing && <LoaderCircleIcon className="animate-spin" />}
                            {t(record ? 'resources.form.save' : 'resources.form.create')}
                        </Button>
                    </DialogFooter>
                </form>
                {store.conflicts.length > 0 && (
                    <ConflictDialog
                        conflicts={store.conflicts}
                        onResolve={store.resolveConflicts}
                        onDismiss={store.dismissConflicts}
                    />
                )}
            </DialogContent>
        </Dialog>
    );
}
