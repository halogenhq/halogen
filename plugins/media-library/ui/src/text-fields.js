import { html, nothing } from 'lit';
import { live } from 'lit/directives/live.js';

/**
 * The texts of one media: those that the user may edit, by their keys, where `null` is none.
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaProperty} Property
 * @typedef {import('../resources/js/halogen/media-upload.schema').MediaLanguage} Language
 * @typedef {string | null | Record<string, string | null>} Text
 * @typedef {{ properties: Record<string, Text>, decorative?: boolean }} Texts
 * @typedef {Property & { isLocked: boolean }} Field
 */

const isEmpty = (text) => !text || text.trim() === '';

/**
 * The fields of a media, of which an alternative text is an image's alone. `held` is what the server sent of it, without
 * the texts that the application keeps in another form.
 * @param {Property[]} properties
 * @param {{ properties?: Record<string, Text> } | undefined} held
 * @returns {Field[]}
 */
export function fieldsOf(properties, held, isImage) {
    return properties
        .filter(({ decorative }) => !decorative || isImage)
        .map((property) => ({
            ...property,
            isLocked: Boolean(held) && !(property.key in (held?.properties ?? {})),
        }));
}

/**
 * The media's texts for the fields that the user may edit.
 * @param {Field[]} fields
 * @param {Partial<Texts>} texts
 * @returns {Texts}
 */
export function textsOf(fields, texts) {
    const open = fields.filter(({ isLocked }) => !isLocked);
    return {
        properties: Object.fromEntries(open.map(({ key }) => [key, texts.properties?.[key] ?? null])),
        ...(open.some(({ decorative }) => decorative) && { decorative: texts.decorative ?? false }),
    };
}

/**
 * What a row says of the texts: the ones of one line, and those that are missing.
 * @param {Field[]} fields
 * @param {Texts} texts
 * @param {Language[]} languages
 * @param {import('./words.js').Translate} t
 */
export function textsLine(fields, texts, languages, t) {
    const facts = [];
    const problems = [];
    for (const { key, label, decorative, multiline, required, translatable, isLocked } of fields) {
        if (isLocked) continue;
        const value = texts.properties[key];
        const all = translatable
            ? languages.map((language) => ({ ...language, text: value?.[language.code] }))
            : [{ code: '', label: '', text: value }];
        const missing = all.filter(({ text }) => isEmpty(text));
        const isRefused = required && isEmpty(all[0]?.text);
        if (decorative && texts.decorative) facts.push(t('decorative'));
        else if (decorative && missing.length > 0) {
            const names =
                missing.length < all.length ? ` (${missing.map((language) => language.label).join(', ')})` : '';
            (isRefused ? problems : facts).push(t('noAlternativeText') + names);
        } else if (isRefused) problems.push(t('textMissing', { property: label }));
        else if (!decorative && !multiline) {
            const own = all.find(({ code, text }) => code === document.documentElement.lang && !isEmpty(text));
            facts.push((own ?? all.find(({ text }) => !isEmpty(text)))?.text);
        }
    }
    return { facts: facts.filter(Boolean), problems };
}

/**
 * The inputs of a media's texts, one for each language of a text that has several. The first has `controlId` as its ID.
 * @param {{
 *     id: string,
 *     fields: Field[],
 *     texts: Texts,
 *     languages: Language[],
 *     t: import('./words.js').Translate,
 *     disabled?: boolean,
 *     controlId?: string,
 *     describedBy?: string,
 *     isInvalid?: boolean,
 *     after?: (field: Field) => unknown,
 *     onChange: (change: (texts: Texts) => Texts) => void,
 * }} options
 */
export function textFields({
    id,
    fields,
    texts,
    languages,
    t,
    disabled = false,
    controlId,
    describedBy,
    isInvalid,
    after,
    onChange,
}) {
    return fields.map((field, place) => {
        const { key, label, helperText, decorative, multiline, maxLength, required, translatable, isLocked } = field;
        const value = texts.properties[key];
        const at = `${id}-text-${key}`;
        const isOff = disabled || isLocked || Boolean(decorative && texts.decorative);
        const notes = [helperText && `${at}-help`, isLocked && `${at}-locked`].filter(Boolean);
        const change = (code, text) =>
            onChange((texts) => ({
                ...texts,
                properties: {
                    ...texts.properties,
                    [key]: code ? { ...texts.properties[key], [code]: text || null } : text || null,
                },
            }));
        const input = ({ code, label: language }, line) => {
            const isFirst = place === 0 && line === 0;
            const controlOf = isFirst && controlId ? controlId : `${at}${code && `-${code}`}`;
            const described = [isFirst && describedBy, ...notes].filter(Boolean).join(' ');
            const isRequired = required && line === 0 && !isOff;
            const text = (code ? value?.[code] : value) ?? '';
            const typed = (event) => change(code, event.target.value);
            return html`
                <div class="flex flex-col gap-1.5">
                    <label for=${controlOf} class="text-sm leading-snug font-medium">
                        ${code ? `${label} (${language})` : label}${
                            isRequired ? html`<span class="text-destructive" aria-hidden="true"> *</span>` : nothing
                        }
                    </label>
                    ${
                        multiline
                            ? html`<textarea
                                  id=${controlOf}
                                  class="halogen-input field-sizing-content h-auto min-h-16 py-2"
                                  rows="2"
                                  lang=${code || nothing}
                                  maxlength=${maxLength}
                                  aria-describedby=${described || nothing}
                                  aria-required=${isRequired ? 'true' : nothing}
                                  aria-invalid=${isFirst && isInvalid ? 'true' : nothing}
                                  ?disabled=${isOff}
                                  .value=${live(text)}
                                  @input=${typed}
                              ></textarea>`
                            : html`<input
                                  type="text"
                                  autocomplete="off"
                                  id=${controlOf}
                                  class="halogen-input"
                                  lang=${code || nothing}
                                  maxlength=${maxLength}
                                  aria-describedby=${described || nothing}
                                  aria-required=${isRequired ? 'true' : nothing}
                                  aria-invalid=${isFirst && isInvalid ? 'true' : nothing}
                                  ?disabled=${isOff}
                                  .value=${live(text)}
                                  @input=${typed}
                              />`
                    }
                </div>
            `;
        };
        return html`
            <div class="flex flex-col gap-2">
                ${(translatable ? languages : [{ code: '', label: '' }]).map(input)}
                ${
                    helperText
                        ? html`<p id="${at}-help" class="text-xs text-muted-foreground">${helperText}</p>`
                        : nothing
                }
                ${
                    isLocked
                        ? html`<p id="${at}-locked" class="text-xs text-muted-foreground">${t('notEditable')}</p>`
                        : nothing
                }
                ${
                    decorative && !isLocked
                        ? html`<label class="flex items-center gap-2 pointer-coarse:min-h-11">
                              <input
                                  type="checkbox"
                                  class="size-4 shrink-0 accent-primary"
                                  aria-labelledby="${at}-decorative-label"
                                  aria-describedby="${at}-decorative"
                                  ?disabled=${disabled}
                                  .checked=${live(Boolean(texts.decorative))}
                                  @change=${(event) => {
                                      const decorative = event.target.checked;
                                      onChange((texts) => ({ ...texts, decorative }));
                                  }}
                              />
                              <span id="${at}-decorative-label">${t('decorative')}</span>
                              <span id="${at}-decorative" class="text-xs text-muted-foreground"
                                  >${t('decorativeHelp')}</span
                              >
                          </label>`
                        : nothing
                }
                ${after?.(field) ?? nothing}
            </div>
        `;
    });
}
