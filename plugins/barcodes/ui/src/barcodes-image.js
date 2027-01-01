// A code as a picture, in a list and on a record's page. It reads its attributes too and imports nothing of the panel, so a
// page outside it, such as one that becomes a PDF, draws the same picture from this module alone.
import { draw } from './draw.js';

/** @typedef {import('../resources/js/halogen/barcodes-image.schema').BarcodesImageProps} Props */
class BarcodesImage extends HTMLElement {
    static observedAttributes = ['value', 'format', 'without-text'];

    /** @type {Props | undefined} */
    #props;
    #value;
    #drawn = '';

    set props(props) {
        this.#props = props;
        this.#draw();
    }

    set value(value) {
        this.#value = value;
        this.#draw();
    }

    connectedCallback() {
        this.#draw();
    }

    attributeChangedCallback() {
        this.#draw();
    }

    #draw() {
        if (!this.isConnected) return;
        const code = String(this.#value ?? this.getAttribute('value') ?? '');
        const format = this.#props?.format ?? this.getAttribute('format') ?? 'code_128';
        const hasText = this.#props?.hasText ?? !this.hasAttribute('without-text');
        // A list's picture is as small as its bars stay sharp.
        const scale = this.column ? 1 : 2;
        const key = JSON.stringify([code, format, hasText, scale]);
        if (key === this.#drawn) return;
        this.#drawn = key;
        this.textContent = '';
        if (code === '') return;
        try {
            const { svg, width, height } = draw({ code, format, hasText });
            this.innerHTML = svg;
            const image = this.firstElementChild;
            image.setAttribute('width', String(width * scale));
            image.setAttribute('height', String(height * scale));
            image.setAttribute('role', 'img');
            image.setAttribute('aria-label', code);
        } catch {
            // A code from before its format had a rule, which nothing could read.
            this.textContent = code;
        }
    }
}

customElements.define('barcodes-image', BarcodesImage);
