import { html, LitElement, nothing } from 'lit';
import { repeat } from 'lit/directives/repeat.js';
import { Images, Upload } from 'lucide-static';
import { icon } from './icons.js';
import { MediaList } from './media-list.js';
import { mediaTile } from './media-tile.js';
import { BUTTON, OUTLINE } from './parts.js';
import { textsLine } from './text-fields.js';
import { formatSize, translator } from './words.js';

/**
 * The `MediaUpload` field's component: a media collection of the record, in its order, which the user uploads to, copies
 * existing files to, reorders, renames, crops, describes and empties. The panel draws the field's label, helper text and
 * error around it, and its file picker is the control that the label names.
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaUploadProps} Props
 * @typedef {import('@halogenhq/core').HalogenFieldElement<Props, import('./media-list.js').Value>} Field
 * @typedef {import('./media-list.js').Entry} Entry
 */
export class MediaUpload extends LitElement {
    static properties = {
        props: { attribute: false },
        upload: { attribute: false },
        options: { attribute: false },
        controlId: { attribute: false },
        describedBy: { attribute: false },
        error: { attribute: false },
        disabled: { attribute: false },
        _isOver: { state: true },
        _grabbed: { state: true },
        _dragged: { state: true },
        _target: { state: true },
        _cropped: { state: true },
        _details: { state: true },
        _isChoosing: { state: true },
        _status: { state: true },
    };

    #list = new MediaList(this);

    constructor() {
        super();
        /** @type {Props | undefined} */
        this.props = undefined;
        /** @type {Field['upload'] | undefined} */
        this.upload = undefined;
        /** @type {Field['options'] | undefined} */
        this.options = undefined;
        this.controlId = '';
        /** @type {Field['describedBy']} */
        this.describedBy = undefined;
        /** @type {Field['error']} */
        this.error = undefined;
        this.disabled = false;
        // Whether files are held over the drop zone.
        this._isOver = false;
        // The media whose grip is held, the one that is dragged and the one under it.
        /** @type {Entry | undefined} */
        this._grabbed = undefined;
        /** @type {Entry | undefined} */
        this._dragged = undefined;
        /** @type {Entry | undefined} */
        this._target = undefined;
        // The media in the image editor.
        /** @type {Entry | undefined} */
        this._cropped = undefined;
        // The media in the window of their texts, and the place of the one that it opened with.
        /** @type {{ items: import('./details-editor.js').Item[], at: number } | undefined} */
        this._details = undefined;
        this._isChoosing = false;
        this._status = '';
    }

    set value(value) {
        this.#list.value = value;
    }

    get value() {
        return this.#list.value;
    }

    get t() {
        return translator(this.props?.labels ?? {});
    }

    announce(key, replacements) {
        this._status = this.t(key, replacements);
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    willUpdate() {
        if (this.disabled || !this.isConnected) this._isChoosing = false;
        if (this.disabled) this._details = undefined;
        if (this.disabled || !this.#list.entries.includes(this._cropped)) this._cropped = undefined;
    }

    disconnectedCallback() {
        super.disconnectedCallback();
        this._isChoosing = false;
        this._cropped = undefined;
        this._details = undefined;
    }

    render() {
        const { props, disabled, t } = this;
        if (!props) return nothing;
        const { entries } = this.#list;
        const hints = this.#hints();
        const limits = hints && this.controlId ? `${this.controlId}-limits` : undefined;
        const describedBy = [this.describedBy, limits].filter(Boolean).join(' ');
        return html`
            <div
                class="flex flex-col gap-2"
                @dragover=${this.#holdFiles}
                @dragleave=${this.#leaveZone}
                @drop=${this.#dropFiles}
            >
                ${entries.length > 0
                    ? html`<ul class="flex flex-col gap-2">
                          ${repeat(
                              entries,
                              (entry) => entry,
                              (entry, index) => this.#item(entry, index),
                          )}
                      </ul>`
                    : nothing}
                <div
                    class="relative flex flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-input p-6 text-center text-sm/relaxed text-balance text-muted-foreground transition-colors has-focus-visible:border-ring! has-focus-visible:outline-2 has-focus-visible:outline-ring/50 has-disabled:opacity-50 data-dragging:bg-muted data-invalid:border-destructive!"
                    ?data-dragging=${this._isOver}
                    ?data-invalid=${Boolean(this.error)}
                >
                    <input
                        type="file"
                        id=${this.controlId || nothing}
                        class="absolute inset-0 size-full cursor-pointer opacity-0 disabled:cursor-not-allowed"
                        accept=${(props.acceptedFileTypes ?? []).join(',')}
                        aria-describedby=${describedBy || nothing}
                        aria-invalid=${this.error ? 'true' : nothing}
                        ?multiple=${!this.#list.isSingle}
                        ?disabled=${disabled}
                        @change=${this.#choose}
                    />
                    <span class="mb-2 flex size-8 items-center justify-center rounded-lg bg-muted text-foreground">
                        ${icon(Upload)}
                    </span>
                    <p>
                        ${t('drop')}
                        <span class="font-medium text-primary-text underline underline-offset-4">${t('browse')}</span>
                    </p>
                    ${hints ? html`<p id=${limits ?? nothing}>${hints}</p>` : nothing}
                </div>
                ${props.existing && this.options
                    ? html`<button
                          type="button"
                          class="${BUTTON} ${OUTLINE} self-start"
                          aria-haspopup="dialog"
                          ?disabled=${disabled || (!this.#list.isSingle && this.#list.room <= 0)}
                          @click=${this.#openFiles}
                      >
                          ${icon(Images)}${t('existing')}
                      </button>`
                    : nothing}
                ${this._cropped ? this.#editor(this._cropped) : nothing} ${this._isChoosing ? this.#files() : nothing}
                ${this._details ? this.#texts(this._details) : nothing}
                <p class="sr-only" role="status">${this._status}</p>
            </div>
        `;
    }

    // The collection's limits, as the panel's own upload field writes them.
    #hints() {
        const { props, t } = this;
        const hints = [
            props.maxSize && t('maxSize', { size: formatSize(props.maxSize * 1024) }),
            props.maxFiles > 1 && t('maxFiles', { count: props.maxFiles }),
        ]
            .filter(Boolean)
            .join(' · ');
        return hints.charAt(0).toLocaleUpperCase(document.documentElement.lang || undefined) + hints.slice(1);
    }

    /** @param {Entry} entry */
    #item(entry, index) {
        const list = this.#list;
        const { fields, texts } = list.details(entry);
        return html`
            <li
                class="flex flex-wrap items-center gap-2.5 rounded-lg border border-border px-3 py-2.5 text-sm text-foreground data-dragging:opacity-50 data-drop:outline-2 data-drop:outline-primary data-failed:border-destructive!"
                draggable=${this._grabbed === entry ? 'true' : nothing}
                ?data-dragging=${this._dragged === entry}
                ?data-drop=${this._target === entry}
                ?data-failed=${Boolean(entry.error)}
                @dragstart=${(event) => this.#drag(entry, event)}
                @dragover=${(event) => this.#dragOver(entry, event)}
                @dragleave=${(event) => {
                    if (!event.currentTarget.contains(event.relatedTarget)) this._target = undefined;
                }}
                @drop=${(event) => this.#drop(entry, event)}
                @dragend=${() => {
                    this._grabbed = this._dragged = this._target = undefined;
                }}
            >
                ${mediaTile({
                    entry,
                    t: this.t,
                    preview: list.preview(entry),
                    disabled: this.disabled,
                    isMovable: list.isMovable(entry),
                    isCroppable: list.isCroppable(entry),
                    line:
                        fields.length > 0 && !entry.error
                            ? textsLine(fields, texts, this.props?.languages ?? [], this.t)
                            : undefined,
                    isFirst: index === 0,
                    isLast: index === list.entries.length - 1,
                    onGrab: (isHeld) => (this._grabbed = isHeld ? entry : undefined),
                    onRename: (name) => list.change(entry, { name }),
                    onStep: (by) => this.#step(entry, by),
                    onCrop: () => this.#openEditor(entry),
                    onDescribe: () => this.#openDetails(entry),
                    onRemove: () => this.#remove(entry),
                })}
            </li>
        `;
    }

    /** @param {Entry} entry */
    #editor(entry) {
        return html`
            <media-library-crop
                .dialogId=${`${this.controlId || 'media-library'}-crop`}
                .name=${entry.name}
                .source=${this.#list.original(entry)}
                .crop=${entry.crop}
                .t=${this.t}
                @crop=${(event) => this.#list.change(entry, { crop: event.detail })}
                @close=${() => (this._cropped = undefined)}
            ></media-library-crop>
        `;
    }

    #texts({ items, at }) {
        return html`
            <media-library-details
                .dialogId=${`${this.controlId || 'media-library'}-details`}
                .items=${items}
                .at=${at}
                .languages=${this.props?.languages ?? []}
                .t=${this.t}
                @describe=${({ detail }) =>
                    this.#list.describe(detail.filter(({ entry }) => this.#list.entries.includes(entry)))}
                @close=${() => (this._details = undefined)}
            ></media-library-details>
        `;
    }

    #files() {
        const { entries, isSingle, room } = this.#list;
        return html`
            <media-library-files
                .dialogId=${`${this.controlId || 'media-library'}-files`}
                .isSingle=${isSingle}
                .room=${room}
                .held=${entries.flatMap((entry) => entry.existing ?? entry.source?.uuid ?? [])}
                .search=${this.options?.search}
                .t=${this.t}
                @choose=${(event) => this.#copy(event.detail)}
                @close=${this.#closeFiles}
            ></media-library-files>
        `;
    }

    async #openFiles() {
        await import('./existing-files.js');
        this._isChoosing = true;
    }

    // The button that opened the window is off once the files that it added fill the collection.
    async #closeFiles() {
        this._isChoosing = false;
        await this.updateComplete;
        /** @type {HTMLButtonElement | null} */
        const opener = this.querySelector('button[aria-haspopup=dialog]:not([data-action])');
        if (opener?.disabled) this.#button(this.#list.entries.at(-1), 'remove')?.focus();
    }

    /** @param {Entry} entry */
    async #openEditor(entry) {
        await import('./crop-editor.js');
        this._cropped = entry;
    }

    /** @param {Entry} entry */
    async #openDetails(entry) {
        await import('./details-editor.js');
        const list = this.#list;
        const entries = list.entries.filter((other) => !other.error && list.details(other).fields.length > 0);
        this._details = {
            items: entries.map((other) => ({
                entry: other,
                name: other.name,
                picture: list.preview(other) && (list.original(other) ?? list.preview(other)),
                ...list.details(other),
            })),
            at: entries.indexOf(entry),
        };
    }

    #copy(options) {
        this.#list.copy(options);
        this._status = options.map(({ label }) => this.t('existingAdded', { name: label })).join(' ');
    }

    #choose({ target }) {
        const files = [...target.files];
        target.value = '';
        this.#list.add(files);
    }

    /** @param {Entry} entry */
    async #remove(entry) {
        const index = this.#list.entries.indexOf(entry);
        this.#list.remove(entry);
        this.announce('removed', { name: entry.name });
        await this.updateComplete;
        const next = this.#list.entries[index] ?? this.#list.entries[index - 1];
        (next ? this.#button(next, 'remove') : this.querySelector('input[type=file]'))?.focus();
    }

    // The button keeps the focus as its media moves, unless the media reaches the end it moves to.
    /** @param {Entry} entry */
    async #step(entry, by) {
        this.#move(entry, this.#list.entries.indexOf(entry) + by);
        await this.updateComplete;
        const [pressed, other] = by < 0 ? ['up', 'down'] : ['down', 'up'];
        const button = this.#button(entry, pressed);
        (button?.disabled ? this.#button(entry, other) : button)?.focus();
    }

    /** @param {Entry} entry */
    #move(entry, to) {
        this.#list.move(entry, to);
        this.announce('moved', { name: entry.name, position: to + 1, count: this.#list.entries.length });
    }

    /** @returns {HTMLButtonElement | null | undefined} */
    #button(entry, action) {
        const item = this.querySelectorAll('li')[this.#list.entries.indexOf(entry)];
        return item?.querySelector(`[data-action=${action}]`);
    }

    /**
     * @param {Entry} entry
     * @param {DragEvent} event
     */
    #drag(entry, event) {
        if (this._grabbed !== entry || !event.dataTransfer) return;
        this._dragged = entry;
        event.dataTransfer.effectAllowed = 'move';
        event.dataTransfer.setData('text/plain', entry.name);
    }

    /**
     * @param {Entry} entry
     * @param {DragEvent} event
     */
    #dragOver(entry, event) {
        if (!this._dragged || this._dragged === entry || entry.error) return;
        event.preventDefault();
        if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
        this._target = entry;
    }

    /**
     * @param {Entry} entry
     * @param {DragEvent} event
     */
    #drop(entry, event) {
        const dragged = this._dragged;
        if (!dragged) return;
        event.preventDefault();
        if (dragged !== entry) this.#move(dragged, this.#list.entries.indexOf(entry));
    }

    /** @param {DragEvent} event */
    #carriesFiles(event) {
        return !this._dragged && [...(event.dataTransfer?.types ?? [])].includes('Files');
    }

    /** @param {DragEvent} event */
    #holdFiles(event) {
        if (!this.#carriesFiles(event)) return;
        event.preventDefault();
        event.dataTransfer.dropEffect = this.disabled ? 'none' : 'copy';
        this._isOver = !this.disabled;
    }

    /** @param {DragEvent} event */
    #leaveZone(event) {
        if (!event.currentTarget.contains(event.relatedTarget)) this._isOver = false;
    }

    /** @param {DragEvent} event */
    #dropFiles(event) {
        if (!this.#carriesFiles(event)) return;
        event.preventDefault();
        this._isOver = false;
        this.#list.add([...event.dataTransfer.files]);
    }
}

customElements.define('media-library-upload', MediaUpload);
