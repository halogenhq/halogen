import { HALOGEN_CHANGE } from '@halogenhq/core';
import { html, LitElement, nothing } from 'lit';
import { live } from 'lit/directives/live.js';

const DIGITS = new Set(['ean_13', 'ean_8', 'upc_a', 'upc_e', 'itf_14']);

const CONTROLS =
    ':is(input:not([type=hidden], [type=checkbox], [type=radio], [type=file], [readonly]), textarea:not([readonly]), select):enabled';

/**
 * The `BarcodesInput` field: a text that a hand scanner types as a keyboard does. The panel draws the field's label,
 * helper text and error around it.
 * @typedef {import('../resources/js/halogen/barcodes-input.schema').BarcodesInputProps} Props
 * @typedef {import('@halogenhq/core').HalogenFieldElement<Props, string>} Field
 */
class BarcodesInput extends LitElement {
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
        /** @type {string | null} */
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
        return html`
            <input
                type="text"
                id=${this.controlId || nothing}
                class="halogen-input"
                autocomplete="off"
                autocapitalize="off"
                spellcheck="false"
                inputmode=${DIGITS.has(this.props?.format) ? 'numeric' : nothing}
                aria-describedby=${this.describedBy || nothing}
                aria-invalid=${this.error ? 'true' : nothing}
                ?disabled=${this.disabled}
                .value=${live(this.value ?? '')}
                @input=${({ target }) => this.#change(target.value)}
                @keydown=${this.#keep}
            />
        `;
    }

    #change(code) {
        this.value = code || null;
        this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { bubbles: true, detail: this.value }));
    }

    // A scanner ends each code with Enter, which would send the form. It goes on to the next input instead, and never to
    // a button, where the next code's Enter would press it.
    #keep(event) {
        const { key, target, isComposing, ctrlKey, metaKey } = event;
        if (key !== 'Enter' || isComposing || ctrlKey || metaKey) return;
        event.preventDefault();
        const code = target.value.trim();
        if (code !== target.value) this.#change(code);
        const controls = [...(target.form?.querySelectorAll(CONTROLS) ?? [])].filter(
            (control) => control === target || control.checkVisibility?.({ visibilityProperty: true }) !== false,
        );
        const next = controls[controls.indexOf(target) + 1];
        if (next) next.focus();
        else target.select();
    }
}

customElements.define('barcodes-input', BarcodesInput);
