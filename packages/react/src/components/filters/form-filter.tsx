import { sameJson, type Form } from '@halogenhq/core';
import { formFilterRecord, formFilterValue, type FilterOf } from '@halogenhq/core/filters';
import { useEffect, useRef, useState, type RefObject } from 'react';
import type { FilterProps } from '@/components/filters/filter-select';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/hooks/use-form-store';

/** A query filter with a form of its own in place of a checkbox. */
export type FormQueryFilter = FilterOf<'QueryFilter'> & { form: Form };

/**
 * A query filter's form, which the server lays out over the filter's input: its fields' values are the filter's value,
 * `filter[name][field]`, which the server validates by the form's rules before the filter's query reads them. A value
 * that comes from elsewhere, as a chip that clears a field or Reset, starts the form again from it.
 */
export function FormFilter(props: FilterProps<FormQueryFilter>) {
    const incoming = props.value;
    // What the form last sent, which comes back from the list without starting the form again.
    const sent = useRef(incoming);
    const [seen, setSeen] = useState(incoming);
    const [version, setVersion] = useState(0);
    if (!sameJson(incoming, seen)) {
        setSeen(incoming);
        if (!sameJson(incoming, sent.current)) {
            sent.current = incoming;
            setVersion((current) => current + 1);
        }
    }
    return <FilterForm key={version} {...props} sent={sent} />;
}

function FilterForm({
    filter,
    value,
    onChange,
    labelId,
    optionsUrl,
    sent,
}: FilterProps<FormQueryFilter> & { sent: RefObject<FilterProps['value']> }) {
    const form = filter.form;
    const store = useFormStore({ components: form.components, operation: 'create', record: formFilterRecord(value) });
    const next = formFilterValue(store.submitted);
    useEffect(() => {
        if (sameJson(next, sent.current)) return;
        sent.current = next;
        onChange(next);
    }, [next]);

    return (
        <div role="group" aria-labelledby={labelId}>
            <FormRenderer store={store} resourceUrl={optionsUrl} columns={form.columns} />
        </div>
    );
}
