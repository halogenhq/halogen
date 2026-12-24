import { sameJson, type FilterValue, type Form } from '@halogenhq/core';
import { formFilterState, formFilterValue, type FilterOf } from '@halogenhq/core/filters';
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

function FilterForm({
    filter,
    value,
    applied,
    form: held,
    onChange,
    labelId,
    optionsUrl,
}: FilterProps<FormQueryFilter>) {
    const form = filter.form;
    const [{ record, optionLabels }] = useState(() => formFilterState(value, applied, held));
    const store = useFormStore({ components: form.components, operation: 'create', record });
    const submitted = useFormSelector(store, (form) => form.submitted);
    const send = useEffectEvent((next: FilterValue | undefined) => {
        // A decoded value may read otherwise than the text that it came from, as 5 and "05" do.
        if (sameJson(next, formFilterValue(record))) next = value;
        onChange(next);
    });
    useEffect(() => send(formFilterValue(submitted)), [submitted]);

    return (
        <div role="group" aria-labelledby={labelId}>
            <FormRenderer
                store={store}
                resourceUrl={`${optionsUrl}/filters/${encodeURIComponent(filter.name)}`}
                optionLabels={optionLabels}
                columns={form.columns}
            />
        </div>
    );
}
