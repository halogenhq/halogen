import { validators } from 'cn/config';

// What the preset's `@theme` doesn't say, for `npm run cn:tables`: the class that binds a colour's tone (`colorClass`),
// of which an element keeps the last.
export default {
    extend: {
        classGroups: {
            tone: [{ color: [validators.isAny], 'custom-color': [validators.isAny] }],
        },
    },
};
