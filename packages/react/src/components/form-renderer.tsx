import type { FormDataConvertible } from '@inertiajs/core';
import type { Component, FieldModule, Operation, ResourceRecord } from '@/types';

const fields: Record<string, FieldModule> = Object.fromEntries(
    Object.entries(import.meta.glob<FieldModule>('./fields/*.tsx', { eager: true })).map(([path, module]) => [
        componentName(path),
        module,
    ]),
);

/** `./fields/date-time-picker.tsx` renders the `DateTimePicker` component. */
function componentName(path: string) {
    const file = path.slice(path.lastIndexOf('/') + 1, -'.tsx'.length);
    return file.replace(/(^|-)(\w)/g, (_, _dash, letter: string) => letter.toUpperCase());
}

type Props = {
    components: Component[];
    operation: Operation;
    record?: ResourceRecord;
    errors: Record<string, string>;
};

export function FormRenderer({ components, operation, record, errors }: Props) {
    return (
        <div className="grid gap-5 sm:grid-cols-2">
            {visibleComponents(components, operation).map((component, index) => {
                const name = text(component.name);
                const field = fields[component.component];
                return (
                    <div key={name ?? index} className={span(component.columnSpan)}>
                        {field ? (
                            <field.default
                                component={component}
                                name={name ?? ''}
                                label={text(component.label) ?? name ?? ''}
                                required={component.required === true}
                                placeholder={text(component.placeholder)}
                                helperText={text(component.helperText)}
                                value={name === undefined ? undefined : record?.[name]}
                                error={name === undefined ? undefined : errors[name]}
                            />
                        ) : (
                            <UnknownComponent name={component.component} />
                        )}
                    </div>
                );
            })}
        </div>
    );
}

/** Applies each visible field's `transform` to the submitted data, so that the server receives JSON values. */
export function transformFormData(
    components: Component[],
    operation: Operation,
    data: Record<string, FormDataConvertible>,
) {
    const transformed = { ...data };
    for (const component of visibleComponents(components, operation)) {
        const name = text(component.name);
        const transform = fields[component.component]?.transform;
        if (name !== undefined && transform) transformed[name] = transform(data[name]);
    }
    return transformed;
}

function visibleComponents(components: Component[], operation: Operation) {
    return components.filter((component) => ![component.hiddenOn].flat().includes(operation));
}

function UnknownComponent({ name }: { name: string }) {
    return (
        <div role="alert" className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
            Unknown component <code className="font-mono text-foreground">{name}</code>
        </div>
    );
}

function text(value: unknown) {
    return typeof value === 'string' ? value : undefined;
}

function span(columnSpan: unknown) {
    return columnSpan === 1 ? undefined : 'sm:col-span-2';
}
