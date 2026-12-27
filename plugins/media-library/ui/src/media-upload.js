import { errorMessage, fieldErrors, HALOGEN_CHANGE } from '@halogenhq/core';
import { icon } from './icons.js';
import { BUTTON, OUTLINE } from './styles.js';

// The `MediaUpload` field's component, a custom element that every renderer hosts: a media collection of the record, in
// its order, which the user uploads to, copies existing files to, reorders, renames, crops and empties. The panel draws
// the field's label, helper text and error around it, and its file picker is the control that the label names.

/**
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaUploadProps} Props
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaUploadValue} Value
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaUploadKept} Kept
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaCrop} Crop
 * @typedef {import('@halogenhq/core').HalogenFieldElement<Props, Value>} Field
 * @typedef {import('@halogenhq/core').SelectOption} SelectOption
 * @typedef {{ name: string, label: string, crop?: Crop, source?: Kept, file?: File, token?: string, existing?: string, option?: SelectOption, progress?: number, error?: string, controller?: AbortController, preview?: string, broken?: boolean, parts?: Parts }} Entry
 * @typedef {{ item: HTMLLIElement, grip: HTMLSpanElement, preview: HTMLSpanElement, name: HTMLInputElement, size: HTMLSpanElement, cropped: HTMLSpanElement, progress: HTMLProgressElement, error: HTMLParagraphElement, up: HTMLButtonElement, down: HTMLButtonElement, crop: HTMLButtonElement, remove: HTMLButtonElement }} Parts
 */

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte'];

const ICON_BUTTON =
    'inline-flex not-pointer-coarse:size-7 pointer-coarse:size-11 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-accent-foreground focus-visible:outline-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50';

// In 1,024s, as the field's `maxSize` counts.
function formatSize(bytes) {
    let unit = 0;
    let amount = bytes;
    while (amount >= 1024 && unit < UNITS.length - 1) {
        amount /= 1024;
        unit += 1;
    }
    return new Intl.NumberFormat(document.documentElement.lang || undefined, {
        style: 'unit',
        unit: UNITS[unit],
        unitDisplay: 'short',
        maximumFractionDigits: unit < 2 ? 0 : 1,
    }).format(amount);
}

function pluralForm(count, forms) {
    if (typeof count !== 'number' || forms === 1) return 0;
    const rules = new Intl.PluralRules(document.documentElement.lang || undefined);
    const categories = rules.resolvedOptions().pluralCategories;
    const order = ['zero', 'one', 'two', 'few', 'many', 'other'].filter((category) => categories.includes(category));
    return Math.min(order.indexOf(rules.select(count)), forms - 1);
}

// A file whose type the browser doesn't know is left to the server, which reads its content.
function accepts(types, file) {
    if (types.length === 0 || file.type === '') return true;
    return types.some((type) => type === file.type || (type.endsWith('/*') && file.type.startsWith(type.slice(0, -1))));
}

// Spatie's name for a new media: the file's name without its extension. A dotfile's name is all stem.
function mediaName(fileName) {
    const dot = fileName.lastIndexOf('.');
    return dot > 0 ? fileName.slice(0, dot) : fileName;
}

function isImage(type) {
    return typeof type === 'string' && type.startsWith('image/') && type !== 'image/svg+xml';
}

class MediaUpload extends HTMLElement {
    /** @type {Props | undefined} */
    #props;
    /** @type {Entry[]} */
    #entries = [];
    // The value as the element last sent or received it, which tells its own value coming back from the form apart from
    // another, such as a reset's.
    /** @type {string | undefined} */
    #known;
    /** @type {Field['upload'] | undefined} */
    #upload;
    /** @type {Field['options'] | undefined} */
    #options;
    #controlId = '';
    /** @type {Field['describedBy']} */
    #describedBy;
    /** @type {Field['error']} */
    #error;
    #disabled = false;
    /** @type {Entry | undefined} */
    #dragged;
    /** @type {Entry | undefined} */
    #editing;
    /** @type {import('./existing-files.js').ExistingFiles | undefined} */
    #window;
    /** @type {HTMLDivElement | undefined} */
    #root;
    /** @type {HTMLInputElement} */
    #input;
    /** @type {HTMLParagraphElement} */
    #drop;
    /** @type {HTMLParagraphElement} */
    #hint;
    /** @type {HTMLButtonElement} */
    #choose;
    /** @type {HTMLUListElement} */
    #list;
    /** @type {HTMLDivElement} */
    #editor;
    /** @type {HTMLParagraphElement} */
    #status;

    /** @param {Props} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    /** @param {Value | null} value */
    set value(value) {
        const items = Array.isArray(value) ? value : [];
        const json = JSON.stringify(items);
        if (json !== this.#known) {
            this.#known = json;
            this.#adopt(items);
        }
        this.#render();
    }

    get value() {
        return this.#value();
    }

    /** @param {Field['upload']} upload */
    set upload(upload) {
        this.#upload = upload;
    }

    /** @param {Field['options']} options */
    set options(options) {
        this.#options = options;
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

    /** @param {boolean} disabled */
    set disabled(disabled) {
        this.#disabled = disabled;
        if (disabled) {
            this.#closeEditor(false);
            this.#window?.close();
        }
        this.#render();
    }

    connectedCallback() {
        if (!this.#root) this.#build();
        this.#render();
    }

    // A preview's URL holds its file in memory, so it lives while the element is in the page, and the next connection
    // makes another.
    disconnectedCallback() {
        this.#closeEditor(false);
        this.#window?.close();
        for (const entry of this.#entries) this.#forgetPreview(entry);
    }

    // A label with a form for each plural category of its language holds them apart by `|`, as Laravel's `trans_choice`.
    #t(key, replacements = {}) {
        const forms = (this.#props?.labels?.[key] ?? key).split('|');
        const text = forms[pluralForm(replacements.count, forms.length)];
        return text.replace(/:(\w+)/g, (match, name) => (name in replacements ? String(replacements[name]) : match));
    }

    #build() {
        const root = (this.#root = this.appendChild(document.createElement('div')));
        root.className = 'flex flex-col gap-2';

        const zone = root.appendChild(document.createElement('div'));
        zone.className =
            'relative flex flex-col items-center justify-center gap-1 rounded-lg border border-dashed border-input px-4 py-6 text-center text-sm text-muted-foreground transition-colors hover:border-ring has-focus-visible:border-ring has-focus-visible:outline-2 has-focus-visible:outline-ring/50 has-disabled:opacity-50 data-[dragging]:border-primary data-[dragging]:bg-primary/10';
        // The picker covers the drop zone, so that a click anywhere in it chooses files.
        const input = (this.#input = zone.appendChild(document.createElement('input')));
        input.type = 'file';
        input.className = 'absolute inset-0 size-full cursor-pointer opacity-0 disabled:cursor-not-allowed';
        input.addEventListener('change', () => {
            const files = [...(input.files ?? [])];
            input.value = '';
            this.#add(files);
        });
        zone.append(icon('upload', 'size-5'));
        this.#drop = zone.appendChild(document.createElement('p'));
        this.#hint = zone.appendChild(document.createElement('p'));
        this.#hint.className = 'text-xs';

        const choose = (this.#choose = root.appendChild(document.createElement('button')));
        choose.type = 'button';
        choose.className = `${BUTTON} ${OUTLINE} self-start`;
        choose.setAttribute('aria-haspopup', 'dialog');
        choose.append(icon('images'), document.createElement('span'));
        choose.addEventListener('click', () => void this.#open());

        this.#list = root.appendChild(document.createElement('ul'));
        this.#list.className = 'flex flex-col gap-2';
        this.#editor = root.appendChild(document.createElement('div'));
        this.#status = root.appendChild(document.createElement('p'));
        this.#status.className = 'sr-only';
        this.#status.setAttribute('role', 'status');

        root.addEventListener('dragover', (event) => {
            if (!this.#carriesFiles(event)) return;
            event.preventDefault();
            event.dataTransfer.dropEffect = this.#disabled ? 'none' : 'copy';
            zone.toggleAttribute('data-dragging', !this.#disabled);
        });
        root.addEventListener('dragleave', (event) => {
            if (!root.contains(/** @type {Node | null} */ (event.relatedTarget))) zone.removeAttribute('data-dragging');
        });
        root.addEventListener('drop', (event) => {
            if (!this.#carriesFiles(event)) return;
            event.preventDefault();
            zone.removeAttribute('data-dragging');
            this.#add([...(event.dataTransfer?.files ?? [])]);
        });
    }

    /** @param {DragEvent} event */
    #carriesFiles(event) {
        return !this.#dragged && [...(event.dataTransfer?.types ?? [])].includes('Files');
    }

    /** @param {Value} items */
    #adopt(items) {
        const kept = new Map(this.#entries.flatMap((entry) => (entry.source ? [[entry.source.uuid, entry]] : [])));
        const uploaded = new Map(this.#entries.flatMap((entry) => (entry.token ? [[entry.token, entry]] : [])));
        const existing = new Map(this.#entries.flatMap((entry) => (entry.existing ? [[entry.existing, entry]] : [])));
        const waiting = this.#entries.filter((entry) => !entry.source && !entry.token && !entry.existing);
        const entries = items.map((item) => {
            if ('uuid' in item) {
                const entry = kept.get(item.uuid) ?? { label: item.fileName ?? item.name, name: item.name };
                return Object.assign(entry, { source: item, name: item.name, crop: item.crop ?? undefined });
            }
            if ('existing' in item) {
                const entry = existing.get(item.existing) ?? { label: item.name, name: item.name };
                return Object.assign(entry, { existing: item.existing, name: item.name, crop: item.crop ?? undefined });
            }
            const entry = uploaded.get(item.upload) ?? { label: item.name, name: item.name };
            return Object.assign(entry, { token: item.upload, name: item.name, crop: item.crop ?? undefined });
        });
        for (const entry of this.#entries) {
            if (!entries.includes(entry) && !waiting.includes(entry)) this.#discard(entry);
        }
        this.#entries = [...entries, ...waiting];
    }

    /** @returns {Value} */
    #value() {
        return this.#entries.flatMap((entry) => {
            const crop = entry.crop ? { crop: entry.crop } : {};
            if (entry.source) {
                const kept = { ...entry.source, name: entry.name };
                delete kept.crop;
                return [{ ...kept, ...crop }];
            }
            if (entry.existing) return [{ existing: entry.existing, name: entry.name, ...crop }];
            return entry.token ? [{ upload: entry.token, name: entry.name, ...crop }] : [];
        });
    }

    #emit() {
        const value = this.#value();
        const json = JSON.stringify(value);
        if (json === this.#known) return;
        this.#known = json;
        this.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail: value, bubbles: true }));
    }

    #announce(key, replacements) {
        this.#status.textContent = this.#t(key, replacements);
    }

    /** @param {File[]} files */
    #add(files) {
        const props = this.#props;
        if (this.#disabled || !props) return;
        const single = props.maxFiles === 1;
        let room = this.#room();
        for (const file of single ? files.slice(0, 1) : files) {
            /** @type {Entry} */
            const entry = { file, label: file.name, name: mediaName(file.name), error: this.#refusal(file) };
            // A collection of one file takes the new file in place of the one it holds.
            if (!entry.error && single) {
                this.#empty();
                room = 1;
            }
            if (!entry.error && room <= 0) entry.error = this.#t('tooMany', { count: props.maxFiles });
            if (!entry.error) room -= 1;
            this.#entries.push(entry);
            if (!entry.error) void this.#send(entry);
        }
        this.#render();
        this.#emit();
    }

    // How many more media the collection holds.
    #room() {
        const most = this.#props?.maxFiles;
        return most ? most - this.#entries.filter((entry) => !entry.error).length : Infinity;
    }

    #empty() {
        for (const entry of this.#entries.filter((entry) => !entry.error)) this.#remove(entry, false);
    }

    async #open() {
        const { ExistingFiles } = await import('./existing-files.js');
        const search = this.#options?.search;
        if (this.#window || !this.isConnected || this.#disabled || !search) return;
        this.#window = new ExistingFiles({
            id: `${this.#controlId || 'media-library'}-files`,
            single: this.#props?.maxFiles === 1,
            room: this.#room(),
            // A copy of a file that the collection holds already has no use.
            held: new Set(this.#entries.flatMap((entry) => entry.existing ?? entry.source?.uuid ?? [])),
            search,
            translate: (key, replacements) => this.#t(key, replacements),
            onAdd: (options) => this.#copy(options),
            onClose: () => this.#closed(),
        });
        this.#window.open(/** @type {HTMLDivElement} */ (this.#root));
    }

    // The button that opened the window is off once the files that it added fill the collection.
    #closed() {
        this.#window = undefined;
        if (document.activeElement === document.body) this.#entries.at(-1)?.parts?.remove.focus();
    }

    /** @param {SelectOption[]} options */
    #copy(options) {
        if (this.#props?.maxFiles === 1) this.#empty();
        for (const option of options) {
            this.#entries.push({
                existing: option.value,
                option,
                label: option.label,
                name: option.label,
            });
        }
        this.#render();
        this.#emit();
        this.#status.textContent = options.map(({ label }) => this.#t('existingAdded', { name: label })).join(' ');
    }

    // A form that comes back, such as from the browser's history, holds the files that the user chose without their
    // previews.
    async #describe() {
        const unknown = this.#entries.filter((entry) => entry.existing && !entry.option);
        const labels = this.#options?.labels;
        if (unknown.length === 0 || !labels) return;
        for (const entry of unknown) entry.option = { value: String(entry.existing), label: entry.label };
        const found = await labels(unknown.map((entry) => String(entry.existing))).catch(() => []);
        for (const entry of unknown) entry.option = found.find(({ value }) => value === entry.existing) ?? entry.option;
        this.#render();
    }

    /** @param {File} file */
    #refusal(file) {
        const { acceptedFileTypes, maxSize } = /** @type {Props} */ (this.#props);
        if (!accepts(acceptedFileTypes ?? [], file)) return this.#t('wrongType');
        if (maxSize && file.size > maxSize * 1024) return this.#t('tooLarge', { size: formatSize(maxSize * 1024) });
        return undefined;
    }

    /** @param {Entry} entry */
    async #send(entry) {
        const controller = new AbortController();
        entry.controller = controller;
        entry.progress = 0;
        try {
            if (!this.#upload) throw new Error();
            entry.token = await this.#upload(/** @type {File} */ (entry.file), {
                signal: controller.signal,
                onProgress: (progress) => {
                    entry.progress = progress;
                    this.#render();
                },
            });
            if (this.#entries.includes(entry)) this.#announce('uploaded', { name: entry.name });
        } catch (failure) {
            if (controller.signal.aborted) return;
            // What `uploadError` reads, from the entry of core that the panel's import map shares, which `upload` isn't.
            entry.error =
                fieldErrors(failure)?.file ??
                errorMessage(failure) ??
                (failure instanceof Error && failure.message ? failure.message : this.#t('failed'));
        } finally {
            entry.controller = undefined;
        }
        if (!this.#entries.includes(entry)) return;
        this.#render();
        this.#emit();
    }

    /** @param {Entry} entry */
    #discard(entry) {
        entry.controller?.abort();
        this.#forgetPreview(entry);
        if (this.#editing === entry) this.#closeEditor(false);
    }

    /** @param {Entry} entry */
    #forgetPreview(entry) {
        if (entry.preview) URL.revokeObjectURL(entry.preview);
        entry.preview = undefined;
    }

    /** @param {Entry} entry */
    #remove(entry, announce = true) {
        const index = this.#entries.indexOf(entry);
        if (index === -1) return;
        this.#discard(entry);
        this.#entries.splice(index, 1);
        if (!announce) return;
        const next = this.#entries[index] ?? this.#entries[index - 1];
        this.#render();
        this.#emit();
        this.#announce('removed', { name: entry.name });
        (next?.parts?.remove ?? this.#input).focus();
    }

    /** @param {Entry} entry */
    #move(entry, to) {
        const from = this.#entries.indexOf(entry);
        if (from === -1 || from === to || to < 0 || to >= this.#entries.length) return;
        this.#entries.splice(from, 1);
        this.#entries.splice(to, 0, entry);
        this.#render();
        this.#emit();
        this.#announce('moved', { name: entry.name, position: to + 1, count: this.#entries.length });
    }

    // The button keeps the focus as its media moves, unless the media reaches the end it moves to.
    /** @param {Entry} entry */
    #step(entry, by) {
        this.#move(entry, this.#entries.indexOf(entry) + by);
        const parts = /** @type {Parts} */ (entry.parts);
        const pressed = by < 0 ? parts.up : parts.down;
        (pressed.disabled ? (by < 0 ? parts.down : parts.up) : pressed).focus();
    }

    /** @param {Entry} entry */
    #croppable(entry) {
        if (!this.#props?.editable || entry.error) return false;
        if (entry.file) return isImage(entry.file.type);
        return isImage(entry.source?.mimeType) && Boolean(entry.source?.original);
    }

    /** @param {Entry} entry */
    async #edit(entry) {
        if (this.#editing === entry) {
            this.#closeEditor(true);
            return;
        }
        const { CropEditor } = await import('./crop-editor.js');
        if (!this.isConnected || !this.#entries.includes(entry)) return;
        this.#closeEditor(false);
        this.#editing = entry;
        const editor = new CropEditor({
            id: this.#editorId(),
            title: this.#t('crop', { name: entry.name }),
            source: entry.file ? this.#objectUrl(entry) : /** @type {string} */ (entry.source?.original),
            crop: entry.crop,
            translate: (key) => this.#t(key),
            onApply: (crop) => {
                entry.crop = crop;
                this.#closeEditor(true);
                this.#emit();
            },
            onCancel: () => this.#closeEditor(true),
        });
        this.#editor.replaceChildren(editor.element);
        this.#render();
        editor.focus();
    }

    #closeEditor(focus) {
        const entry = this.#editing;
        if (!entry) return;
        this.#editing = undefined;
        this.#editor.replaceChildren();
        this.#render();
        if (focus) entry.parts?.crop.focus();
    }

    #editorId() {
        return `${this.#controlId || 'media-library'}-crop`;
    }

    /** @param {Entry} entry */
    #objectUrl(entry) {
        entry.preview ??= URL.createObjectURL(/** @type {File} */ (entry.file));
        return entry.preview;
    }

    /** @param {Entry} entry */
    #previewSource(entry) {
        if (!this.#props?.image || entry.broken) return undefined;
        if (entry.file) return isImage(entry.file.type) ? this.#objectUrl(entry) : undefined;
        return entry.source?.url ?? entry.option?.image ?? undefined;
    }

    #render() {
        const root = this.#root;
        const props = this.#props;
        if (!root || !props) return;
        const focused = document.activeElement;
        const active = focused instanceof HTMLElement && this.contains(focused) ? focused : null;

        const input = this.#input;
        input.id = this.#controlId;
        input.disabled = this.#disabled;
        input.multiple = props.maxFiles !== 1;
        input.accept = (props.acceptedFileTypes ?? []).join(',');
        if (this.#error) input.setAttribute('aria-invalid', 'true');
        else input.removeAttribute('aria-invalid');
        this.#drop.textContent = this.#t('drop');
        this.#hint.hidden = !props.maxSize;
        this.#hint.textContent = props.maxSize ? this.#t('maxSize', { size: formatSize(props.maxSize * 1024) }) : '';
        if (this.#controlId) this.#hint.id = `${this.#controlId}-limits`;
        else this.#hint.removeAttribute('id');
        const describedBy = [this.#describedBy, props.maxSize && this.#hint.id].filter(Boolean).join(' ');
        if (describedBy) input.setAttribute('aria-describedby', describedBy);
        else input.removeAttribute('aria-describedby');

        const choose = this.#choose;
        choose.hidden = !props.existing || !this.#options;
        choose.disabled = this.#disabled || (props.maxFiles !== 1 && this.#room() <= 0);
        /** @type {HTMLElement} */ (choose.lastChild).textContent = this.#t('existing');
        void this.#describe();

        const list = this.#list;
        this.#entries.forEach((entry, index) => {
            entry.parts ??= this.#parts(entry);
            this.#update(entry, index);
            const { item } = entry.parts;
            if (list.children[index] !== item) list.insertBefore(item, list.children[index] ?? null);
        });
        while (list.children.length > this.#entries.length) list.lastElementChild?.remove();
        list.hidden = this.#entries.length === 0;

        if (active && active.isConnected && document.activeElement !== active) active.focus();
    }

    /** @param {Entry} entry */
    #parts(entry) {
        const item = document.createElement('li');
        item.className =
            'flex flex-wrap items-center gap-2 rounded-lg border border-border bg-background p-2 data-[dragging]:opacity-50 data-[drop]:outline-2 data-[drop]:outline-primary data-[failed]:border-destructive';

        const grip = item.appendChild(document.createElement('span'));
        grip.className = 'flex cursor-grab text-muted-foreground';
        grip.setAttribute('aria-hidden', 'true');
        grip.append(icon('grip-vertical'));
        grip.addEventListener('pointerdown', () => (item.draggable = this.#movable(entry) && !this.#disabled));
        grip.addEventListener('pointerup', () => (item.draggable = false));

        const preview = item.appendChild(document.createElement('span'));
        preview.className =
            'flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-md bg-muted text-muted-foreground';

        const body = item.appendChild(document.createElement('div'));
        // At least ten rems for the name, so that on a phone the buttons go under it.
        body.className = 'flex min-w-0 grow basis-36 flex-col gap-1';
        const name = body.appendChild(document.createElement('input'));
        name.type = 'text';
        name.autocomplete = 'off';
        name.className =
            'h-7 w-full min-w-0 rounded-sm border border-transparent bg-transparent px-1.5 text-sm font-medium text-foreground hover:border-input focus-visible:border-ring focus-visible:outline-2 focus-visible:outline-ring/50 disabled:pointer-events-none';
        name.addEventListener('input', () => {
            entry.name = name.value;
            this.#render();
            this.#emit();
        });
        const meta = body.appendChild(document.createElement('p'));
        meta.className = 'flex flex-wrap items-center gap-x-2 px-1.5 text-xs text-muted-foreground';
        const size = meta.appendChild(document.createElement('span'));
        const cropped = meta.appendChild(document.createElement('span'));
        cropped.className = 'inline-flex items-center gap-1';
        cropped.append(icon('crop', 'size-3'), document.createElement('span'));
        const progress = body.appendChild(document.createElement('progress'));
        progress.className = 'mx-1.5 h-1.5 accent-primary';
        progress.max = 100;
        const error = body.appendChild(document.createElement('p'));
        error.className = 'px-1.5 text-xs text-destructive';
        error.setAttribute('role', 'alert');

        const actions = item.appendChild(document.createElement('div'));
        actions.className = 'ms-auto flex shrink-0 items-center';
        const button = (glyph, onClick) => {
            const element = actions.appendChild(document.createElement('button'));
            element.type = 'button';
            element.className = ICON_BUTTON;
            element.append(icon(glyph));
            element.addEventListener('click', onClick);
            return element;
        };
        const up = button('arrow-up', () => this.#step(entry, -1));
        const down = button('arrow-down', () => this.#step(entry, 1));
        const crop = button('crop', () => void this.#edit(entry));
        const remove = button('x', () => this.#remove(entry));

        item.addEventListener('dragstart', (event) => {
            if (!item.draggable || !event.dataTransfer) return;
            this.#dragged = entry;
            item.toggleAttribute('data-dragging', true);
            event.dataTransfer.effectAllowed = 'move';
            event.dataTransfer.setData('text/plain', entry.name);
        });
        item.addEventListener('dragover', (event) => {
            if (!this.#dragged || this.#dragged === entry || entry.error) return;
            event.preventDefault();
            if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
            item.toggleAttribute('data-drop', true);
        });
        item.addEventListener('dragleave', (event) => {
            if (!item.contains(/** @type {Node | null} */ (event.relatedTarget))) item.removeAttribute('data-drop');
        });
        item.addEventListener('drop', (event) => {
            const dragged = this.#dragged;
            if (!dragged) return;
            event.preventDefault();
            item.removeAttribute('data-drop');
            this.#move(dragged, this.#entries.indexOf(entry));
        });
        item.addEventListener('dragend', () => {
            this.#dragged = undefined;
            item.draggable = false;
            item.removeAttribute('data-dragging');
            for (const other of this.#list.children) other.removeAttribute('data-drop');
        });

        return { item, grip, preview, name, size, cropped, progress, error, up, down, crop, remove };
    }

    /** @param {Entry} entry */
    #movable(entry) {
        return Boolean(this.#props?.reorderable) && !entry.error && this.#entries.length > 1;
    }

    /** @param {Entry} entry */
    #update(entry, index) {
        const parts = /** @type {Parts} */ (entry.parts);
        const name = entry.name || entry.label;
        const last = this.#entries.length - 1;
        parts.item.toggleAttribute('data-failed', Boolean(entry.error));

        const movable = this.#movable(entry);
        parts.grip.hidden = !movable || this.#disabled;
        const source = this.#previewSource(entry);
        const image = parts.preview.querySelector('img');
        if (source) {
            const drawn = image ?? document.createElement('img');
            if (!image) {
                drawn.className = 'size-full object-cover';
                drawn.alt = '';
                drawn.addEventListener('error', () => {
                    entry.broken = true;
                    this.#render();
                });
                parts.preview.replaceChildren(drawn);
            }
            if (drawn.getAttribute('src') !== source) drawn.src = source;
        } else if (image || !parts.preview.firstChild) {
            parts.preview.replaceChildren(icon('file', 'size-5'));
        }

        parts.name.setAttribute('aria-label', this.#t('rename', { name: entry.label }));
        parts.name.disabled = this.#disabled || Boolean(entry.error);
        if (document.activeElement !== parts.name) parts.name.value = entry.name;
        const bytes = entry.file?.size ?? entry.source?.size;
        parts.size.textContent = bytes === undefined ? (entry.option?.description ?? '') : formatSize(bytes);
        parts.cropped.hidden = !entry.crop;
        /** @type {HTMLElement} */ (parts.cropped.lastChild).textContent = this.#t('cropped');
        parts.progress.hidden = !entry.controller;
        parts.progress.value = entry.progress ?? 0;
        parts.progress.setAttribute('aria-label', this.#t('uploading', { name }));
        parts.error.hidden = !entry.error;
        parts.error.textContent = entry.error ?? '';

        this.#label(parts.up, this.#t('moveUp', { name }), !movable, this.#disabled || index === 0);
        this.#label(parts.down, this.#t('moveDown', { name }), !movable, this.#disabled || index === last);
        this.#label(parts.crop, this.#t('crop', { name }), !this.#croppable(entry), this.#disabled);
        parts.crop.setAttribute('aria-expanded', String(this.#editing === entry));
        if (this.#editing === entry) parts.crop.setAttribute('aria-controls', this.#editorId());
        else parts.crop.removeAttribute('aria-controls');
        this.#label(parts.remove, this.#t('remove', { name }), false, this.#disabled);
    }

    #label(button, label, hidden, disabled) {
        button.setAttribute('aria-label', label);
        button.title = label;
        button.hidden = hidden;
        button.disabled = disabled;
    }
}

customElements.define('media-library-upload', MediaUpload);
