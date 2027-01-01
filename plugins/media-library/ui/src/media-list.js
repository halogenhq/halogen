import { errorMessage, fieldErrors, HALOGEN_CHANGE } from '@halogenhq/core';
import { fieldsOf, textsOf } from './text-fields.js';
import { formatSize } from './words.js';

/**
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaUploadValue} Value
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaUploadKept} Kept
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaCrop} Crop
 * @typedef {import('@halogenhq/core').SelectOption} SelectOption
 * @typedef {{ name: string, label: string, crop?: Crop, texts?: Partial<import('./text-fields.js').Texts>, source?: Kept, file?: File, token?: string, existing?: string, option?: SelectOption, progress?: number, error?: string, controller?: AbortController, preview?: string }} Entry
 */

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

// What a value holds of the texts, which a write without them keeps.
function textsIn({ properties, decorative }) {
    return { ...(properties && { properties }), ...(typeof decorative === 'boolean' && { decorative }) };
}

/** The media of the field, in their order: those that the record holds, the copies to make and the uploads. */
export class MediaList {
    /** @type {Entry[]} */
    entries = [];
    /** @type {import('./media-upload.js').MediaUpload} */
    #host;
    // The value as the field last sent or received it, which tells its own value coming back from the form apart from
    // another, such as a reset's.
    #known = '';

    constructor(host) {
        this.#host = host;
        host.addController(this);
    }

    // A preview's URL holds its file in memory, so it lives while the element is in the page, and the next connection
    // makes another.
    hostConnected() {
        this.#host.requestUpdate();
    }

    hostDisconnected() {
        for (const entry of this.entries) this.#forgetPreview(entry);
    }

    hostUpdated() {
        void this.#describe();
    }

    /** @returns {Value} */
    get value() {
        return this.entries.flatMap((entry) => {
            // In the server's order, since the form compares the value with the one that it loaded.
            const own = { ...(entry.crop && { crop: entry.crop }), ...entry.texts };
            if (entry.source) {
                const kept = { ...entry.source, name: entry.name };
                for (const member of ['crop', 'properties', 'decorative']) delete kept[member];
                return [{ ...kept, ...own }];
            }
            if (entry.existing) return [{ existing: entry.existing, name: entry.name, ...own }];
            return entry.token ? [{ upload: entry.token, name: entry.name, ...own }] : [];
        });
    }

    /** @param {Value | null} value */
    set value(value) {
        const items = Array.isArray(value) ? value : [];
        const json = JSON.stringify(items);
        if (json === this.#known) return;
        this.#known = json;
        const known = (id) => new Map(this.entries.flatMap((entry) => (entry[id] ? [[entry[id], entry]] : [])));
        const kept = new Map(this.entries.flatMap((entry) => (entry.source ? [[entry.source.uuid, entry]] : [])));
        const [uploaded, existing] = [known('token'), known('existing')];
        const waiting = this.entries.filter((entry) => !entry.source && !entry.token && !entry.existing);
        const entries = items.map((item) => {
            const label = ('uuid' in item && item.fileName) || item.name;
            const [entry, id] =
                'uuid' in item
                    ? [kept.get(item.uuid), { source: item }]
                    : 'existing' in item
                      ? [existing.get(item.existing), { existing: item.existing }]
                      : [uploaded.get(item.upload), { token: item.upload }];
            return Object.assign(entry ?? { label }, id, {
                name: item.name,
                crop: item.crop ?? undefined,
                texts: textsIn(item),
            });
        });
        for (const entry of this.entries) {
            if (!entries.includes(entry) && !waiting.includes(entry)) this.#discard(entry);
        }
        this.entries = [...entries, ...waiting];
        this.#host.requestUpdate();
    }

    // How many more media the collection holds.
    get room() {
        const most = this.#host.props?.maxFiles;
        return most ? most - this.entries.filter((entry) => !entry.error).length : Infinity;
    }

    get isSingle() {
        return this.#host.props?.maxFiles === 1;
    }

    /** @param {File[]} files */
    add(files) {
        const { props, disabled, t } = this.#host;
        if (disabled || !props) return;
        let room = this.room;
        for (const file of this.isSingle ? files.slice(0, 1) : files) {
            /** @type {Entry} */
            const entry = { file, label: file.name, name: mediaName(file.name), error: this.#refusal(file) };
            // A collection of one file takes the new file in place of the one it holds.
            if (!entry.error && this.isSingle) {
                this.#empty();
                room = 1;
            }
            if (!entry.error && room <= 0) entry.error = t('tooMany', { count: props.maxFiles });
            if (!entry.error) room -= 1;
            this.entries.push(entry);
            if (!entry.error) void this.#send(entry);
        }
        this.#changed();
    }

    /** @param {SelectOption[]} options */
    copy(options) {
        if (this.isSingle) this.#empty();
        for (const option of options) {
            this.entries.push({ existing: option.value, option, label: option.label, name: option.label });
        }
        this.#changed();
    }

    /**
     * @param {Entry} entry
     * @param {Partial<Entry>} values
     */
    change(entry, values) {
        Object.assign(entry, values);
        this.#changed();
    }

    /** @param {import('./details-editor.js').Draft[]} drafts */
    describe(drafts) {
        for (const { entry, name, texts } of drafts) Object.assign(entry, { name, texts });
        this.#changed();
    }

    /** @param {Entry} entry */
    remove(entry) {
        this.#discard(entry);
        this.entries = this.entries.filter((other) => other !== entry);
        this.#changed();
    }

    /** @param {Entry} entry */
    move(entry, to) {
        this.entries.splice(this.entries.indexOf(entry), 1);
        this.entries.splice(to, 0, entry);
        this.#changed();
    }

    /** @param {Entry} entry */
    isMovable(entry) {
        return Boolean(this.#host.props?.reorderable) && !entry.error && this.entries.length > 1;
    }

    /** @param {Entry} entry */
    isCroppable(entry) {
        if (!this.#host.props?.editable || entry.error) return false;
        if (entry.file) return isImage(entry.file.type);
        return isImage(entry.source?.mimeType) && Boolean(entry.source?.original);
    }

    /**
     * The texts of the media that the user may edit, and their fields.
     * @param {Entry} entry
     */
    details(entry) {
        const { image = false, properties = [] } = this.#host.props ?? {};
        const held = entry.source ?? entry.option?.props;
        // The browser gives a file whose type it doesn't know an empty one.
        const type = entry.file?.type || held?.mimeType;
        const fields = fieldsOf(properties, held, typeof type === 'string' ? type.startsWith('image/') : image);
        const texts = { ...held, ...entry.texts, properties: { ...held?.properties, ...entry.texts?.properties } };
        return { fields, texts: textsOf(fields, texts) };
    }

    /** @param {Entry} entry */
    preview(entry) {
        if (!this.#host.props?.image) return undefined;
        if (entry.file) return isImage(entry.file.type) ? this.original(entry) : undefined;
        return entry.source?.url ?? entry.option?.image ?? undefined;
    }

    /** @param {Entry} entry */
    original(entry) {
        if (!entry.file) return entry.source?.original ?? undefined;
        return (entry.preview ??= URL.createObjectURL(entry.file));
    }

    #changed() {
        this.#host.requestUpdate();
        const value = this.value;
        const json = JSON.stringify(value);
        if (json === this.#known) return;
        this.#known = json;
        this.#host.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail: value, bubbles: true }));
    }

    #empty() {
        const refused = this.entries.filter((entry) => entry.error);
        for (const entry of this.entries) if (!entry.error) this.#discard(entry);
        this.entries = refused;
    }

    /** @param {File} file */
    #refusal(file) {
        const { props, t } = this.#host;
        if (!accepts(props.acceptedFileTypes ?? [], file)) return t('wrongType');
        if (props.maxSize && file.size > props.maxSize * 1024) {
            return t('tooLarge', { size: formatSize(props.maxSize * 1024) });
        }
        return undefined;
    }

    /** @param {Entry} entry */
    async #send(entry) {
        const host = this.#host;
        const controller = new AbortController();
        Object.assign(entry, { controller, progress: 0 });
        try {
            if (!host.upload) throw new Error();
            entry.token = await host.upload(/** @type {File} */ (entry.file), {
                signal: controller.signal,
                onProgress: (progress) => {
                    entry.progress = progress;
                    host.requestUpdate();
                },
            });
        } catch (failure) {
            // What `uploadError` reads, from the entry of core that the panel's import map shares, which `upload` isn't.
            entry.error =
                fieldErrors(failure)?.file ??
                errorMessage(failure) ??
                (failure instanceof Error && failure.message ? failure.message : host.t('failed'));
        }
        entry.controller = undefined;
        if (!this.entries.includes(entry)) return;
        if (entry.token) host.announce('uploaded', { name: entry.name });
        this.#changed();
    }

    // A form that comes back, such as from the browser's history, holds the files that the user chose without their
    // previews.
    async #describe() {
        const unknown = this.entries.filter((entry) => entry.existing && !entry.option);
        const labels = this.#host.options?.labels;
        if (unknown.length === 0 || !labels) return;
        for (const entry of unknown) entry.option = { value: String(entry.existing), label: entry.label };
        const found = await labels(unknown.map((entry) => String(entry.existing))).catch(() => []);
        for (const entry of unknown) entry.option = found.find(({ value }) => value === entry.existing) ?? entry.option;
        this.#host.requestUpdate();
    }

    /** @param {Entry} entry */
    #discard(entry) {
        entry.controller?.abort();
        this.#forgetPreview(entry);
    }

    /** @param {Entry} entry */
    #forgetPreview(entry) {
        if (entry.preview) URL.revokeObjectURL(entry.preview);
        entry.preview = undefined;
    }
}
