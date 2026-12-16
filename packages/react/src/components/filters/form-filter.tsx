import { sameJson, type Form } from '@halogenhq/core';
import { formFilterRecord, formFilterValue, type FilterOf } from '@halogenhq/core/filters';
import { useEffect, useEffectEvent, useState } from 'react';
import type { FilterProps } from '@/components/filters/filter-select';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';

export type FormQueryFilter = FilterOf<'QueryFilter'> & { form: Form };

// A value that comes from elsewhere, as a chip that clears a field or Reset, starts the form again from it.
export function FormFilter(props: FilterProps<FormQueryFilter>) {
    const { value: incoming, onChange } = props;
    // What the form last sent, which comes back from the list without starting the form again.
    const [sent, setSent] = useState(incoming);
    const [seen, setSeen] = useState(incoming);
    const [version, setVersion] = useState(0);
    if (!sameJson(incoming, seen)) {
        setSeen(incoming);
        if (!sameJson(incoming, sent)) {
            setSent(incoming);
            setVersion((current) => current + 1);
        }
    }
    const send: typeof onChange = (next) => {
        if (sameJson(next, sent)) return;
        setSent(next);
        onChange(next);
    };
    return <FilterForm key={version} {...props} onChange={send} />;
}

function FilterForm({ filter, value, onChange, labelId, optionsUrl }: FilterProps<FormQueryFilter>) {
    const form = filter.form;
    const store = useFormStore({ components: form.components, operation: 'create', record: formFilterRecord(value) });
    const submitted = useFormSelector(store, (form) => form.submitted);
    const send = useEffectEvent(onChange);
    useEffect(() => send(formFilterValue(submitted)), [submitted]);

    return (
        <div role="group" aria-labelledby={labelId}>
            <FormRenderer store={store} resourceUrl={optionsUrl} columns={form.columns} />
        </div>
    );
}
