/**
 * Reads the labels that the server sends.
 * @typedef {(key: string, replacements?: Record<string, string>) => string} Translate
 * @param {Record<string, string>} labels
 * @returns {Translate}
 */
export function translator(labels) {
    return (key, replacements = {}) =>
        (labels[key] ?? key).replace(/:(\w+)/g, (match, name) => replacements[name] ?? match);
}

// In the panel's own language and time zone, as its date columns read.
export function formatMoment(moment, { locale, timeZone }) {
    return new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short', timeZone }).format(
        new Date(moment),
    );
}
