import { html, LitElement, nothing } from 'lit';
import { signed } from './paper.js';
import { translator } from './words.js';

/**
 * The `SignatureEntry` entry: who signed the record, with the picture.
 * @typedef {import('../resources/js/halogen/signature-entry.schema').SignatureEntryProps} Props
 * @typedef {import('../resources/js/halogen/signature-entry.schema').SignatureEntryValue} Value
 */
class SignatureEntry extends LitElement {
    static properties = { props: { attribute: false }, value: { attribute: false } };

    constructor() {
        super();
        /** @type {Props | undefined} */
        this.props = undefined;
        /** @type {Value | undefined} */
        this.value = undefined;
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    render() {
        const { props, value } = this;
        if (!props) return nothing;
        const t = translator(props.labels);
        if (!value?.signer) return html`<span class="text-muted-foreground">${t('none')}</span>`;
        return html`
            <div class="flex flex-col gap-2 text-sm">
                <p class="font-medium" dir="auto">${value.signer}</p>
                ${signed({ signature: value, props, t })}
            </div>
        `;
    }
}

customElements.define('signature-entry', SignatureEntry);
