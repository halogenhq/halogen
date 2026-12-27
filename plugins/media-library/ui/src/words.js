const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte'];

const language = () => document.documentElement.lang || undefined;

/**
 * Reads the labels that the server sends. One with a form for each plural category of its language holds them apart by
 * `|`, as Laravel's `trans_choice`.
 * @typedef {(key: string, replacements?: Record<string, unknown>) => string} Translate
 * @param {Record<string, string>} labels
 * @returns {Translate}
 */
export function translator(labels) {
    return (key, replacements = {}) => {
        const forms = (labels[key] ?? key).split('|');
        const text = forms[pluralForm(replacements.count, forms.length)];
        return text.replace(/:(\w+)/g, (match, name) => (name in replacements ? String(replacements[name]) : match));
    };
}

function pluralForm(count, forms) {
    if (typeof count !== 'number' || forms === 1) return 0;
    const rules = new Intl.PluralRules(language());
    const categories = rules.resolvedOptions().pluralCategories;
    const order = ['zero', 'one', 'two', 'few', 'many', 'other'].filter((category) => categories.includes(category));
    return Math.min(order.indexOf(rules.select(count)), forms - 1);
}

// In 1,024s, as the field's `maxSize` counts.
export function formatSize(bytes) {
    let unit = 0;
    let amount = bytes;
    while (amount >= 1024 && unit < UNITS.length - 1) {
        amount /= 1024;
        unit += 1;
    }
    return new Intl.NumberFormat(language(), {
        style: 'unit',
        unit: UNITS[unit],
        unitDisplay: 'short',
        maximumFractionDigits: unit < 2 ? 0 : 1,
    }).format(amount);
}
