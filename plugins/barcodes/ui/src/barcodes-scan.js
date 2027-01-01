import { HALOGEN_VISIT, requestJson } from '@halogenhq/core';
import { html, LitElement, nothing } from 'lit';
import { ScanBarcode } from 'lucide-static';
import { hasCamera, loadCamera } from './camera.js';
import { icon } from './icons.js';
import { BUTTON, OUTLINE } from './parts.js';
import { translator } from './words.js';

const FORMATS = ['code_128', 'ean_13', 'ean_8', 'upc_a', 'upc_e', 'itf_14', 'code_39', 'qr_code', 'data_matrix'];

let count = 0;

/**
 * The button of the top bar whose window takes a code from a hand scanner, or from the camera where the panel has it,
 * and opens the record that has it. The input keeps the focus, so the next code works after one that finds nothing.
 * @typedef {import('../resources/js/halogen/barcodes-scan.schema').BarcodesScanProps} Props
 * @typedef {import('../resources/js/halogen/barcodes-scan.schema').ScannedRecord} ScannedRecord
 */
class BarcodesScan extends LitElement {
    static properties = {
        props: { attribute: false },
        _code: { state: true },
        _found: { state: true },
        _isBusy: { state: true },
        _hasFailed: { state: true },
        _isCameraOn: { state: true },
        _hasCameraFailed: { state: true },
    };

    #id = `halogen-barcodes-scan-${++count}`;
    // Counts the searches, so that the answer to an older one is dropped.
    #searches = 0;

    constructor() {
        super();
        /** @type {Props | undefined} */
        this.props = undefined;
        // The code that the records below the input have.
        this._code = '';
        /** @type {ScannedRecord[]} */
        this._found = [];
        this._isBusy = false;
        this._hasFailed = false;
        this._isCameraOn = false;
        this._hasCameraFailed = false;
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    disconnectedCallback() {
        super.disconnectedCallback();
        this.#searches += 1;
    }

    get #dialog() {
        return /** @type {HTMLDialogElement} */ (this.querySelector('dialog'));
    }

    get #input() {
        return /** @type {HTMLInputElement} */ (this.querySelector('input'));
    }

    render() {
        if (!this.props) return nothing;
        const t = translator(this.props.labels);
        const camera = hasCamera() ? this.props.camera : null;
        return html`
            <button
                type="button"
                data-slot="button"
                class="inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-muted! focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                aria-label=${t('scan')}
                title=${t('scan')}
                aria-haspopup="dialog"
                @click=${this.#open}
            >
                ${icon(ScanBarcode)}
            </button>
            <dialog
                class="m-auto w-full max-w-[calc(100%-2rem)] flex-col gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground outline-1 outline-foreground/10 backdrop:window-scrim dark:backdrop:window-scrim-dark open:flex sm:max-w-md!"
                aria-labelledby="${this.#id}-title"
                closedby="any"
                @keydown=${(event) => event.stopPropagation()}
                @close=${this.#clear}
            >
                <h2 id="${this.#id}-title" class="text-base leading-none font-medium">${t('title')}</h2>
                <form class="contents" @submit=${this.#submit}>
                    <input
                        type="text"
                        class="halogen-input"
                        autocomplete="off"
                        autocapitalize="off"
                        spellcheck="false"
                        autofocus
                        enterkeyhint="search"
                        placeholder=${t('code')}
                        aria-label=${t('code')}
                        aria-describedby="${this.#id}-status"
                    />
                </form>
                ${
                    camera && this._isCameraOn
                        ? html`<barcodes-camera
                              class="block"
                              .labels=${camera}
                              .formats=${FORMATS}
                              @barcodes-read=${({ detail }) => this.#take(detail)}
                              @barcodes-stop=${this.#closeCamera}
                          ></barcodes-camera>`
                        : nothing
                }
                <p
                    id="${this.#id}-status"
                    role="status"
                    class="min-h-5 wrap-anywhere ${this._hasFailed || this._hasCameraFailed ? 'text-destructive' : 'text-muted-foreground'}"
                    aria-busy=${this._isBusy ? 'true' : nothing}
                >
                    ${this.#status(t)}
                </p>
                ${
                    this._found.length > 1
                        ? html`<ul class="-mx-2 flex max-h-[50dvh] flex-col overflow-y-auto">
                              ${this._found.map((record) => this.#row(record))}
                          </ul>`
                        : nothing
                }
                <div class="-mx-4 -mb-4 flex justify-end gap-2 rounded-b-xl border-t border-border bg-muted/50 p-4">
                    ${
                        camera && !this._isCameraOn
                            ? html`<button
                                  type="button"
                                  class="${BUTTON} ${OUTLINE}"
                                  data-camera
                                  @click=${this.#openCamera}
                              >
                                  ${camera.use}
                              </button>`
                            : nothing
                    }
                    <button type="button" class="${BUTTON} ${OUTLINE}" @click=${() => this.#dialog.close()}>
                        ${t('close')}
                    </button>
                </div>
            </dialog>
        `;
    }

    /** @param {import('./words.js').Translate} t */
    #status(t) {
        if (this._isBusy) return t('searching', { code: this._code });
        if (this._hasCameraFailed) return this.props.camera.failed;
        if (this._hasFailed) return t('failed');
        if (this._code === '') return '';
        return t(this._found.length === 0 ? 'none' : 'several', { code: this._code });
    }

    /** @param {ScannedRecord} record */
    #row({ title, label, url }) {
        return html`
            <li>
                <a
                    href=${url}
                    class="flex flex-col rounded-lg p-2 hover:bg-accent! focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
                    @click=${(event) => {
                        if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
                        event.preventDefault();
                        this.#visit(url);
                    }}
                >
                    <span class="truncate font-medium">${title}</span>
                    <span class="truncate text-xs text-muted-foreground">${label}</span>
                </a>
            </li>
        `;
    }

    #open() {
        this.#dialog.showModal();
        this.#input.focus();
    }

    // The button that opens it leaves the page, so the one that stops it takes the focus.
    async #openCamera() {
        const isLoaded = await loadCamera();
        if (!this.#dialog.open) return;
        this._isCameraOn = isLoaded;
        this._hasCameraFailed = !isLoaded;
        await this.updateComplete;
        const camera = /** @type {LitElement | null} */ (this.querySelector('barcodes-camera'));
        await camera?.updateComplete;
        /** @type {HTMLButtonElement | null | undefined} */ (camera?.querySelector('[data-stop]'))?.focus();
    }

    #take(code) {
        void this.#find(code);
        void this.#closeCamera();
    }

    // The button that opens it takes the focus, so the next code needs one press.
    async #closeCamera() {
        this._isCameraOn = false;
        await this.updateComplete;
        this.querySelector('[data-camera]')?.focus();
    }

    #clear() {
        this.#searches += 1;
        this.#input.value = '';
        this._code = '';
        this._found = [];
        this._isBusy = false;
        this._hasFailed = false;
        this._isCameraOn = false;
        this._hasCameraFailed = false;
    }

    #submit(event) {
        event.preventDefault();
        void this.#find(this.#input.value.trim());
    }

    async #find(code) {
        if (code === '') return;
        const search = ++this.#searches;
        // The next code starts from an empty input.
        this.#input.value = '';
        this._code = code;
        this._found = [];
        this._hasFailed = false;
        this._isBusy = true;
        this._isCameraOn = false;
        this._hasCameraFailed = false;
        /** @type {ScannedRecord[] | undefined} */
        const found = await requestJson({ method: 'post', url: this.props.url, data: { code } }).then(
            ({ records }) => records,
            () => undefined,
        );
        if (search !== this.#searches) return;
        if (found?.length === 1) {
            this.#visit(found[0].url);
            return;
        }
        this._found = found ?? [];
        this._hasFailed = found === undefined;
        this._isBusy = false;
    }

    #visit(url) {
        this.#dialog.close();
        this.dispatchEvent(new CustomEvent(HALOGEN_VISIT, { bubbles: true, detail: { url } }));
    }
}

customElements.define('barcodes-scan', BarcodesScan);
