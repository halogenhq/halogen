// The image editor of `MediaUpload`, which the field loads the first time it opens: a selection over the image, moved
// and sized by its corners with a pointer, or set in pixels of the original with the keyboard, which it gives back as
// the media's crop. It never touches the file.

/**
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaCrop} Crop
 * @typedef {{ id: string, title: string, source: string, crop?: Crop | null, translate: (key: string) => string, onApply: (crop: Crop | undefined) => void, onCancel: () => void }} Options
 */

const CORNERS = {
    nw: 'left-0 top-0 cursor-nwse-resize',
    ne: 'left-full top-0 cursor-nesw-resize',
    se: 'left-full top-full cursor-nwse-resize',
    sw: 'left-0 top-full cursor-nesw-resize',
};

const FIELDS = [
    ['x', 'cropLeft', '0'],
    ['y', 'cropTop', '0'],
    ['width', 'cropWidth', '1'],
    ['height', 'cropHeight', '1'],
];

const BUTTON =
    'inline-flex not-pointer-coarse:h-7 pointer-coarse:h-11 items-center justify-center gap-2 rounded-md px-3 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50';

const OUTLINE = 'border border-input bg-background hover:bg-accent';

const PRIMARY = 'bg-primary text-primary-foreground hover:bg-primary/80';

const clamp = (value, min, max) => Math.min(Math.max(value, min), max);

export class CropEditor {
    /** @type {HTMLDivElement} */
    element;
    #translate;
    #onApply;
    #image = document.createElement('img');
    #frame = document.createElement('div');
    #selection = document.createElement('div');
    #status = document.createElement('p');
    #apply;
    /** @type {Record<string, HTMLInputElement>} */
    #inputs = {};
    /** @type {{ width: number, height: number } | undefined} */
    #size;
    /** @type {Crop | undefined} */
    #crop;
    /** @type {{ corner?: string, x: number, y: number, crop: Crop, scale: number } | undefined} */
    #drag;

    /** @param {Options} options */
    constructor({ id, title, source, crop, translate, onApply, onCancel }) {
        this.#translate = translate;
        this.#onApply = onApply;
        this.#crop = crop ?? undefined;

        const editor = (this.element = document.createElement('div'));
        editor.id = id;
        editor.tabIndex = -1;
        editor.className =
            'flex flex-col gap-3 rounded-lg border border-border bg-card p-3 text-card-foreground focus-visible:outline-2 focus-visible:outline-ring';
        editor.setAttribute('role', 'group');
        editor.setAttribute('aria-labelledby', `${id}-title`);
        editor.setAttribute('aria-describedby', `${id}-help`);
        editor.append(this.#text('p', 'text-sm font-medium', title, `${id}-title`));
        editor.append(this.#text('p', 'text-xs text-muted-foreground', translate('cropHelp'), `${id}-help`));

        this.#frame.className =
            'relative mx-auto w-fit max-w-full touch-none overflow-hidden rounded-md bg-muted select-none';
        this.#image.className = 'block max-h-[55dvh] max-w-full';
        this.#image.alt = '';
        this.#image.draggable = false;
        this.#selection.className = 'absolute cursor-move crop-scrim outline-2 outline-background';
        this.#selection.hidden = true;
        for (const [corner, place] of Object.entries(CORNERS)) {
            const handle = this.#selection.appendChild(document.createElement('span'));
            handle.className = `absolute size-4 -translate-1/2 rounded-full border-2 border-background bg-primary pointer-coarse:size-6 ${place}`;
            handle.dataset.corner = corner;
        }
        this.#frame.append(this.#image, this.#selection);
        this.#frame.addEventListener('pointerdown', (event) => this.#start(event));
        this.#frame.addEventListener('pointermove', (event) => this.#move(event));
        this.#frame.addEventListener('pointerup', () => (this.#drag = undefined));
        this.#frame.addEventListener('pointercancel', () => (this.#drag = undefined));
        editor.append(this.#frame);

        this.#status.className = 'text-xs text-muted-foreground';
        this.#status.setAttribute('role', 'status');
        this.#status.textContent = translate('cropLoading');
        editor.append(this.#status);

        const fields = editor.appendChild(document.createElement('div'));
        fields.className = 'grid grid-cols-2 gap-2 sm:grid-cols-4';
        for (const [side, key, min] of FIELDS) {
            const field = fields.appendChild(document.createElement('label'));
            field.className = 'flex flex-col gap-1 text-xs text-muted-foreground';
            field.append(translate(key));
            const input = (this.#inputs[side] = field.appendChild(document.createElement('input')));
            input.type = 'number';
            input.inputMode = 'numeric';
            input.min = min;
            input.step = '1';
            input.disabled = true;
            input.className =
                'not-pointer-coarse:h-7 pointer-coarse:h-11 w-full rounded-md border border-input bg-background px-2 text-sm text-foreground tabular-nums focus-visible:border-ring focus-visible:outline-2 focus-visible:outline-ring/50 disabled:opacity-50';
            input.addEventListener('input', () => this.#type(input));
            input.addEventListener('change', () => this.#render());
        }

        const buttons = editor.appendChild(document.createElement('div'));
        buttons.className = 'flex flex-wrap justify-end gap-2';
        buttons.append(this.#button(translate('cropCancel'), OUTLINE, onCancel));
        if (crop) buttons.append(this.#button(translate('cropRemove'), OUTLINE, () => onApply(undefined)));
        this.#apply = buttons.appendChild(this.#button(translate('cropApply'), PRIMARY, () => this.#done()));
        this.#apply.disabled = true;

        editor.addEventListener('keydown', (event) => {
            if (event.key === 'Escape') {
                // Within a modal's form, the modal would close on the same key.
                event.preventDefault();
                event.stopPropagation();
                onCancel();
            } else if (event.key === 'Enter' && event.target instanceof HTMLInputElement) {
                // An input's Enter submits the panel's form around the field.
                event.preventDefault();
                this.#done();
            }
        });

        this.#image.addEventListener('load', () => this.#loaded());
        this.#image.addEventListener('error', () => (this.#status.textContent = translate('cropFailed')));
        this.#image.src = source;
    }

    focus() {
        this.element.focus();
    }

    #loaded() {
        const { naturalWidth: width, naturalHeight: height } = this.#image;
        if (!width || !height) {
            this.#status.textContent = this.#translate('cropFailed');
            return;
        }
        this.#size = { width, height };
        this.#crop = this.#fit(this.#crop ?? { x: 0, y: 0, width, height });
        this.#status.textContent = '';
        this.#status.hidden = true;
        this.#selection.hidden = false;
        this.#apply.disabled = false;
        for (const input of Object.values(this.#inputs)) input.disabled = false;
        this.#render();
    }

    #done() {
        const size = this.#size;
        const crop = this.#crop;
        if (!size || !crop) return;
        const whole = crop.x === 0 && crop.y === 0 && crop.width === size.width && crop.height === size.height;
        this.#onApply(whole ? undefined : crop);
    }

    /** @param {Crop} crop */
    #fit({ x, y, width, height }) {
        const size = this.#size;
        const left = clamp(Math.round(x), 0, size.width - 1);
        const top = clamp(Math.round(y), 0, size.height - 1);
        return {
            x: left,
            y: top,
            width: clamp(Math.round(width), 1, size.width - left),
            height: clamp(Math.round(height), 1, size.height - top),
        };
    }

    // Leaves the input that the user types in as it is until it changes, so that clearing it to type another number
    // doesn't put the last one back.
    /** @param {HTMLInputElement} typed */
    #type(typed) {
        if (!this.#crop) return;
        const next = { ...this.#crop };
        for (const [side] of FIELDS) {
            const number = this.#inputs[side].valueAsNumber;
            if (Number.isFinite(number)) next[side] = number;
        }
        this.#crop = this.#fit(next);
        this.#render(typed);
    }

    /** @param {PointerEvent} event */
    #start(event) {
        const target = /** @type {HTMLElement} */ (event.target);
        const corner = target.closest('[data-corner]');
        const size = this.#size;
        if (!size || !this.#crop || event.button !== 0 || (!corner && target !== this.#selection)) return;
        event.preventDefault();
        target.setPointerCapture?.(event.pointerId);
        const shown = this.#image.getBoundingClientRect().width;
        this.#drag = {
            corner: corner?.getAttribute('data-corner') ?? undefined,
            x: event.clientX,
            y: event.clientY,
            crop: this.#crop,
            scale: shown > 0 ? size.width / shown : 1,
        };
    }

    /** @param {PointerEvent} event */
    #move(event) {
        const drag = this.#drag;
        const size = this.#size;
        if (!drag || !size) return;
        const dx = (event.clientX - drag.x) * drag.scale;
        const dy = (event.clientY - drag.y) * drag.scale;
        const { x, y, width, height } = drag.crop;
        const corner = drag.corner ?? '';
        if (!corner) {
            this.#crop = {
                x: clamp(Math.round(x + dx), 0, size.width - width),
                y: clamp(Math.round(y + dy), 0, size.height - height),
                width,
                height,
            };
        } else {
            // The corner across from the one dragged stays where it is.
            let left = x;
            let top = y;
            let right = x + width;
            let bottom = y + height;
            if (corner.includes('w')) left = clamp(Math.round(x + dx), 0, right - 1);
            if (corner.includes('e')) right = clamp(Math.round(right + dx), left + 1, size.width);
            if (corner.includes('n')) top = clamp(Math.round(y + dy), 0, bottom - 1);
            if (corner.includes('s')) bottom = clamp(Math.round(bottom + dy), top + 1, size.height);
            this.#crop = { x: left, y: top, width: right - left, height: bottom - top };
        }
        this.#render();
    }

    /** @param {HTMLInputElement} [typed] */
    #render(typed) {
        const size = this.#size;
        const crop = this.#crop;
        if (!size || !crop) return;
        const style = this.#selection.style;
        style.left = `${(crop.x / size.width) * 100}%`;
        style.top = `${(crop.y / size.height) * 100}%`;
        style.width = `${(crop.width / size.width) * 100}%`;
        style.height = `${(crop.height / size.height) * 100}%`;
        const inputs = this.#inputs;
        inputs.x.max = String(size.width - 1);
        inputs.y.max = String(size.height - 1);
        inputs.width.max = String(size.width - crop.x);
        inputs.height.max = String(size.height - crop.y);
        for (const [side] of FIELDS) {
            if (inputs[side] !== typed) inputs[side].value = String(crop[side]);
        }
    }

    #text(tag, className, text, id) {
        const element = document.createElement(tag);
        element.className = className;
        element.textContent = text;
        if (id) element.id = id;
        return element;
    }

    #button(text, className, onClick) {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = `${BUTTON} ${className}`;
        button.textContent = text;
        button.addEventListener('click', onClick);
        return button;
    }
}
