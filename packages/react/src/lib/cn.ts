import { createCn } from 'cn/config';

// The preset's type roles are font sizes: the default merge takes them for text colors and drops one before a color.
export const cn = createCn({
    extend: {
        classGroups: { 'font-size': [{ text: ['count', 'small', 'label', 'section-title', 'page-title', 'stat'] }] },
    },
});
