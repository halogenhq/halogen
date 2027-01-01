import { cspNonce } from '@halogenhq/core';
import { html, LitElement, nothing } from 'lit';
import { unsafeHTML } from 'lit/directives/unsafe-html.js';
import { ChevronDown, Printer } from 'lucide-static';
import { draw } from './draw.js';
import { icon } from './icons.js';
import { BUTTON, PRIMARY } from './parts.js';
import { codeRatio, perSheet, sheetsOf, sheetStyles } from './sheets.js';
import { translator } from './words.js';

/**
 * The `BarcodesLabels` page: the sheets of labels at their real size, which are all that the browser prints, under the
 * paper, the copies and the first free label of a used sheet.
 * @typedef {import('../resources/js/halogen/barcodes-labels.schema').BarcodesLabelsProps} Props
 */
class BarcodesLabels extends LitElement {
    static properties = {
        props: { attribute: false },
        _size: { state: true },
        _copies: { state: true },
        _isByQuantity: { state: true },
        _start: { state: true },
    };

    // The page's own style element, since the paper's size is a rule and no property.
    #styles = Object.assign(document.createElement('style'), { nonce: cspNonce ?? '' });
    /** @type {Map<string, unknown>} */
    #codes = new Map();

    constructor() {
        super();
        /** @type {Props | undefined} */
        this.props = undefined;
        this._size = 0;
        this._copies = 1;
        this._isByQuantity = true;
        this._start = 1;
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    connectedCallback() {
        super.connectedCallback();
        document.head.append(this.#styles);
    }

    disconnectedCallback() {
        super.disconnectedCallback();
        this.#styles.remove();
    }

    get #size() {
        return this.props.sizes[this._size];
    }

    willUpdate(changed) {
        if (!this.props) return;
        if (changed.has('props') || changed.has('_size')) this.#codes.clear();
        this.#styles.textContent = sheetStyles(this.#size);
    }

    render() {
        if (!this.props) return nothing;
        const { labels, hasQuantities, skipped, mostLabels } = this.props;
        const t = translator(this.props.words);
        const copies = labels.map((label) => ({
            label,
            copies: hasQuantities && this._isByQuantity ? label.quantity : this._copies,
        }));
        const count = copies.reduce((sum, { copies }) => sum + copies, 0);
        const isTooMany = count > mostLabels;
        const sheets = isTooMany ? [] : sheetsOf(copies, this.#size, this._start);
        const places = perSheet(this.#size);
        const id = 'halogen-barcodes-labels';
        return html`
            <div class="flex flex-col gap-4">
                <div class="flex flex-wrap items-end gap-4">
                    ${field(
                        `${id}-paper`,
                        t('paper'),
                        select(
                            `${id}-paper`,
                            this.#choosePaper,
                            this.props.sizes.map(
                                ({ name }, index) =>
                                    html`<option value=${index} ?selected=${index === this._size}>${name}</option>`,
                            ),
                        ),
                    )}
                    ${
                        hasQuantities
                            ? field(
                                  `${id}-copies`,
                                  t('copies'),
                                  select(
                                      `${id}-copies`,
                                      ({ target }) => (this._isByQuantity = target.value === 'quantity'),
                                      html`<option value="quantity" ?selected=${this._isByQuantity}>
                                              ${t('byQuantity')}
                                          </option>
                                          <option value="one" ?selected=${!this._isByQuantity}>
                                              ${t('oneOfEach')}
                                          </option>`,
                                  ),
                              )
                            : field(
                                  `${id}-copies`,
                                  t('copies'),
                                  number(`${id}-copies`, this._copies, mostLabels, (value) => (this._copies = value)),
                              )
                    }
                    ${
                        places > 1
                            ? field(
                                  `${id}-start`,
                                  t('start'),
                                  number(`${id}-start`, this._start, places, (value) => (this._start = value)),
                              )
                            : nothing
                    }
                    <button
                        type="button"
                        class="${BUTTON} ${PRIMARY}"
                        ?disabled=${sheets.length === 0}
                        @click=${() => window.print()}
                    >
                        ${icon(Printer)}${t('print')}
                    </button>
                </div>
                <div class="flex flex-col gap-1 text-sm text-muted-foreground">
                    <p role="status" class=${isTooMany ? 'text-destructive' : nothing}>
                        ${
                            isTooMany
                                ? t('tooMany', { count: mostLabels })
                                : [t('labels', { count }), t('sheets', { count: sheets.length })].join(' · ')
                        }
                    </p>
                    ${skipped > 0 ? html`<p>${t('skipped', { count: skipped })}</p>` : nothing}
                    <p>${t('scale')}</p>
                </div>
                ${
                    sheets.length > 0
                        ? html`<div class="overflow-x-auto p-px" role="region" aria-label=${t('preview')} tabindex="0">
                              <div class="halogen-barcodes-sheets halogen-prints-alone">
                                  ${sheets.map((places) => this.#sheet(places))}
                              </div>
                          </div>`
                        : nothing
                }
            </div>
        `;
    }

    /** @param {(Props['labels'][number] | null)[]} places */
    #sheet(places) {
        return html`<div class="halogen-barcodes-sheet">
            ${places.map((label) =>
                label
                    ? html`<div
                          class="halogen-barcodes-label"
                          role="img"
                          aria-label=${[label.text, label.code].filter(Boolean).join(', ')}
                      >
                          ${label.text ? html`<span>${label.text}</span>` : nothing}${this.#code(label)}
                      </div>`
                    : html`<div class="halogen-barcodes-label"></div>`,
            )}
        </div>`;
    }

    // The same code goes on every copy, so it is drawn once for a size. The server left out what its format refuses.
    /** @param {Props['labels'][number]} label */
    #code({ code, text }) {
        const key = JSON.stringify([code, Boolean(text)]);
        if (!this.#codes.has(key)) {
            const { format, hasText } = this.props;
            const { svg } = draw({ code, format, hasText, ratio: codeRatio(this.#size, Boolean(text)) });
            this.#codes.set(key, unsafeHTML(svg));
        }
        return this.#codes.get(key);
    }

    #choosePaper({ target }) {
        this._size = Number(target.value);
        this._start = 1;
    }
}

const select = (id, choose, options) => html`
    <span class="relative block">
        <select id=${id} class="halogen-input appearance-none pe-8!" @change=${choose}>
            ${options}
        </select>
        <span class="pointer-events-none absolute inset-y-0 end-2 flex items-center text-muted-foreground"
            >${icon(ChevronDown)}</span
        >
    </span>
`;

const field = (id, name, control) => html`
    <div class="flex min-w-32 flex-col gap-1.5">
        <label for=${id} class="text-sm font-medium">${name}</label>
        ${control}
    </div>
`;

const number = (id, value, max, change) =>
    html`<input
        type="number"
        id=${id}
        class="halogen-input"
        min="1"
        max=${max}
        .value=${String(value)}
        @change=${({ target }) => {
            const typed = Math.min(Math.max(Math.trunc(target.valueAsNumber) || 1, 1), max);
            target.value = String(typed);
            change(typed);
        }}
    />`;

customElements.define('barcodes-labels', BarcodesLabels);
