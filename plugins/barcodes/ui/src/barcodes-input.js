import { HALOGEN_CHANGE } from '@halogenhq/core';
import { html, LitElement, nothing } from 'lit';
import { live } from 'lit/directives/live.js';
import { Camera } from 'lucide-static';
import { hasCamera, loadCamera } from './camera.js';
import { icon } from './icons.js';

const DIGITS = new Set(['ean_13', 'ean_8', 'upc_a', 'upc_e', 'itf_14']);

const CONTROLS =
    ':is(input:not([type=hidden], [type=checkbox], [type=radio], [type=file], [readonly]), textarea:not([readonly]), select):enabled';

/**
 * The `BarcodesInput` field: a text that a hand scanner types as a keyboard does, or that the camera reads where the
 * panel has it. The panel draws the field's label, helper text and error around it.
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
        _isCameraOn: { state: true },
        _hasCameraFailed: { state: true },
        _read: { state: true },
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
        this._isCameraOn = false;
        this._hasCameraFailed = false;
        // The code that the camera read last, which a screen reader says.
        this._read = '';
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    render() {
        const camera = this.disabled || !hasCamera() ? null : this.props?.camera;
        return html`
            <div class="relative">
                <input
                    type="text"
                    id=${this.controlId || nothing}
                    class="halogen-input ${camera ? 'pe-9! pointer-coarse:pe-11!' : ''}"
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
                ${
                    camera
                        ? html`<button
                              type="button"
                              class="absolute inset-y-0 end-0 flex w-9 items-center justify-center rounded-lg text-muted-foreground hover:text-foreground! focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring pointer-coarse:w-11"
                              aria-label=${camera.use}
                              title=${camera.use}
                              aria-expanded=${this._isCameraOn ? 'true' : 'false'}
                              @click=${this.#toggleCamera}
                          >
                              ${icon(Camera)}
                          </button>`
                        : nothing
                }
            </div>
            ${
                camera && this._isCameraOn
                    ? html`<barcodes-camera
                          class="mt-2 block"
                          .labels=${camera}
                          .formats=${[this.props.format]}
                          @barcodes-read=${({ detail }) => this.#take(detail)}
                          @barcodes-stop=${this.#closeCamera}
                      ></barcodes-camera>`
                    : nothing
            }
            ${
                camera
                    ? html`<p
                          role="status"
                          class=${this._hasCameraFailed ? 'mt-2 text-sm text-destructive' : 'sr-only'}
                      >
                          ${this._hasCameraFailed ? camera.failed : this._read}
                      </p>`
                    : nothing
            }
        `;
    }

    async #toggleCamera() {
        if (this._isCameraOn) {
            this._isCameraOn = false;
            return;
        }
        this._read = '';
        this._isCameraOn = await loadCamera();
        this._hasCameraFailed = !this._isCameraOn;
    }

    // The focus goes back to the button and not to the input, where a phone would open its keyboard.
    #closeCamera() {
        this._isCameraOn = false;
        this.querySelector('button')?.focus();
    }

    #take(code) {
        this.#change(code);
        this._read = code;
        this.#closeCamera();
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
