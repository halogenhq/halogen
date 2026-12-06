import {
    HALOGEN_CHANGE,
    HALOGEN_LAYOUT,
    type CustomColumn,
    type CustomEntry,
    type HalogenLayoutDetail,
    type ResourceRecord,
    type Widget,
} from '@halogenhq/core';

// The element fixtures: a custom element of each kind that the panel hosts, written with the platform's Custom
// Elements alone, as a host's or a plugin's framework-free component is. Each defines a property for each prop it
// reads and renders again as one is set, into its light DOM. `runElements` registers them, and a renderer may load this
// module in its own tests or in a page of its E2E as `@halogenhq/conformance/elements`. Importing it defines them.

/** A field's control: a text input that the panel's label names through `controlId`, which announces each change. */
class ConformanceField extends HTMLElement {
    #input = Object.assign(document.createElement('input'), { type: 'text' });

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

    set ariaDescribedBy(ids: string | undefined) {
        if (ids) this.#input.setAttribute('aria-describedby', ids);
        else this.#input.removeAttribute('aria-describedby');
    }

    set error(error: string | undefined) {
        this.#input.toggleAttribute('aria-invalid', !!error);
    }

    set disabled(disabled: boolean) {
        this.#input.disabled = disabled;
    }

    connectedCallback() {
        if (!this.contains(this.#input)) this.append(this.#input);
    }
}

/** Shows the text that `text` gives it, again each time a prop it reads is set. */
abstract class TextElement extends HTMLElement {
    protected abstract text(): string;

    protected render() {
        this.textContent = this.text();
    }

    connectedCallback() {
        this.render();
    }
}

/** A table cell, which shows the record's value. */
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

/** An entry, which shows the record's value. */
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

/** A widget, which shows the `text` of its data. */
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

/** A render hook's component, which shows the `text` of its props. */
class ConformanceHook extends TextElement {
    #props?: { text: string };

    set props(props: { text: string }) {
        this.#props = props;
        this.render();
    }

    protected text() {
        return this.#props?.text ?? '';
    }
}

/**
 * A custom page's content, which shows the `summary` of its props, and sets the page's title to their `heading` as it
 * connects, with `halogen-layout`.
 */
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

/** The fixtures' tags, by the kind of component each is. */
export const tags = {
    field: 'conformance-field',
    column: 'conformance-column',
    entry: 'conformance-entry',
    widget: 'conformance-widget',
    hook: 'conformance-hook',
    page: 'conformance-page',
} as const;

const elements: Record<keyof typeof tags, CustomElementConstructor> = {
    field: ConformanceField,
    column: ConformanceColumn,
    entry: ConformanceEntry,
    widget: ConformanceWidget,
    hook: ConformanceHook,
    page: ConformancePage,
};

for (const [kind, tag] of Object.entries(tags) as [keyof typeof tags, string][]) {
    if (!customElements.get(tag)) customElements.define(tag, elements[kind]);
}
