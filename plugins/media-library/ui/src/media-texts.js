import { HALOGEN_CHANGE } from '@halogenhq/core';
import { html, LitElement, nothing } from 'lit';
import { fieldsOf, textFields, textsOf } from './text-fields.js';
import { translator } from './words.js';

/**
 * The `MediaTexts` field's component: the texts of one media in the Media page's window.
 * @typedef {import('../resources/js/halogen/media-texts.schema').MediaTextsProps} Props
 * @typedef {import('../resources/js/halogen/media-texts.schema').MediaTextsValue} Value
 * @typedef {import('@halogenhq/core').HalogenFieldElement<Props, Value>} Field
 */
export class MediaTexts extends LitElement {
    static properties = {
        props: { attribute: false },
        value: { attribute: false },
        controlId: { attribute: false },
        describedBy: { attribute: false },
        error: { attribute: false },
        disabled: { attribute: false },
    };

    constructor() {
        super();
        /** @type {Props | undefined} */
        this.props = undefined;
        /** @type {Value | null} */
        this.value = null;
        this.controlId = '';
        /** @type {Field['describedBy']} */
        this.describedBy = undefined;
        /** @type {Field['error']} */
        this.error = undefined;
        this.disabled = false;
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    render() {
        const { props, value } = this;
        if (!props) return nothing;
        const fields = fieldsOf(props.properties, value ?? {}, Boolean(value?.mimeType?.startsWith('image/')));
        return html`
            <div class="flex flex-col gap-4">
                ${textFields({
                    id: this.controlId || 'media-texts',
                    controlId: this.controlId,
                    describedBy: this.describedBy ?? undefined,
                    isInvalid: Boolean(this.error),
                    fields,
                    texts: textsOf(fields, value ?? {}),
                    languages: props.languages,
                    t: translator(props.labels),
                    disabled: this.disabled,
                    onChange: (change) => this.#change(change(textsOf(fields, this.value ?? {}))),
                })}
            </div>
        `;
    }

    /** @param {import('./text-fields.js').Texts} texts */
    #change(texts) {
        this.value = { ...this.value, ...texts };
        this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail: this.value, bubbles: true }));
    }
}

customElements.define('media-library-texts', MediaTexts);
