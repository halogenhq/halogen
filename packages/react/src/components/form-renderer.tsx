import type { FormDataConvertible } from '@inertiajs/core';
import * as dateTimePicker from '@/components/fields/date-time-picker';
import * as select from '@/components/fields/select';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import {
    isBuiltin,
    type AnyComponent,
    type BuiltinComponent,
    type FieldProps,
    type Operation,
    type ResourceRecord,
} from '@/types';

type Props = {
    components: AnyComponent[];
    operation: Operation;
    record?: ResourceRecord;
    errors: Record<string, string>;
    /** The resource's URL, under which relationship selects search their options. */
    resourceUrl: string;
    /** The labels of the records that the record's relationship selects have chosen, by field. */
    optionLabels?: Record<string, string>;
};

export function FormRenderer({ components, operation, record, errors, resourceUrl, optionLabels = {} }: Props) {
    return (
        <div className="grid gap-5 sm:grid-cols-2">
            {visibleComponents(components, operation).map((component, index) =>
                isBuiltin(component) ? (
                    <div key={component.name} className={span(component.columnSpan)}>
                        <BuiltinField
                            component={onPage(component, operation)}
                            value={record ? record[component.name] : component.default}
                            error={errors[component.name]}
                            resourceUrl={resourceUrl}
                            optionLabel={optionLabels[component.name]}
                        />
                    </div>
                ) : (
                    <div key={index} className="sm:col-span-2">
                        <UnknownComponent name={component.component} />
                    </div>
                ),
            )}
        </div>
    );
}

function BuiltinField({
    component,
    value,
    error,
    resourceUrl,
    optionLabel,
}: FieldProps<BuiltinComponent> & { resourceUrl: string; optionLabel?: string }) {
    switch (component.component) {
        case 'TextInput':
            return <textInput.TextInputField component={component} value={value} error={error} />;
        case 'Textarea':
            return <textarea.TextareaField component={component} value={value} error={error} />;
        case 'Select':
            return (
                <select.SelectField
                    component={component}
                    value={value}
                    error={error}
                    optionsUrl={resourceUrl}
                    optionLabel={optionLabel}
                />
            );
        case 'Toggle':
            return <toggle.ToggleField component={component} value={value} error={error} />;
        case 'DateTimePicker':
            return <dateTimePicker.DateTimePickerField component={component} value={value} error={error} />;
        default:
            return unreachable(component);
    }
}

/** Applies each visible built-in's `transform` to the submitted data, so that the server receives JSON values. */
export function transformFormData(
    components: AnyComponent[],
    operation: Operation,
    data: Record<string, FormDataConvertible>,
) {
    const transformed = { ...data };
    for (const component of visibleComponents(components, operation)) {
        if (isBuiltin(component)) transformed[component.name] = transform(component, data[component.name]);
    }
    return transformed;
}

function transform(component: BuiltinComponent, value: FormDataConvertible) {
    switch (component.component) {
        case 'TextInput':
            return textInput.transform(component, value);
        case 'Textarea':
            return textarea.transform(component, value);
        case 'Select':
            return select.transform(component, value);
        case 'Toggle':
            return toggle.transform(component, value);
        case 'DateTimePicker':
            return dateTimePicker.transform(component, value);
        default:
            return unreachable(component);
    }
}

/** The built-in as `operation`'s page shows it: `required` there when `requiredOn` names the page. */
function onPage(component: BuiltinComponent, operation: Operation): BuiltinComponent {
    const required = component.required || (component.requiredOn ?? []).includes(operation);
    return required === component.required ? component : { ...component, required };
}

function visibleComponents(components: AnyComponent[], operation: Operation) {
    return components.filter(
        (component) => !(Array.isArray(component.hiddenOn) && component.hiddenOn.includes(operation)),
    );
}

function UnknownComponent({ name }: { name: string }) {
    return (
        <div role="alert" className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
            Unknown component <code className="font-mono text-foreground">{name}</code>
        </div>
    );
}

function unreachable(component: never): never {
    throw new Error(`Unhandled built-in component ${JSON.stringify(component)}`);
}

function span(columnSpan: BuiltinComponent['columnSpan']) {
    return columnSpan === 1 ? undefined : 'sm:col-span-2';
}
