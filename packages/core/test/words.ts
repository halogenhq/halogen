import { registerCatalog } from '../src/catalog';
import { translator, type Translator } from '../src/i18n';

let hash = 0;

// The translator of a page in `locale` whose catalog holds `messages`.
export function wordsOf(messages: Record<string, string>, locale = 'en'): Translator {
    const catalogUrl = `/admin/lang/${locale}.js?id=${hash++}`;
    registerCatalog(catalogUrl, messages);
    return translator({ panel: { locale, catalogUrl } });
}
