import {
    HALOGEN_CHANGE,
    HALOGEN_LAYOUT,
    type CustomColumn,
    type CustomEntry,
    type CustomFilter,
    type CustomLayout,
    type FieldOptions,
    type FieldUpload,
    type FilterValue,
    type HalogenLayoutDetail,
    type HostForm,
    type ResourceRecord,
    type Widget,
} from '@halogenhq/core';

// The element fixtures: a custom element of each kind that the panel hosts, written with the platform's Custom
// Elements alone, as a host's or a plugin's framework-free component is. Each defines a property for each prop it
// reads and renders again as one is set, into its light DOM. `runElements` registers them, and a renderer may load this
// module in its own tests or in a page of its E2E as `@halogenhq/conformance/elements`. Importing it defines them.

// The panel's label names the input through `controlId`. `options`, `upload` and `form` are kept for `runElements` to call.
class ConformanceField extends HTMLElement {
    #input = Object.assign(document.createElement('input'), { type: 'text' });
    #options?: FieldOptions;
    #upload?: FieldUpload;
    #form?: HostForm;

    constructor() {
        super();
        this.#input.addEventListener('input', () =>
            this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail: this.#input.value, bubbles: true })),
        );
    }

    set controlId(id: string) {
        this.#input.id = id;
    }

    set value(value: unknown) {
        this.#input.value = typeof value === 'string' ? value : '';
    }

    set describedBy(ids: string | undefined) {
        if (ids) this.#input.setAttribute('aria-describedby', ids);
        else this.#input.removeAttribute('aria-describedby');
    }

    set error(error: string | undefined) {
        this.#input.toggleAttribute('aria-invalid', !!error);
    }

    set disabled(disabled: boolean) {
        this.#input.disabled = disabled;
    }

    set options(options: FieldOptions) {
        this.#options = options;
    }

    get options(): FieldOptions | undefined {
        return this.#options;
    }

    set upload(upload: FieldUpload) {
        this.#upload = upload;
    }

    get upload(): FieldUpload | undefined {
        return this.#upload;
    }

    set form(form: HostForm | undefined) {
        this.#form = form;
    }

    get form(): HostForm | undefined {
        return this.#form;
    }

    connectedCallback() {
        if (!this.contains(this.#input)) this.append(this.#input);
    }
}

// Announces the filter's value, `{ min }`, or `undefined` once it is empty.
class ConformanceFilter extends HTMLElement {
    #input = Object.assign(document.createElement('input'), { type: 'text', inputMode: 'numeric' });
    #filter?: CustomFilter;

    constructor() {
        super();
        this.#input.addEventListener('input', () => {
            const detail: FilterValue | undefined = this.#input.value ? { min: this.#input.value } : undefined;
            this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail, bubbles: true }));
        });
    }

    set filter(filter: CustomFilter) {
        this.#filter = filter;
        this.#input.name = `filter[${filter.name}][min]`;
    }

    set labelId(id: string) {
        this.#input.setAttribute('aria-labelledby', id);
    }

    set value(value: FilterValue | undefined) {
        const min = value && typeof value === 'object' && !Array.isArray(value) ? value.min : undefined;
        this.#input.value = typeof min === 'string' ? min : '';
    }

    connectedCallback() {
        if (this.#filter && !this.contains(this.#input)) this.append(this.#input);
    }
}

// Places each child, which the panel renders in its light DOM, in a slot of the names that `slotNames` lists.
class ConformanceLayout extends HTMLElement {
    #root = this.attachShadow({ mode: 'open' });
    #component?: CustomLayout;
    #slotNames: string[] = [];

    set component(component: CustomLayout) {
        this.#component = component;
        this.render();
    }

    set slotNames(names: string[]) {
        this.#slotNames = names;
        this.render();
    }

    private render() {
        const stamp = (this.#component?.props as { stamp?: string } | null)?.stamp ?? '';
        const heading = Object.assign(document.createElement('p'), { textContent: stamp });
        const slots = this.#slotNames.map((name) => Object.assign(document.createElement('slot'), { name }));
        const card = document.createElement('section');
        card.setAttribute('aria-label', stamp);
        card.append(heading, ...slots);
        this.#root.replaceChildren(card);
    }
}

// Renders again each time a prop that `text` reads is set.
abstract class TextElement extends HTMLElement {
    protected abstract text(): string;

    protected render() {
        this.textContent = this.text();
    }

    connectedCallback() {
        this.render();
    }
}

class ConformanceColumn extends TextElement {
    #value: unknown;
    #column?: CustomColumn;
    #record?: ResourceRecord;

    set column(column: CustomColumn) {
        this.#column = column;
        this.render();
    }

    set value(value: unknown) {
        this.#value = value;
        this.render();
    }

    set record(record: ResourceRecord) {
        this.#record = record;
        this.render();
    }

    protected text() {
        return this.#column && this.#record ? String(this.#value ?? '') : '';
    }
}

class ConformanceEntry extends TextElement {
    #value: unknown;
    #component?: CustomEntry;

    set component(component: CustomEntry) {
        this.#component = component;
        this.render();
    }

    set value(value: unknown) {
        this.#value = value;
        this.render();
    }

    protected text() {
        return this.#component ? String(this.#value ?? '') : '';
    }
}

class ConformanceWidget extends TextElement {
    #widget?: Widget;
    #data?: { text: string };

    set widget(widget: Widget) {
        this.#widget = widget;
        this.render();
    }

    set data(data: { text: string }) {
        this.#data = data;
        this.render();
    }

    protected text() {
        return this.#widget && this.#data ? this.#data.text : '';
    }
}

// `recordKey` is the row's, in a hook of a row.
class ConformanceHook extends TextElement {
    #props?: { text: string };
    #recordKey?: string;

    set props(props: { text: string }) {
        this.#props = props;
        this.render();
    }

    set recordKey(key: string | undefined) {
        this.#recordKey = key;
        this.render();
    }

    protected text() {
        const text = this.#props?.text ?? '';
        return this.#recordKey === undefined ? text : `${text} ${this.#recordKey}`;
    }
}

// Sets the page's title with `halogen-layout` as it connects.
class ConformancePage extends TextElement {
    #pageTitle = '';
    #props?: { heading: string; summary: string };

    set pageTitle(title: string) {
        this.#pageTitle = title;
    }

    set props(props: { heading: string; summary: string }) {
        this.#props = props;
        this.render();
    }

    protected text() {
        return this.#props?.summary ?? '';
    }

    override connectedCallback() {
        super.connectedCallback();
        const detail: HalogenLayoutDetail = { title: this.#props?.heading ?? this.#pageTitle };
        this.dispatchEvent(new CustomEvent(HALOGEN_LAYOUT, { detail, bubbles: true }));
    }
}

export const tags = {
    field: 'conformance-field',
    column: 'conformance-column',
    entry: 'conformance-entry',
    widget: 'conformance-widget',
    hook: 'conformance-hook',
    page: 'conformance-page',
    filter: 'conformance-filter',
    layout: 'conformance-layout',
} as const;

const elements: Record<keyof typeof tags, CustomElementConstructor> = {
    field: ConformanceField,
    column: ConformanceColumn,
    entry: ConformanceEntry,
    widget: ConformanceWidget,
    hook: ConformanceHook,
    page: ConformancePage,
    filter: ConformanceFilter,
    layout: ConformanceLayout,
};

for (const [kind, tag] of Object.entries(tags) as [keyof typeof tags, string][]) {
    if (!customElements.get(tag)) customElements.define(tag, elements[kind]);
}
