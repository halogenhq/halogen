import { html, nothing } from 'lit';
import { live } from 'lit/directives/live.js';
import { ArrowDown, ArrowUp, Crop, GripVertical, Pencil, X } from 'lucide-static';
import { icon } from './icons.js';
import { thumbnail } from './parts.js';
import { formatSize } from './words.js';

const ICON_BUTTON =
    'relative inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-muted! pointer-coarse:after:absolute pointer-coarse:after:-inset-2 focus-visible:outline-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50';

/**
 * One media of the field: its preview, its name, what the server refused, and its buttons.
 * @param {{
 *     entry: import('./media-list.js').Entry,
 *     t: import('./words.js').Translate,
 *     preview?: string,
 *     disabled: boolean,
 *     isMovable: boolean,
 *     isCroppable: boolean,
 *     line?: { facts: string[], problems: string[] },
 *     isFirst: boolean,
 *     isLast: boolean,
 *     onGrab: (isHeld: boolean) => void,
 *     onRename: (name: string) => void,
 *     onStep: (by: -1 | 1) => void,
 *     onCrop: () => void,
 *     onDescribe: () => void,
 *     onRemove: () => void,
 * }} options
 */
export function mediaTile({ entry, t, preview, disabled, isMovable, isCroppable, line, isFirst, isLast, ...on }) {
    const name = entry.name || entry.label;
    const bytes = entry.file?.size ?? entry.source?.size;
    const button = (action, label, drawing, isDisabled, onClick) => html`
        <button
            type="button"
            class=${ICON_BUTTON}
            data-action=${action}
            aria-label=${label}
            aria-haspopup=${action === 'crop' || action === 'details' ? 'dialog' : nothing}
            title=${label}
            ?disabled=${disabled || isDisabled}
            @click=${onClick}
        >
            ${icon(drawing)}
        </button>
    `;
    return html`
        ${isMovable && !disabled
            ? html`<span
                  class="flex size-7 shrink-0 cursor-grab items-center justify-center rounded-md hover:bg-muted! active:cursor-grabbing!"
                  aria-hidden="true"
                  @pointerdown=${() => on.onGrab(true)}
                  @pointerup=${() => on.onGrab(false)}
                  >${icon(GripVertical)}</span
              >`
            : nothing}
        ${thumbnail(preview, 'size-8')}
        <div class="-ms-1.5 flex min-w-0 grow basis-36 flex-col">
            <input
                type="text"
                autocomplete="off"
                class="h-6 w-full min-w-0 rounded-sm border border-transparent bg-transparent px-1.25 text-sm font-medium text-foreground hover:border-input! focus-visible:border-ring! focus-visible:outline-2 focus-visible:outline-ring/50 disabled:pointer-events-none"
                aria-label=${t('rename', { name: entry.label })}
                ?disabled=${disabled || Boolean(entry.error)}
                .value=${live(entry.name)}
                @input=${(event) => on.onRename(event.target.value)}
            />
            <p class="flex flex-wrap items-center gap-x-2 px-1.5 text-xs text-muted-foreground">
                <span>${bytes === undefined ? entry.option?.description : formatSize(bytes)}</span>
                ${entry.crop
                    ? html`<span class="inline-flex items-center gap-1">${icon(Crop, 'size-3')}${t('cropped')}</span>`
                    : nothing}
            </p>
            ${line && line.facts.length + line.problems.length > 0
                ? html`<p class="flex flex-wrap gap-x-2 px-1.5 text-xs text-muted-foreground">
                      ${line.facts.length > 0
                          ? html`<span class="min-w-0 wrap-anywhere">${line.facts.join(' · ')}</span>`
                          : nothing}
                      ${line.problems.map((problem) => html`<span class="text-destructive">${problem}</span>`)}
                  </p>`
                : nothing}
            ${entry.controller
                ? html`<progress
                      class="mx-1.5 my-1 h-1.5 accent-primary"
                      max="100"
                      .value=${entry.progress}
                      aria-label=${t('uploading', { name })}
                  ></progress>`
                : nothing}
            ${entry.error ? html`<p class="px-1.5 text-sm text-destructive" role="alert">${entry.error}</p>` : nothing}
        </div>
        <div class="ms-auto flex shrink-0 items-center gap-2">
            ${isMovable
                ? [
                      button('up', t('moveUp', { name }), ArrowUp, isFirst, () => on.onStep(-1)),
                      button('down', t('moveDown', { name }), ArrowDown, isLast, () => on.onStep(1)),
                  ]
                : nothing}
            ${line ? button('details', t('details', { name }), Pencil, false, on.onDescribe) : nothing}
            ${isCroppable ? button('crop', t('crop', { name }), Crop, false, on.onCrop) : nothing}
            ${button('remove', t('remove', { name }), X, false, on.onRemove)}
        </div>
    `;
}
