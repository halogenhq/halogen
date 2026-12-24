import { rows } from '@halogenhq/core/rows';
import { createParts } from '@ui-sdk/vue/primitive';

export const { Root, Row } = createParts(rows, { root: 'tbody', row: 'tr' });
