import { html, LitElement, noChange, nothing } from 'lit';
import { live } from 'lit/directives/live.js';
import { BUTTON, dialog, OUTLINE, PRIMARY } from './parts.js';

/** @typedef {import('./media-list.js').Crop} Crop */

const CORNERS = {
    nw: 'left-0 top-0 cursor-nwse-resize',
    ne: 'left-full top-0 cursor-nesw-resize',
    se: 'left-full top-full cursor-nwse-resize',
    sw: 'left-0 top-full cursor-nesw-resize',
};

const clamp = (value, min, max) => Math.min(Math.max(value, min), max);

/**
 * @param {Crop} crop
 * @returns {Crop}
 */
function fit({ x, y, width, height }, size) {
    const left = clamp(Math.round(x), 0, size.width - 1);
    const top = clamp(Math.round(y), 0, size.height - 1);
    return {
        x: left,
        y: top,
        width: clamp(Math.round(width), 1, size.width - left),
        height: clamp(Math.round(height), 1, size.height - top),
    };
}

/**
 * @param {Crop} crop
 * @returns {Crop}
 */
function moved({ x, y, width, height }, dx, dy, size) {
    return {
        x: clamp(Math.round(x + dx), 0, size.width - width),
        y: clamp(Math.round(y + dy), 0, size.height - height),
        width,
        height,
    };
}

/**
 * The corner across from the one dragged stays where it is.
 * @param {Crop} crop
 * @returns {Crop}
 */
function resized({ x, y, width, height }, corner, dx, dy, size) {
    let [left, top, right, bottom] = [x, y, x + width, y + height];
    if (corner.includes('w')) left = clamp(Math.round(left + dx), 0, right - 1);
    if (corner.includes('e')) right = clamp(Math.round(right + dx), left + 1, size.width);
    if (corner.includes('n')) top = clamp(Math.round(top + dy), 0, bottom - 1);
    if (corner.includes('s')) bottom = clamp(Math.round(bottom + dy), top + 1, size.height);
    return { x: left, y: top, width: right - left, height: bottom - top };
}

/**
 * The image editor: a selection over the image, moved and sized by its corners with a pointer, or set in pixels of the
 * original with the keyboard. It never touches the file. It says `crop` with the media's crop, or without one, and
 * `close` once it is closed.
 */
class CropEditor extends LitElement {
    static properties = {
        dialogId: { attribute: false },
        name: { attribute: false },
        source: { attribute: false },
        crop: { attribute: false },
        t: { attribute: false },
        _crop: { state: true },
        _size: { state: true },
        _hasFailed: { state: true },
        _typed: { state: true },
    };

    /** @type {{ corner?: string, x: number, y: number, crop: Crop, scale: number } | undefined} */
    #drag;

    constructor() {
        super();
        this.dialogId = '';
        this.name = '';
        this.source = '';
        /** @type {Crop | undefined} */
        this.crop = undefined;
        /** @type {import('./words.js').Translate} */
        this.t = (key) => key;
        /** @type {Crop | undefined} */
        this._crop = undefined;
        // The original's, once it loads.
        /** @type {{ width: number, height: number } | undefined} */
        this._size = undefined;
        this._hasFailed = false;
        // The side that the user types.
        /** @type {string | undefined} */
        this._typed = undefined;
        // The dialog stops what bubbles.
        this.addEventListener('keydown', this.#undoDrag, { capture: true });
    }

    createRenderRoot() {
        return this;
    }

    firstUpdated() {
        this.querySelector('dialog')?.showModal();
    }

    render() {
        const { dialogId, t, _size: size } = this;
        return dialog({
            id: dialogId,
            title: t('crop', { name: this.name }),
            description: t('cropHelp'),
            close: t('close'),
            size: 'sm:max-w-2xl!',
            focused: true,
            onEnter: () => this.#apply(),
            onClose: () => this.dispatchEvent(new Event('close')),
            content: html`
                <div
                    class="relative mx-auto w-fit max-w-full touch-none select-none"
                    @pointerdown=${this.#grab}
                    @pointermove=${this.#pull}
                    @pointerup=${this.#release}
                    @pointercancel=${this.#release}
                >
                    <img
                        class="block max-h-[55dvh] max-w-full rounded-md bg-muted"
                        alt=""
                        draggable="false"
                        src=${this.source}
                        @load=${this.#load}
                        @error=${() => (this._hasFailed = true)}
                    />
                    ${this._crop && size ? this.#selection(this._crop, size) : nothing}
                </div>
                ${size
                    ? nothing
                    : html`<p class="text-xs text-muted-foreground" role="status">
                          ${t(this._hasFailed ? 'cropFailed' : 'cropLoading')}
                      </p>`}
                <div class="grid gap-2 max-sm:grid-cols-2 sm:grid-cols-4">
                    ${this.#side('x', 'cropLeft', 0, size && size.width - 1)}
                    ${this.#side('y', 'cropTop', 0, size && size.height - 1)}
                    ${this.#side('width', 'cropWidth', 1, size && size.width - this._crop.x)}
                    ${this.#side('height', 'cropHeight', 1, size && size.height - this._crop.y)}
                </div>
            `,
            footer: html`
                ${this.crop
                    ? html`<button type="button" class="${BUTTON} ${OUTLINE}" @click=${() => this.#finish(undefined)}>
                          ${t('cropRemove')}
                      </button>`
                    : nothing}
                <button type="button" class="${BUTTON} ${OUTLINE} ms-auto" @click=${this.#close}>
                    ${t('cropCancel')}
                </button>
                <button type="button" class="${BUTTON} ${PRIMARY}" ?disabled=${!size} @click=${this.#apply}>
                    ${t('cropApply')}
                </button>
            `,
        });
    }

    // The shade ends at the image's edge, which the corners reach over.
    /** @param {Crop} crop */
    #selection({ x, y, width, height }, size) {
        const place = [
            `left: ${(x / size.width) * 100}%`,
            `top: ${(y / size.height) * 100}%`,
            `width: ${(width / size.width) * 100}%`,
            `height: ${(height / size.height) * 100}%`,
        ].join('; ');
        return html`
            <div
                class="pointer-events-none absolute inset-0 overflow-hidden rounded-md"
            >
                <div class="absolute crop-scrim" style=${place}></div>
            </div>
            <div
                class="absolute cursor-move outline-2 outline-background"
                data-corner=""
                style=${place}
            >
                ${Object.entries(CORNERS).map(
                    ([corner, at]) =>
                        html`<span
                            class="absolute size-4 -translate-1/2 rounded-full border-2 border-background bg-primary pointer-coarse:size-6 ${at}"
                            data-corner=${corner}
                        ></span>`,
                )}
            </div>
        `;
    }

    // Leaves the input that the user types in as it is until it changes, so that clearing it to type another number
    // doesn't put the last one back.
    #side(side, label, min, max) {
        return html`
            <label class="flex flex-col gap-1 text-xs text-muted-foreground">
                ${this.t(label)}
                <input
                    type="number"
                    inputmode="numeric"
                    step="1"
                    class="halogen-input text-foreground tabular-nums"
                    min=${min}
                    max=${max ?? nothing}
                    ?disabled=${!this._size}
                    .value=${side === this._typed ? noChange : live(String(this._crop?.[side] ?? ''))}
                    @input=${(event) => this.#type(side, event.target.valueAsNumber)}
                    @change=${() => (this._typed = undefined)}
                />
            </label>
        `;
    }

    #load({ target }) {
        const { naturalWidth: width, naturalHeight: height } = target;
        if (!width || !height) {
            this._hasFailed = true;
            return;
        }
        this._size = { width, height };
        this._crop = fit(this.crop ?? { x: 0, y: 0, width, height }, this._size);
    }

    #close() {
        this.querySelector('dialog')?.close();
    }

    #finish(crop) {
        this.dispatchEvent(new CustomEvent('crop', { detail: crop }));
        this.#close();
    }

    #apply() {
        const { _crop: crop, _size: size } = this;
        if (!crop || !size) return;
        this.#finish(crop.width === size.width && crop.height === size.height ? undefined : crop);
    }

    #type(side, value) {
        this._typed = side;
        if (Number.isFinite(value)) this._crop = fit({ ...this._crop, [side]: value }, this._size);
    }

    /** @param {PointerEvent} event */
    #grab(event) {
        const target = /** @type {HTMLElement} */ (event.target);
        const { corner } = target.dataset;
        if (corner === undefined || event.button !== 0) return;
        event.preventDefault();
        target.setPointerCapture(event.pointerId);
        const shown = this.querySelector('img').getBoundingClientRect().width;
        this.#drag = {
            corner,
            x: event.clientX,
            y: event.clientY,
            crop: this._crop,
            scale: this._size.width / shown,
        };
    }

    /** @param {PointerEvent} event */
    #pull(event) {
        if (!this.#drag) return;
        const { corner, x, y, crop, scale } = this.#drag;
        const [dx, dy] = [(event.clientX - x) * scale, (event.clientY - y) * scale];
        this._crop = corner ? resized(crop, corner, dx, dy, this._size) : moved(crop, dx, dy, this._size);
    }

    #release() {
        this.#drag = undefined;
    }

    // Escape takes back a drag, and closes the dialog only without one.
    /** @param {KeyboardEvent} event */
    #undoDrag(event) {
        if (event.key !== 'Escape' || !this.#drag) return;
        event.preventDefault();
        this._crop = this.#drag.crop;
        this.#release();
    }
}

customElements.define('media-library-crop', CropEditor);
