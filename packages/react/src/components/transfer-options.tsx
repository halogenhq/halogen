import type { Component, FormStore, OptionLabels } from '@halogenhq/core';
import { useImperativeHandle, type Ref } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/hooks/use-form-store';

type Props = {
    components: Component[];
    // The labels of the choices that the fields start with.
    optionLabels?: OptionLabels;
    // The export's or the import's endpoint, under which the fields ask the server.
    url: string;
    // The resource's URL, or a relation manager's.
    resourceUrl: string;
    // The dialog reads the values from it, and gives it their errors.
    storeRef: Ref<FormStore>;
};

// The options that an export or an import asks for, in the dialog's form beside its own fields.
export function TransferOptions({ components, optionLabels, url, resourceUrl, storeRef }: Props) {
    const store = useFormStore({ components, operation: 'create', live: { url: `${url}/form-state` } });
    useImperativeHandle(storeRef, () => store, [store]);
    return (
        <FormRenderer
            store={store}
            resourceUrl={resourceUrl}
            optionsUrl={url}
            optionLabels={optionLabels}
            columns={{}}
        />
    );
}
