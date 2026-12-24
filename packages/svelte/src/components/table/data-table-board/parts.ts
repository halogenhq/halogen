import { board } from '@halogenhq/core/board';
import type { PropsOf } from '@ui-sdk/core';
import { usePart, type PrimitiveHandle } from '@ui-sdk/svelte/primitive';
import { getContext, setContext } from 'svelte';

const BOARD = Symbol('halogen-board');

// The instance that the board's parts share, whose `api` moves a card for the menu too.
export const provideBoard = (handle: PrimitiveHandle<typeof board>) => setContext(BOARD, handle);

export function useBoardPart<S extends 'column' | 'item' | 'handle'>(slot: S, props: () => PropsOf<typeof board, S>) {
    return usePart(getContext<PrimitiveHandle<typeof board>>(BOARD), slot, props);
}
