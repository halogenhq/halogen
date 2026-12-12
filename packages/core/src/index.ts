/**
 * The entry of `@halogenhq/core`, the half of Halogen's frontend that no UI framework is part of, which every renderer
 * and the host's code share: the wire's types that `contract.gen.ts` generates from the contract and the hand-written
 * ones beside them (the components a form holds, Inertia's page types), the schema's and lucide's versions, the
 * realtime channels and events, the props that the host's own components receive,
 * and the rules that a renderer runs: the conditions of a form's fields, its values and their decoding, drafts, the
 * writes in flight, the visits slow enough for a page's skeleton, the toasts' queue and their undo, the navigation's
 * place and its active items, what the browser keeps per user and tenant, the translator, the formatters of dates and
 * numbers, cache tags and safe URLs, and the colour map, each schema colour's classes in each of its roles.
 * Every module that this entry exports joins the panel's shell chunk, so the code that only a lazy component runs is
 * an entry of its own: the registry of the host's components is `@halogenhq/core/registry`, a file field's uploads are
 * `@halogenhq/core/upload`, what the browser does to an image before a file field uploads it is
 * `@halogenhq/core/image`, how a chart widget reads its buckets and comparisons is `@halogenhq/core/chart`, how an
 * import's dialog reads a file's header row is `@halogenhq/core/import`, how a list's table writes its sort, runs its
 * rows under their groups and names its search is `@halogenhq/core/table`, how a list field's items are reordered is
 * `@halogenhq/core/sortable`, a table's filters and their form are `@halogenhq/core/filters`, a date filter's presets
 * and range ends are `@halogenhq/core/date-filter`, the rules of a table's query builder are
 * `@halogenhq/core/query-builder`, the cards of a page's form or infolist are `@halogenhq/core/page-cards`, the search
 * of the tenant menu is `@halogenhq/core/tenant-menu`, how a number input reads and shows a number in the page's
 * locale is `@halogenhq/core/number-input`, and a page's discussion, its threads, mentions and unread messages, is
 * `@halogenhq/core/discussions`.
 */

export * from './contract.gen';
export * from './components';
export * from './types';
export * from './version';
export * from './realtime';
export * from './custom';
export * from './elements';
export * from './cache-tags';
export * from './color-map';
export * from './csp';
export * from './derive';
export * from './errors';
export * from './expr';
export * from './field-text';
export * from './form-store';
export * from './format';
export * from './i18n';
export * from './login';
export * from './mask';
export * from './member';
export * from './navigation';
export * from './prose';
export * from './record';
export * from './remember';
export * from './search-fold';
export * from './slow-visits';
export * from './table-layout';
export * from './toast';
export * from './undo';
export * from './url';
export * from './user-storage';
export * from './width';
export * from './writes';
