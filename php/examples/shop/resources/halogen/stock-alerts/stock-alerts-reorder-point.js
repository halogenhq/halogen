/**
 * The Stock alerts plugin's field of a product's reorder point, a custom element that every renderer hosts: a number
 * input of whole units, which writes `null` when it's empty, so that the product reorders below the shop's threshold.
 * The panel draws the field's label, helper text and error around it.
 *
 * @typedef {import('@halogenhq/core').HalogenFieldElement<null, number>} Field
 */
class StockAlertsReorderPoint extends HTMLElement {
    /** @type {HTMLInputElement | undefined} */
    #input;
    /** @type {Field['value']} */
    #value = null;
    #disabled = false;
    #controlId = '';
    /** @type {Field['describedBy']} */
    #describedBy;
    /** @type {Field['error']} */
    #error;

    /** @param {Field['value']} value */
    set value(value) {
        this.#value = value;
        this.#render();
    }

    get value() {
        return this.#value;
    }

    /** @param {boolean} disabled */
    set disabled(disabled) {
        this.#disabled = disabled;
        this.#render();
    }

    /** @param {string} id */
    set controlId(id) {
        this.#controlId = id;
        this.#render();
    }

    /** @param {Field['describedBy']} ids */
    set describedBy(ids) {
        this.#describedBy = ids;
        this.#render();
    }

    /** @param {Field['error']} error */
    set error(error) {
        this.#error = error;
        this.#render();
    }

    connectedCallback() {
        if (!this.#input) {
            this.#input = this.appendChild(document.createElement('input'));
            this.#input.type = 'number';
            this.#input.min = '1';
            this.#input.step = '1';
            this.#input.inputMode = 'numeric';
            this.#input.className = 'stock-alerts-reorder-point';
            this.#input.addEventListener('input', () => {
                const units = this.#input?.valueAsNumber;
                this.#value = units === undefined || Number.isNaN(units) ? null : Math.trunc(units);
                this.dispatchEvent(new CustomEvent('halogen-change', { bubbles: true, detail: this.#value }));
            });
        }
        this.#render();
    }

    #render() {
        const input = this.#input;
        if (!input) return;
        input.id = this.#controlId;
        input.disabled = this.#disabled;
        input.toggleAttribute('aria-invalid', Boolean(this.#error));
        if (this.#describedBy) input.setAttribute('aria-describedby', this.#describedBy);
        else input.removeAttribute('aria-describedby');
        if (document.activeElement !== input) input.value = this.#value === null ? '' : String(this.#value);
    }
}

customElements.define('stock-alerts-reorder-point', StockAlertsReorderPoint);
