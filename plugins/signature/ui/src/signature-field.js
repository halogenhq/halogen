import { errorMessage, fieldErrors, HALOGEN_CHANGE } from '@halogenhq/core';
import { html, LitElement, nothing } from 'lit';
import { live } from 'lit/directives/live.js';
import { Drawing } from './drawing.js';
import { PAPER, signed } from './paper.js';
import { translator } from './words.js';

// The panel's utilities win over a plugin's, so a state that changes what one of them sets needs `!`.
const BUTTON =
    'inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center rounded-lg px-2.5 font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50';
// A field with an error turns its text red, but not its buttons or the statement.
const OUTLINE = `${BUTTON} text-foreground border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!`;
const SECONDARY = `${BUTTON} bg-secondary text-secondary-foreground hover:bg-secondary/80!`;

// The pictures that the page has uploaded, by their tokens, for an element that leaves the page and comes back.
const pictures = new Map();

/**
 * The `SignaturePad` field: the signer's name, and a box to sign in. Accepting uploads the picture, and the value then
 * holds its token. A saved signature shows as it is. The panel draws the field's label, helper text and error around it,
 * and its label names the signer's input.
 * @typedef {import('../resources/js/halogen/signature-pad.schema').SignaturePadProps} Props
 * @typedef {import('../resources/js/halogen/signature-pad.schema').SignaturePadValue} Value
 * @typedef {import('@halogenhq/core').HalogenFieldElement<Props, Value>} Field
 */
class SignatureField extends LitElement {
    static properties = {
        props: { attribute: false },
        upload: { attribute: false },
        controlId: { attribute: false },
        describedBy: { attribute: false },
        error: { attribute: false },
        disabled: { attribute: false },
        _name: { state: true },
        _removed: { state: true },
        _isUploading: { state: true },
        _status: { state: true },
    };

    /** @type {any} */
    #value = null;
    // The value as the field last sent or received it, which tells its own value coming back from the form apart from
    // another, such as a reset's.
    #known = 'null';
    /** @type {Drawing | undefined} */
    #drawing;
    /** @type {AbortController | undefined} */
    #sending;

    constructor() {
        super();
        /** @type {Props | undefined} */
        this.props = undefined;
        /** @type {Field['upload'] | undefined} */
        this.upload = undefined;
        this.controlId = '';
        /** @type {Field['describedBy']} */
        this.describedBy = undefined;
        /** @type {Field['error']} */
        this.error = undefined;
        this.disabled = false;
        // The signer's name before the signature is accepted.
        this._name = '';
        // The saved signature that the user takes off the record.
        this._removed = undefined;
        this._isUploading = false;
        this._status = '';
    }

    set value(value) {
        // A server may send an unsigned record's value as an empty list.
        const next = value && !Array.isArray(value) ? value : null;
        const json = JSON.stringify(next);
        if (json === this.#known) return;
        this.#known = json;
        this.#value = next;
        this.#sending?.abort();
        this.#drawing?.clear();
        this._name = next && next.id === undefined ? next.signer : '';
        this._removed = undefined;
        this._status = '';
        this.requestUpdate();
    }

    get value() {
        return this.#value;
    }

    get t() {
        return translator(this.props?.labels ?? {});
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    updated() {
        const canvas = this.querySelector('canvas');
        if (canvas === (this.#drawing?.canvas ?? null)) return;
        this.#drawing?.release();
        this.#drawing = canvas ? new Drawing(canvas, () => this.#draft('')) : undefined;
    }

    disconnectedCallback() {
        super.disconnectedCallback();
        this.#sending?.abort();
    }

    render() {
        const { props, disabled, t } = this;
        if (!props) return nothing;
        const signature = this.#value;
        const isSaved = signature?.id !== undefined;
        const isOpen = !isSaved && !signature?.upload && !disabled;
        const statement = isSaved ? '' : props.statement;
        const statementId = statement && this.controlId ? `${this.controlId}-statement` : undefined;
        const describedBy = [this.describedBy, statementId].filter(Boolean).join(' ');
        return html`
            <div class="@container flex flex-col items-start gap-3 text-sm">
                <input
                    type="text"
                    id=${this.controlId || nothing}
                    class="halogen-input max-w-120"
                    autocomplete="off"
                    maxlength="255"
                    placeholder=${t('signer')}
                    aria-describedby=${describedBy || nothing}
                    aria-invalid=${this.error ? 'true' : nothing}
                    .value=${live(isOpen ? this._name : (signature?.signer ?? ''))}
                    ?readonly=${!isOpen || this._isUploading}
                    ?disabled=${disabled}
                    @input=${this.#typeName}
                />
                ${statement ? html`<p id=${statementId ?? nothing} class="text-foreground">${statement}</p>` : nothing}
                ${isSaved ? this.#saved(signature) : isOpen ? this.#box() : this.#accepted(signature)}
                <p class="text-muted-foreground empty:sr-only" role="status">${this._status}</p>
            </div>
        `;
    }

    #saved(signature) {
        const { props, t } = this;
        return html`
            ${signed({ signature, props, t })}
            ${
                signature.clearable && !this.disabled
                    ? html`<button type="button" class=${OUTLINE} data-action="remove" @click=${this.#remove}>
                          ${t('remove')}
                      </button>`
                    : nothing
            }
        `;
    }

    #accepted(signature) {
        const { t } = this;
        if (!signature?.upload) return html`<p class="text-muted-foreground">${t('none')}</p>`;
        const picture = pictures.get(signature.upload);
        return html`
            ${
                picture
                    ? html`<img
                          class="${PAPER} object-contain"
                          alt=${t('picture', { name: signature.signer })}
                          src=${picture}
                      />`
                    : nothing
            }
            ${
                this.disabled
                    ? nothing
                    : html`<button type="button" class=${OUTLINE} data-action="again" @click=${this.#signAgain}>
                          ${t('signAgain')}
                      </button>`
            }
        `;
    }

    #box() {
        const { t } = this;
        return html`
            <div class="flex w-full flex-col items-start gap-3" ?inert=${this._isUploading}>
                <div
                    class="${PAPER} overflow-hidden data-invalid:border-destructive!"
                    ?data-invalid=${Boolean(this.error)}
                >
                    <canvas class="block size-full cursor-crosshair" role="img" aria-label=${t('canvas')}></canvas>
                </div>
                <div class="flex flex-wrap items-center gap-2 @max-md:w-full">
                    <button type="button" class=${OUTLINE} data-action="undo" @click=${this.#undo}>${t('undo')}</button>
                    <button type="button" class=${OUTLINE} data-action="clear" @click=${this.#clear}>
                        ${t('clear')}
                    </button>
                    <button type="button" class=${OUTLINE} data-action="name" @click=${this.#useName}>
                        ${t('useName')}
                    </button>
                    <button
                        type="button"
                        class="${SECONDARY} @max-md:w-full"
                        data-action="accept"
                        @click=${this.#accept}
                    >
                        ${t('accept')}
                    </button>
                    ${
                        this._removed
                            ? html`<button type="button" class=${OUTLINE} data-action="keep" @click=${this.#keep}>
                                  ${t('keep')}
                              </button>`
                            : nothing
                    }
                </div>
            </div>
        `;
    }

    #change(value) {
        this.#value = value;
        this.#known = JSON.stringify(value);
        this.requestUpdate();
        this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail: value, bubbles: true }));
    }

    // A signature that nobody accepted is a value too, which the server refuses, so that no save drops it in silence.
    #draft(status) {
        this._status = status;
        const isBlank = this._name.trim() === '' && (this.#drawing?.isEmpty ?? true);
        const value = isBlank ? null : { signer: this._name };
        if (JSON.stringify(value) !== this.#known) this.#change(value);
    }

    #typeName(event) {
        this._name = event.target.value;
        if (this.#drawing?.isTyped) this.#drawing.type(this._name);
        this.#draft('');
    }

    #undo() {
        if (!this.#drawing || this.#drawing.isEmpty) return;
        if (this.#drawing.isTyped) this.#drawing.clear();
        else this.#drawing.undo();
        this.#draft(this.t(this.#drawing.isEmpty ? 'cleared' : 'undone'));
    }

    #clear() {
        this.#drawing?.clear();
        this.#draft(this.t('cleared'));
    }

    #useName() {
        if (this._name.trim() === '') return this.#ask('needName');
        this.#drawing?.type(this._name);
        this.#draft(this.t('nameUsed'));
    }

    async #accept() {
        const drawing = this.#drawing;
        const signer = this._name.trim().normalize('NFC');
        if (signer === '') return this.#ask('needName');
        if (!drawing || drawing.isEmpty) {
            this._status = this.t('needSignature');
            return;
        }
        const method = drawing.isTyped ? 'typed' : 'drawn';
        const sending = (this.#sending = new AbortController());
        this._isUploading = true;
        this._status = this.t('uploading');
        let picture, token;
        try {
            if (!this.upload) throw new Error();
            picture = await drawing.picture();
            token = await this.upload(new File([picture], 'signature.png', { type: 'image/png' }), {
                signal: sending.signal,
            });
        } catch (failure) {
            this._isUploading = false;
            this._status = sending.signal.aborted ? '' : this.#reason(failure);
            if (!sending.signal.aborted) await this.#focus('accept');
            return;
        }
        this._isUploading = false;
        if (sending.signal.aborted) return;
        pictures.set(token, URL.createObjectURL(picture));
        this.#change({ signer, method, upload: token });
        this._status = this.t('accepted');
        await this.#focus('again');
    }

    #reason(failure) {
        return (
            fieldErrors(failure)?.file ??
            errorMessage(failure) ??
            (failure instanceof Error && failure.message ? failure.message : this.t('failed'))
        );
    }

    async #signAgain() {
        const { upload, signer } = this.#value;
        URL.revokeObjectURL(pictures.get(upload));
        pictures.delete(upload);
        this._name = signer;
        this.#change({ signer });
        this._status = '';
        await this.updateComplete;
        this.querySelector('input')?.focus();
    }

    async #remove() {
        this._removed = this.#value;
        this._name = '';
        this.#change(null);
        this._status = this.t('removed');
        await this.updateComplete;
        this.querySelector('input')?.focus();
    }

    async #keep() {
        const signature = this._removed;
        this._removed = undefined;
        this._name = '';
        this.#change(signature);
        this._status = '';
        await this.#focus('remove');
    }

    #ask(key) {
        this._status = this.t(key);
        this.querySelector('input')?.focus();
    }

    // The button that the user pressed is gone, or was off.
    async #focus(action) {
        await this.updateComplete;
        /** @type {HTMLButtonElement | null} */
        const button = this.querySelector(`[data-action=${action}]`);
        button?.focus();
    }
}

customElements.define('signature-field', SignatureField);
