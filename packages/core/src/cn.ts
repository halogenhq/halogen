/** @module @internal */

import { createCn } from 'cn/engine';
import tables from './cn-tables.gen';

// The one `cn` of the panel, the registry's components included (the builds' alias), over the merge tables that
// `npm run cn:tables` writes from the preset. The package's own doesn't know the preset's names: it takes a type role for
// a text color and drops it before a color, and keeps a spacing or container name beside the value that should replace
// it, as `gap-y-0` after `gap-y-5`.
export const cn = createCn(tables);
