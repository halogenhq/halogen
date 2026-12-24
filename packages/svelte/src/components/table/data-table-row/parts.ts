import { rows } from '@halogenhq/core/rows';
import { createParts } from '@ui-sdk/svelte/primitive';

export const { Root, Row } = createParts(rows, { root: 'tbody', row: 'tr' });
