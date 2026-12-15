import { createCn, validators } from 'cn/config';

// The preset's names, which the default merge doesn't know: it takes a type role for a text color and drops it before a
// color, and keeps a spacing or container name beside the value that should replace it, as `gap-y-0` after
// `gap-y-field`.
export const cn = createCn<'tone'>({
    extend: {
        theme: {
            spacing: [
                'page',
                'region',
                'section',
                'sections',
                'field',
                'field-x',
                'topbar',
                'control',
                'control-sm',
                'control-lg',
                'hit',
                'row',
                'nav-item',
                'screen-inset',
                'cropper',
            ],
            container: [
                'content',
                'aside',
                'column',
                'field-number',
                'field-money',
                'field-code',
                'field-time',
                'field-date-time',
                'full-inset',
            ],
        },
        classGroups: {
            'font-size': [{ text: ['count', 'small', 'label', 'section-title', 'page-title', 'stat'] }],
            // The class that binds a colour's tone (`colorClass`), of which an element keeps the last.
            tone: [{ color: [validators.isAny], 'custom-color': [validators.isAny] }],
        },
    },
});
