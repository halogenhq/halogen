import { cn } from 'cn';
import * as checkbox from '@/components/fields/checkbox';
import * as datePicker from '@/components/fields/date-picker';
import * as dateTimePicker from '@/components/fields/date-time-picker';
import * as grid from '@/components/fields/grid';
import * as numberInput from '@/components/fields/number-input';
import * as password from '@/components/fields/password';
import * as placeholder from '@/components/fields/placeholder';
import * as radio from '@/components/fields/radio';
import * as section from '@/components/fields/section';
import * as select from '@/components/fields/select';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import type { FieldState } from '@/lib/expr';
import { descriptionId, errorId, shownComponents, shownFields, type FormStore } from '@/lib/form-store';
import {
    isBuiltin,
    isLayout,
    type AnyComponent,
    type ColumnSpan,
    type FieldComponent,
    type LayoutComponent,
    type Operation,
} from '@/types';

type Props = {
    store: FormStore;
    /** The resource's URL, under which relationship selects search their options. */
    resourceUrl: string;
    /** The labels of the records that the record's relationship selects have chosen, by field. */
    optionLabels?: Record<string, string>;
};

/** What every component of the form renders with, inside layouts or not. */
type Context = Required<Props>;

const settled: FieldState = { hidden: false, required: false, disabled: false };

/**
 * Renders the store's form. Each field shows its value in the store and writes it back, and the store evaluates the
 * fields' `visibleWhen`, `hiddenWhen`, `requiredWhen` and `disabledWhen` as the user edits it, without a request. A
 * conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
 * validate it. Layouts nest components in their `children`, whose fields the form submits as its own.
 */
export function FormRenderer({ store, resourceUrl, optionLabels = {} }: Props) {
    return (
        <grid.GridLayout columns={2}>
            <Items
                components={store.components}
                columns={2}
                fallback="full"
                context={{ store, resourceUrl, optionLabels }}
            />
        </grid.GridLayout>
    );
}

/** The components of a grid of `columns` columns. Each spans its `columnSpan`, or else `fallback`. */
function Items({
    components,
    columns,
    fallback,
    context,
}: {
    components: AnyComponent[];
    columns: number;
    fallback: ColumnSpan;
    context: Context;
}) {
    const { operation, states } = context.store;
    return shownComponents(components, operation).map((component, index) => {
        if (!isBuiltin(component)) {
            return (
                <div key={index} className="sm:col-span-full">
                    <UnknownComponent name={component.component} />
                </div>
            );
        }
        const span = grid.columnSpan(component.columnSpan ?? fallback, columns);
        if (isLayout(component)) {
            return (
                <div key={`layout-${index}`} className={cn('min-w-0', span.className)} style={span.style}>
                    <Layout component={component} context={context} />
                </div>
            );
        }
        // The store carries a `Hidden` field's value, which nothing shows.
        if (component.component === 'Hidden') return null;
        const state = states.get(component.name) ?? settled;
        return (
            <div
                key={component.name}
                hidden={state.hidden}
                className={cn('min-w-0', span.className)}
                style={span.style}
            >
                <BuiltinField
                    component={onPage(component, operation, state.required)}
                    state={state}
                    context={context}
                />
            </div>
        );
    });
}

/** A section's components are laid out like the form's, and a grid's take one of its columns each by default. */
function Layout({ component, context }: { component: LayoutComponent; context: Context }) {
    const { operation, errors } = context.store;
    switch (component.component) {
        case 'Section':
            return (
                <section.SectionLayout
                    component={component}
                    invalid={shownFields(component.children, operation).some(({ name }) => errors[name])}
                >
                    <grid.GridLayout columns={2}>
                        <Items components={component.children} columns={2} fallback="full" context={context} />
                    </grid.GridLayout>
                </section.SectionLayout>
            );
        case 'Grid':
            return (
                <grid.GridLayout columns={component.columns}>
                    <Items components={component.children} columns={component.columns} fallback={1} context={context} />
                </grid.GridLayout>
            );
        default:
            return unreachable(component);
    }
}

function BuiltinField({
    component,
    state,
    context,
}: {
    component: Exclude<FieldComponent, { component: 'Hidden' }>;
    state: FieldState;
    context: Context;
}) {
    const { store, resourceUrl, optionLabels } = context;
    const { name, helperText } = component;
    const error = store.errors[name];
    const props = {
        value: store.values[name],
        onChange: (value: Parameters<FormStore['setValue']>[1]) => store.setValue(name, value),
        id: name,
        ariaDescribedBy:
            [helperText && descriptionId(name), error && errorId(name)].filter(Boolean).join(' ') || undefined,
        error,
        disabled: state.hidden || state.disabled,
    };
    switch (component.component) {
        case 'TextInput':
            return <textInput.TextInputField component={component} {...props} />;
        case 'Textarea':
            return <textarea.TextareaField component={component} {...props} />;
        case 'Select':
            return (
                <select.SelectField
                    component={component}
                    {...props}
                    optionsUrl={resourceUrl}
                    optionLabel={optionLabels[name]}
                />
            );
        case 'Toggle':
            return <toggle.ToggleField component={component} {...props} />;
        case 'DateTimePicker':
            return <dateTimePicker.DateTimePickerField component={component} {...props} />;
        case 'NumberInput':
            return <numberInput.NumberInputField component={component} {...props} />;
        case 'Checkbox':
            return <checkbox.CheckboxField component={component} {...props} />;
        case 'Radio':
            return <radio.RadioField component={component} {...props} />;
        case 'DatePicker':
            return <datePicker.DatePickerField component={component} {...props} />;
        case 'Password':
            return <password.PasswordField component={component} {...props} />;
        case 'Placeholder':
            return (
                <placeholder.PlaceholderField
                    component={component}
                    value={store.record ? store.record[name] : component.default}
                />
            );
        default:
            return unreachable(component);
    }
}

/** The built-in as `operation`'s page shows it: `required` there when `requiredOn` names the page or `requiredWhen` holds. */
function onPage<C extends FieldComponent>(component: C, operation: Operation, requiredWhen: boolean): C {
    const required = component.required || (component.requiredOn ?? []).includes(operation) || requiredWhen;
    return required === component.required ? component : { ...component, required };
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
